//! The index a commit stages and records (the Commits context's Index; brain.py's `_git_store` calls in
//! `_classify_path`, `_git_add`, `_stage_text`, `cmd_commit` and `_reindex_staged`). Every read is fresh: staging
//! changes the index, so nothing read before it stands for it after. The index is the hook's own when a commit hook
//! on the store was given one (GIT_INDEX_FILE), as the staged reads keep it, and the commit records that same index:
//! the one whose staged paths were checked is the one committed.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use pinax_commits::ports::{Blob, Index, IndexError, Recorded};
use pinax_exec::run::{Command, RunOutcome};
use pinax_gate::ports::StagedTree;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::CRYPT_HEADER;

use crate::repo::{Repo, entries};

/// Why a git run failed, as brain words a git refusal: its stderr, else its stdout, else the run's own detail.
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

/// The paths of a `-z` listing: raw names, never quoted.
fn names(bytes: &[u8]) -> Vec<String> {
    bytes.split(|b| *b == 0).filter(|n| !n.is_empty()).map(|n| String::from_utf8_lossy(n).into_owned()).collect()
}

impl Repo {
    /// The index file a commit hook was given, when it is the store's own; none for the store's default index.
    fn index_file(&self) -> Option<PathBuf> {
        let gitdir = self.git.run(["rev-parse", "--absolute-git-dir"]).ok()?;
        self.own_index(Path::new(String::from_utf8_lossy(&gitdir).trim()))
    }

    /// A git command on the index the commit records.
    fn on_index<I, S>(&self, args: I) -> Result<Command, IndexError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<std::ffi::OsStr>,
    {
        self.staged_command(self.index_file().as_deref(), args).map_err(IndexError::FixedClock)
    }

    /// The output of a git command on the index that must exit 0, or why it did not.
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

    /// Whether a git command on the index exits 0 (true) or 1 (false); anything else is a failure.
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

    /// The same repository with nothing read yet: the staged reads list the index afresh.
    fn fresh(&self) -> Repo {
        Repo {
            git: self.git.clone(),
            hook_index: self.hook_index.clone(),
            snapshot: OnceLock::new(),
            git_dir: self.git_dir.clone(),
            ssh_command: self.ssh_command.clone(),
        }
    }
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
        self.index_output(args).map(|out| names(&out))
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
        let out = self.index_output(["ls-files", "--cached", "-z"])?;
        // A path that is not a store path names no page and no generated file.
        Ok(names(&out).iter().filter_map(|n| RelPath::new(n).ok()).collect())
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
        assert_eq!(repo.commit("store: 1 file"), Err(IndexError::FixedClock("refused: the fixed clock".to_owned())));
        git(dir.path(), &["config", "pinax.fixedClockCommits", "true"]);
        git(dir.path(), &["config", "user.name", "t"]);
        git(dir.path(), &["config", "user.email", "t@pinax.invalid"]);
        git(dir.path(), &["config", "commit.gpgsign", "false"]);
        assert!(repo.commit("store: 1 file").is_ok_and(|r| r.ok), "opted in");
        let free = Repo::new(Tool::find("git", "PINAX_GIT", None, None), dir.path().to_path_buf());
        assert!(free.git.command(["commit"]).is_ok(), "no fixed clock, nothing refused");
    }

    #[test]
    fn the_index_is_read_and_staged_afresh() {
        let (dir, repo) = repo(&[("a.md", "a\n"), ("old.md", "o\n")]);
        assert_eq!(repo.tracks(&path("a.md")), Ok(true));
        assert_eq!(repo.tracks(&path("none.md")), Ok(false));
        assert_eq!(repo.in_head(&path("old.md")), Ok(true));
        assert_eq!(repo.in_head(&path("none.md")), Ok(false));
        assert_eq!(repo.has_staged(), Ok(false));
        assert_eq!(repo.staged_texts(&[path("a.md")]).map(|t| t.len()), Ok(1));
        let blob = repo.hash(&path("log.md"), "# Log\n").expect("hashed");
        assert_eq!(blob.head, b"# Log\n");
        repo.place(&path("log.md"), &blob.id).expect("placed");
        assert_eq!(repo.staged_text(&path("log.md")), Ok(Some("# Log\n".to_owned())));
        assert_eq!(repo.staged(true), Ok(vec!["log.md".to_owned()]));
        assert_eq!(repo.has_staged(), Ok(true));
        std::fs::remove_file(dir.path().join("old.md")).expect("removed");
        repo.add(&[path("old.md")]).expect("staged deletion");
        assert_eq!(repo.staged(false), Ok(vec!["log.md".to_owned(), "old.md".to_owned()]));
        assert_eq!(repo.tracks(&path("old.md")), Ok(false));
        assert!(Index::listed(&repo).is_ok_and(|l| l.contains(&path("log.md")) && !l.contains(&path("old.md"))));
        assert!(matches!(repo.add(&[path("nowhere.md")]), Err(IndexError::Git(why)) if why.contains("nowhere.md")));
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
        assert_eq!(repo.staged(true), Ok(vec!["a.md".to_owned()]), "the hook's index is the one checked");
        assert!(repo.commit("store: 1 file").is_ok_and(|r| r.ok), "committed");
        let out = std::process::Command::new("git")
            .args(["-C", &dir.path().to_string_lossy(), "show", "--name-only", "--format=", "HEAD"])
            .output()
            .expect("git ran");
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "a.md", "the commit holds what was checked, no more");
    }
}
