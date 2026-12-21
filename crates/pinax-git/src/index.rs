//! The index a commit stages and records (the Commits context's Index; brain.py `_git_store` calls in
//! `_classify_path`, `_git_add`, `_stage_text`, `cmd_commit` and `_reindex_staged`), and what a sync asks of the index
//! and the working tree besides (brain.py `cmd_sync`'s status, `_head_holds_template`, untracking, `_info_exclude`
//! and `_sync_put_back`, 13896–14131).

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

use pinax_commits::ports::{Blob, Index, IndexError, Recorded};
use pinax_encryption::ports::RepoProbe;
use pinax_exec::run::RunOutcome;
use pinax_gate::ports::StagedTree;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::CRYPT_HEADER;
use pinax_lifecycle::ports::{Change, Commit, State, SyncRepo};

use crate::cmd::Prepared;
use crate::listing::{entries, fields, names, staged_paths};
use crate::repo::Repo;

fn why(out: &RunOutcome) -> String {
    let said = match out {
        RunOutcome::Unavailable(f) => {
            let stdout = String::from_utf8_lossy(&f.stdout);
            [f.stderr.trim(), stdout.trim()].into_iter().find(|s| !s.is_empty()).map(str::to_owned)
        }
        _ => None,
    };
    said.or_else(|| out.detail().map(str::to_owned)).unwrap_or_default()
}

impl Repo {
    // The index is the hook's own when a commit hook gave one (GIT_INDEX_FILE): the one whose staged paths were checked is
    // the one committed.
    fn on_index<I, S>(&self, args: I) -> Result<Prepared<'_>, IndexError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<std::ffi::OsStr>,
    {
        self.staged_command(self.own_index(), args).map_err(IndexError::FixedClock)
    }

    fn index_output<I, S>(&self, args: I) -> Result<Vec<u8>, IndexError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<std::ffi::OsStr>,
    {
        match self.on_index(args)?.run() {
            RunOutcome::Ok(out) => Ok(out.stdout),
            out => Err(IndexError::Git(why(&out))),
        }
    }

    fn index_test<I, S>(&self, args: I) -> Result<bool, IndexError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<std::ffi::OsStr>,
    {
        match self.on_index(args)?.run() {
            RunOutcome::Ok(_) => Ok(true),
            RunOutcome::Unavailable(f) if f.exit == Some(1) => Ok(false),
            out => Err(IndexError::Git(why(&out))),
        }
    }

    // Staging changes the index, so nothing read before it stands for it after.
    fn fresh(&self) -> Repo {
        Repo {
            git: self.git.clone(),
            hook_index: self.hook_index.clone(),
            snapshot: OnceLock::new(),
            git_dir: self.git_dir.clone(),
            own_index: self.own_index.clone(),
            remote_env: self.remote_env.clone(),
        }
    }
}

// An index step's failure as the port says it: git's reason (the fixed clock's never reaches a sync, which the
// composition root refuses first).
fn said(error: IndexError) -> String {
    match error {
        IndexError::FixedClock(why) | IndexError::Git(why) => why,
    }
}

impl SyncRepo for Repo {
    fn has_head(&self) -> bool {
        RepoProbe::has_head(self)
    }

    fn changes(&self) -> Result<Vec<Change>, String> {
        let out =
            self.index_output(["status", "--porcelain", "-z", "--untracked-files=no", "--no-renames"]).map_err(said)?;
        fields(&out).map(change).collect()
    }

    fn head_holds(&self, path: &RelPath, bytes: &[u8]) -> bool {
        let head = self.git.run(["rev-parse", "--verify", "-q", &format!("HEAD:{path}")]).ok();
        let args = ["hash-object".to_owned(), "--stdin".to_owned(), format!("--path={path}")];
        let hashed = self.git.command(args).ok().and_then(|command| command.stdin(bytes.to_vec()).run().ok());
        match (head, hashed) {
            (Some(head), Some(hashed)) => !head.trim_ascii().is_empty() && head.trim_ascii() == hashed.trim_ascii(),
            _ => false,
        }
    }

    fn exclude(&self, line: &str) -> Result<PathBuf, String> {
        let named = match self.layout(None) {
            Ok(layout) if !layout.info_exclude.is_empty() => layout.info_exclude,
            Ok(_) => return Err("cannot locate info/exclude: ".to_owned()),
            Err(out) => return Err(format!("cannot locate info/exclude: {}", out.detail().unwrap_or_default())),
        };
        let file = self.git.store().join(named);
        let have = std::fs::read(&file).unwrap_or_default();
        if String::from_utf8_lossy(&have).lines().any(|l| l == line) {
            return Ok(file);
        }
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let sep = if have.is_empty() || have.ends_with(b"\n") { "" } else { "\n" };
        let mut opened = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&file)
            .map_err(|e| format!("{}: {e}", file.display()))?;
        opened.write_all(format!("{sep}{line}\n").as_bytes()).map_err(|e| format!("{}: {e}", file.display()))?;
        Ok(file)
    }

    fn tracked(&self) -> Result<Vec<RelPath>, String> {
        Index::listed(self).map_err(said)
    }

    // The names go in on stdin, so no count of them meets the argument limit, and as paths, not pathspecs: `rm` with
    // thousands of pathspecs matches each against every entry.
    fn untrack_ignored(&self) -> Result<usize, String> {
        let out = self.index_output(["ls-files", "-c", "-i", "-z", "--exclude-standard"]).map_err(said)?;
        let count = names(&out).count();
        if count > 0 {
            let command = self.on_index(["update-index", "--force-remove", "-z", "--stdin"]).map_err(said)?;
            match command.stdin(out).run() {
                RunOutcome::Ok(_) => {}
                failed => return Err(why(&failed)),
            }
        }
        Ok(count)
    }

    fn stage(&self, paths: &[RelPath]) -> Result<(), String> {
        // `git add -A` of no path would stage the whole tree.
        if paths.is_empty() {
            return Ok(());
        }
        Index::add(self, paths).map_err(said)
    }

    fn has_staged(&self) -> Result<bool, String> {
        Index::has_staged(self).map_err(said)
    }

    fn commit(&self, message: &str) -> Result<Commit, String> {
        let recorded = Index::commit(self, message).map_err(said)?;
        if recorded.ok {
            return Ok(Commit::Recorded);
        }
        let stdout = String::from_utf8_lossy(&recorded.stdout);
        Ok(Commit::Refused(if recorded.stderr.trim().is_empty() { stdout.into_owned() } else { recorded.stderr }))
    }

    fn index_tree(&self) -> Result<String, String> {
        let out = self.index_output(["write-tree"]).map_err(said)?;
        Ok(String::from_utf8_lossy(&out).trim().to_owned())
    }

    fn reset_index(&self, tree: &str) -> Result<(), String> {
        self.index_output(["read-tree", tree]).map(drop).map_err(said)
    }
}

// `XY path`: each letter the porcelain format's for one side.
fn change(record: &[u8]) -> Result<Change, String> {
    let record = String::from_utf8_lossy(record);
    let unread = || format!("git status: an entry pinax cannot read: {record:?}");
    let side = |c: char| State::ALL.into_iter().find(|s| s.letter() == c);
    let mut letters = record.chars();
    let (Some(index), Some(worktree), Some(' ')) =
        (letters.next().and_then(side), letters.next().and_then(side), letters.next())
    else {
        return Err(unread());
    };
    let path = RelPath::new(letters.as_str()).map_err(|_| unread())?;
    Ok(Change { index, worktree, path })
}

impl Index for Repo {
    fn tracks(&self, path: &RelPath) -> Result<bool, IndexError> {
        self.index_test(["ls-files", "--error-unmatch", "--", path.as_str()])
    }

    fn in_head(&self, path: &RelPath) -> Result<bool, IndexError> {
        // git says no (exit 128) as it says there is no HEAD: either way, HEAD does not hold it. A git that did not
        // run says nothing.
        match self.git.run(["cat-file", "-e", &format!("HEAD:{path}")]) {
            RunOutcome::Ok(_) => Ok(true),
            out if out.did_not_run() => Err(IndexError::Git(why(&out))),
            _ => Ok(false),
        }
    }

    fn staged(&self, renames: bool) -> Result<Vec<String>, IndexError> {
        let mut args = vec!["diff", "--cached", "--name-only", "-z"];
        if !renames {
            args.push("--no-renames");
        }
        self.index_output(args).map(|out| names(&out).collect())
    }

    fn add(&self, paths: &[RelPath]) -> Result<(), IndexError> {
        let mut args = vec!["add", "-A", "--"];
        args.extend(paths.iter().map(RelPath::as_str));
        self.index_output(args).map(drop)
    }

    fn staged_text(&self, path: &RelPath) -> Result<Option<String>, IndexError> {
        let listing = self.index_output(["ls-files", "-s", "-z", "--", path.as_str()])?;
        let id = entries(&listing)
            .find(|([_, _, stage], name)| *stage == "0" && *name == path.as_str())
            .map(|([_, id, _], _)| id.to_owned());
        let Some(id) = id else { return Ok(None) };
        let fail = |e: pinax_gate::ports::StagedTreeError| IndexError::Git(e.0);
        let raw = self.raw_blobs(&BTreeSet::from([id.as_str()])).map_err(fail)?.remove(&id).unwrap_or_default();
        let plain = self.plaintext(&id, path.as_str(), raw).map_err(fail)?;
        String::from_utf8(plain).map(Some).map_err(|e| IndexError::Git(format!("{path}: not UTF-8 ({e})")))
    }

    fn staged_texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, IndexError> {
        StagedTree::texts(&self.fresh(), paths).map_err(|e| IndexError::Git(e.0))
    }

    fn listed(&self) -> Result<Vec<RelPath>, IndexError> {
        // The index's entries, as every read of it asks: their paths are what `ls-files --cached` lists.
        let out = self.index_output(["ls-files", "-s", "-z"])?;
        // A path that is not a store path names no page and no generated file.
        Ok(staged_paths(&out).filter_map(|n| RelPath::new(&String::from_utf8_lossy(n)).ok()).collect())
    }

    fn hash(&self, path: &RelPath, text: &str) -> Result<Blob, IndexError> {
        let args = ["hash-object".to_owned(), "-w".to_owned(), "--stdin".to_owned(), format!("--path={path}")];
        let command = self.git.command(args).map_err(|r| IndexError::FixedClock(r.0))?;
        let id = match command.stdin(text.as_bytes()).run() {
            RunOutcome::Ok(out) => String::from_utf8_lossy(&out.stdout).trim().to_owned(),
            out => return Err(IndexError::Git(why(&out))),
        };
        let stored = match self.git.run(["cat-file", "blob", &id]) {
            RunOutcome::Ok(out) => out.stdout,
            out => return Err(IndexError::Git(why(&out))),
        };
        Ok(Blob { head: stored.get(..CRYPT_HEADER.len()).unwrap_or(&stored).to_vec(), id })
    }

    fn place(&self, path: &RelPath, id: &str) -> Result<(), IndexError> {
        let info = format!("100644,{id},{path}");
        self.index_output(["update-index", "--add", "--cacheinfo", &info]).map(drop)
    }

    fn has_staged(&self) -> Result<bool, IndexError> {
        self.index_test(["diff", "--cached", "--quiet", "--no-textconv"]).map(|same| !same)
    }

    fn commit(&self, message: &str) -> Result<Recorded, IndexError> {
        match self.on_index(["commit", "-m", message])?.run() {
            RunOutcome::Ok(out) => Ok(Recorded { ok: true, stdout: out.stdout, stderr: out.stderr }),
            RunOutcome::Unavailable(f) if !f.did_not_run() => {
                Ok(Recorded { ok: false, stdout: f.stdout, stderr: f.stderr })
            }
            out => Err(IndexError::Git(why(&out))),
        }
    }
}

#[cfg(test)]
mod tests {
    use pinax_exec::tool::Tool;

    use super::*;
    use crate::repo::COMMIT_VERBS;
    use crate::repo::tests::{git, repo};

    fn path(p: &str) -> RelPath {
        RelPath::new(p).expect("a path")
    }

    #[test]
    fn every_commit_verb_is_refused_under_the_fixed_clock_unless_the_store_opts_in() {
        let (dir, repo) = repo(&[("a.md", "a\n")]);
        let repo = repo.with_fixed_clock(Some("refused: the fixed clock".to_owned()));
        for verb in COMMIT_VERBS {
            let out = repo.git.run([verb, "--help-never-reached"]);
            assert_eq!(out.detail(), Some("refused: the fixed clock"), "{verb}");
            assert!(out.did_not_run(), "{verb}: git never started");
            let out = repo.git.run(["-c", "k.v=1", verb]);
            assert_eq!(out.detail(), Some("refused: the fixed clock"), "{verb} after an option");
        }
        assert!(repo.git.run(["status"]).ok().is_some(), "a verb that records nothing runs");
        std::fs::write(dir.path().join("a.md"), "b\n").expect("written");
        repo.add(&[path("a.md")]).expect("staged");
        assert_eq!(
            Index::commit(&repo, "store: 1 file"),
            Err(IndexError::FixedClock("refused: the fixed clock".to_owned()))
        );
        git(dir.path(), &["config", "pinax.fixedClockCommits", "true"]);
        git(dir.path(), &["config", "user.name", "t"]);
        git(dir.path(), &["config", "user.email", "t@pinax.invalid"]);
        git(dir.path(), &["config", "commit.gpgsign", "false"]);
        repo.forget();
        assert!(Index::commit(&repo, "store: 1 file").is_ok_and(|r| r.ok), "opted in");
        let free = Repo::new(Tool::find("git", "PINAX_GIT", None, None), dir.path().to_path_buf());
        assert!(free.git.command(["commit"]).is_ok(), "no fixed clock, nothing refused");
    }

    #[test]
    fn the_index_is_read_and_staged_afresh() {
        let (dir, repo) = repo(&[("a.md", "a\n"), ("old.md", "o\n")]);
        assert_eq!(repo.tracks(&path("a.md")), Ok(true));
        assert_eq!(repo.tracks(&path("none.md")), Ok(false));
        assert_eq!(Index::in_head(&repo, &path("old.md")), Ok(true));
        assert_eq!(Index::in_head(&repo, &path("none.md")), Ok(false));
        assert_eq!(Index::has_staged(&repo), Ok(false));
        assert_eq!(repo.staged_texts(&[path("a.md")]).map(|t| t.len()), Ok(1));
        let blob = repo.hash(&path("log.md"), "# Log\n").expect("hashed");
        assert_eq!(blob.head, b"# Log\n");
        repo.place(&path("log.md"), &blob.id).expect("placed");
        assert_eq!(repo.staged_text(&path("log.md")), Ok(Some("# Log\n".to_owned())));
        assert_eq!(Index::staged(&repo, true), Ok(vec!["log.md".to_owned()]));
        assert_eq!(Index::has_staged(&repo), Ok(true));
        std::fs::remove_file(dir.path().join("old.md")).expect("removed");
        repo.add(&[path("old.md")]).expect("staged deletion");
        assert_eq!(Index::staged(&repo, false), Ok(vec!["log.md".to_owned(), "old.md".to_owned()]));
        assert_eq!(repo.tracks(&path("old.md")), Ok(false));
        assert!(Index::listed(&repo).is_ok_and(|l| l.contains(&path("log.md")) && !l.contains(&path("old.md"))));
        assert!(matches!(repo.add(&[path("nowhere.md")]), Err(IndexError::Git(why)) if why.contains("nowhere.md")));
    }

    #[test]
    fn a_sync_reads_the_status_untracks_and_puts_the_index_back() {
        let (dir, repo) = repo(&[("a b.md", "a\n"), ("tmp/x y.md", "x\n"), ("caf\u{e9}.md", "c\n")]);
        std::fs::write(dir.path().join(".gitignore"), "tmp/\n").expect("written");
        assert_eq!(repo.changes(), Ok(vec![]));
        std::fs::write(dir.path().join("a b.md"), "edited\n").expect("written");
        std::fs::write(dir.path().join("new.md"), "n\n").expect("written");
        git(dir.path(), &["mv", "caf\u{e9}.md", "moved.md"]);
        let said: Vec<String> = repo.changes().expect("the status").iter().map(ToString::to_string).collect();
        assert_eq!(
            said,
            [" M a b.md", "D  caf\u{e9}.md", "A  moved.md"],
            "untracked left out, a rename as its two halves, a path unquoted"
        );
        assert!(change(b"?? x.md").is_err() && change(b"M").is_err(), "an entry no side's letter reads");
        assert_eq!(repo.untrack_ignored(), Ok(1));
        assert!(dir.path().join("tmp/x y.md").is_file(), "left on disk");
        assert_eq!(repo.untrack_ignored(), Ok(0));
        let kept = repo.index_tree().expect("the index kept");
        git(dir.path(), &["add", "a b.md"]);
        git(dir.path(), &["rm", "-q", "--cached", "moved.md"]);
        repo.reset_index(&kept).expect("the index put back");
        let said: Vec<String> = repo.changes().expect("the status").iter().map(ToString::to_string).collect();
        assert_eq!(
            said,
            [" M a b.md", "D  caf\u{e9}.md", "A  moved.md", "D  tmp/x y.md"],
            "the index as it was kept, the files untouched"
        );
        assert!(repo.head_holds(&path("a b.md"), b"a\n"));
        assert!(!repo.head_holds(&path("a b.md"), b"b\n"));
        assert!(!repo.head_holds(&path("none.md"), b"a\n"));
    }

    #[test]
    fn the_ignored_files_are_untracked_however_many_their_names_past_the_argument_limit() {
        let (dir, repo) = repo(&[("a.md", "a\n")]);
        // Each name 765 bytes through folders of 250 (macOS takes a path of 1,024 at most), so 2,900 files make the
        // 2.2 MB.
        let deep =
            ["ignored".to_owned()].into_iter().chain((0..3).map(|_| "x".repeat(249))).collect::<Vec<_>>().join("/");
        std::fs::create_dir_all(dir.path().join(&deep)).expect("the folders");
        for i in 0..2_900 {
            std::fs::write(dir.path().join(format!("{deep}/{i:04}.md")), "").expect("written");
        }
        std::fs::write(dir.path().join("ignored/-a b \"c\".md"), "").expect("written");
        git(dir.path(), &["add", "-A"]);
        std::fs::write(dir.path().join(".gitignore"), "ignored/\n").expect("written");
        assert_eq!(repo.untrack_ignored(), Ok(2_901), "2.2 MB of names, over the 2 MB the kernel takes");
        assert_eq!(Index::listed(&repo), Ok(vec![path("a.md")]));
        assert!(dir.path().join("ignored/-a b \"c\".md").is_file(), "left on disk");
    }

    #[test]
    fn an_excluded_line_is_added_once_on_a_line_of_its_own() {
        let (dir, repo) = repo(&[("a.md", "a\n")]);
        let file = dir.path().join(".git/info/exclude");
        std::fs::write(&file, "# mine").expect("written");
        assert_eq!(repo.exclude("drafts/"), Ok(file.clone()));
        assert_eq!(repo.exclude("drafts/"), Ok(file.clone()));
        assert_eq!(std::fs::read_to_string(&file).expect("read"), "# mine\ndrafts/\n");
        std::fs::remove_dir_all(dir.path().join(".git/info")).expect("removed");
        repo.exclude("a b/").expect("added");
        assert_eq!(std::fs::read_to_string(&file).expect("read"), "a b/\n");
    }

    #[test]
    fn the_index_checked_is_the_index_committed() {
        let (dir, repo) = repo(&[("a.md", "a\n")]);
        for (k, v) in [("user.name", "t"), ("user.email", "t@pinax.invalid"), ("commit.gpgsign", "false")] {
            git(dir.path(), &["config", k, v]);
        }
        // The store's default index holds another change; the hook's index (a copy) holds this commit's.
        std::fs::write(dir.path().join("theirs.md"), "t\n").expect("written");
        git(dir.path(), &["add", "theirs.md"]);
        let gitdir = dir.path().join(".git");
        let hook = gitdir.join("hook-index");
        std::fs::copy(gitdir.join("index"), &hook).expect("copied");
        git(dir.path(), &["rm", "-q", "--cached", "theirs.md"]);
        std::fs::copy(gitdir.join("index"), &hook).expect("copied");
        git(dir.path(), &["add", "theirs.md"]);
        let repo = repo.with_hook_index(Some((hook, dir.path().to_path_buf())));
        std::fs::write(dir.path().join("a.md"), "b\n").expect("written");
        repo.add(&[path("a.md")]).expect("staged");
        assert_eq!(Index::staged(&repo, true), Ok(vec!["a.md".to_owned()]), "the hook's index is the one checked");
        assert!(Index::commit(&repo, "store: 1 file").is_ok_and(|r| r.ok), "committed");
        let out = std::process::Command::new("git")
            .args(["-C", &dir.path().to_string_lossy(), "show", "--name-only", "--format=", "HEAD"])
            .output()
            .expect("git ran");
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "a.md", "the commit holds what was checked, no more");
    }
}
