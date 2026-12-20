//! The staged tree, as the commit gate reads it (the Gate's StagedTree; brain.py 1161–1357 `_snapshot`,
//! `_staged_texts`, `_blobs`, `_decrypt`; 3438–3450). HEAD's texts are read for the gate's added lines, which Pages
//! weighs (brain's `_staged_added_lines`, 2081–2160, is a diff this adapter no longer runs).
//!
//! The index is the one git commits: a commit hook on the store is given it in GIT_INDEX_FILE (`.git/index.lock`
//! under `git commit -a`, a temporary index under `git commit <paths>`), which every other git run here clears with
//! the caller's repository variables. The staged reads keep it when it is a file of the store's own git directory, so
//! another repository's index never stands in for the store's.
//!
//! The snapshot (the index's entries and HEAD's tree, by path) is listed once a run. A text the commit changes (the
//! index's blob is not HEAD's) comes from its blob, decrypted through git's own smudge route (`cat-file --filters`);
//! an unchanged one from the working file when git lists no difference before and after the read, else from its
//! blob. HEAD's text of a page comes from its blob, decrypted the same way, for the gate to weigh the lines the
//! commit adds against. Every read fails closed.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use pinax_exec::run::{Command, RunOutcome};
use pinax_gate::ports::{AttributeSources, Change, Entry, ObjectId, StagedTree, StagedTreeError, Undecryptable};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::is_ciphertext;

use crate::listing::{entries, fields, names};
use crate::pool::parallel_map;
use crate::repo::Repo;

/// Why a read of blobs given a deadline stopped: it failed, or it ran past the deadline and git was killed (the
/// activity clock's budget; the gate's reads have none).
#[derive(Debug)]
pub(crate) enum BlobsStopped {
    Failed(StagedTreeError),
    Overrun,
}

/// Why git's smudge route gave no plaintext: what it gave is still ciphertext, it failed (git's detail), or it ran
/// past its deadline.
#[derive(Debug)]
pub(crate) enum Unsmudged {
    Twice,
    Fails(String),
    Overrun,
}

impl From<StagedTreeError> for BlobsStopped {
    fn from(e: StagedTreeError) -> BlobsStopped {
        BlobsStopped::Failed(e)
    }
}

impl BlobsStopped {
    /// The failure of a read given no deadline, which cannot run past one.
    fn failed(self) -> StagedTreeError {
        match self {
            BlobsStopped::Failed(e) => e,
            BlobsStopped::Overrun => StagedTreeError("git: killed past a deadline no read was given".to_owned()),
        }
    }
}

/// The time left until `deadline` (none: no limit), or `Overrun` when it has passed.
fn left(deadline: Option<Instant>) -> Result<Option<Duration>, BlobsStopped> {
    match deadline {
        None => Ok(None),
        Some(at) => {
            at.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()).map(Some).ok_or(BlobsStopped::Overrun)
        }
    }
}

/// The index's entries and HEAD's tree, listed once.
#[derive(Clone, Debug, Default)]
pub(crate) struct Snapshot {
    /// Each path the index holds at stage 0, with its blob id.
    pub(crate) index: BTreeMap<String, String>,
    /// The mode of each path the index holds at stage 0.
    modes: BTreeMap<String, String>,
    /// A path the index holds that is not UTF-8, when there is one: no rule may pass it over.
    unreadable: Option<String>,
    /// The paths the index holds unmerged.
    pub(crate) unmerged: BTreeSet<String>,
    /// Each blob path of HEAD's tree, with its id; none before the first commit.
    head: BTreeMap<String, String>,
    /// The mode of each blob path of HEAD's tree.
    head_modes: BTreeMap<String, String>,
    /// Whether there is a HEAD (`rev-parse --verify HEAD`).
    has_head: bool,
    /// The index file the staged reads name, when it is not the store's default one.
    pub(crate) index_file: Option<PathBuf>,
}

/// Whether a tree or index mode is a regular file's (100644 or 100755): not a link, nor a submodule.
fn regular(mode: Option<&String>) -> bool {
    matches!(mode.map(String::as_str), Some("100644" | "100755"))
}

/// The one line that says why a git run failed: the last line of its stderr (git puts the `fatal:` summary last),
/// else the run's own detail.
pub(crate) fn failure(verb: &str, out: &RunOutcome) -> String {
    let last = match out {
        RunOutcome::Unavailable(f) => f.stderr.lines().rev().map(str::trim).find(|l| !l.is_empty()),
        _ => None,
    };
    format!("git {verb}: {}", last.or(out.detail()).unwrap_or_default())
}

impl Repo {
    /// The same repository, whose staged reads name `index` (a commit hook's GIT_INDEX_FILE, absolute, with the
    /// directory pinax runs in) when that directory is in the store's own repository, wherever the index file is.
    pub fn with_hook_index(mut self, index: Option<(PathBuf, PathBuf)>) -> Repo {
        self.hook_index = index;
        self.own_index = OnceLock::new();
        self
    }

    /// A git command of a staged read: on the hook's index, when it is the store's. A commit verb the fixed clock
    /// refuses is no command: its refusal.
    pub(crate) fn staged_command<I, S>(&self, index: Option<&Path>, args: I) -> Result<Command, String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<std::ffi::OsStr>,
    {
        let c = self.git.command(args).map_err(|r| r.0)?;
        Ok(match index {
            Some(index) => c.env("GIT_INDEX_FILE", index),
            None => c,
        })
    }

    /// The output of a staged read that must exit 0, or why it did not.
    pub(crate) fn staged_output<I, S>(
        &self,
        index: Option<&Path>,
        verb: &str,
        args: I,
    ) -> Result<Vec<u8>, StagedTreeError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<std::ffi::OsStr>,
    {
        match self.staged_command(index, args).map_err(StagedTreeError)?.run() {
            RunOutcome::Ok(out) => Ok(out.stdout),
            out => Err(StagedTreeError(failure(verb, &out))),
        }
    }

    /// The hook's index, when the directory pinax runs in is in the store's own repository (its git directory is
    /// the store's): the hook is the store's, and git commits that index. Judged once a run, as a run moves neither;
    /// none for the store's default index.
    pub(crate) fn own_index(&self) -> Option<&Path> {
        self.own_index
            .get_or_init(|| {
                let (index, cwd) = self.hook_index.as_ref()?;
                let ours = self.git_directory().ok()?;
                let theirs = match self.git.run([
                    OsStr::new("-C"),
                    cwd.as_os_str(),
                    OsStr::new("rev-parse"),
                    OsStr::new("--absolute-git-dir"),
                ]) {
                    RunOutcome::Ok(out) => PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()),
                    _ => return None,
                };
                let same = std::fs::canonicalize(theirs).ok()? == std::fs::canonicalize(ours).ok()?;
                same.then(|| index.clone())
            })
            .as_deref()
    }

    /// The snapshot, listed once a run.
    pub(crate) fn snapshot(&self) -> Result<&Snapshot, StagedTreeError> {
        self.snapshot.get_or_init(|| self.list()).as_ref().map_err(Clone::clone)
    }

    fn list(&self) -> Result<Snapshot, StagedTreeError> {
        if let Err(out) = self.git_directory() {
            return Err(StagedTreeError(failure("rev-parse", out)));
        }
        let at = self.own_index();
        let mut snap = Snapshot { index_file: at.map(Path::to_path_buf), ..Snapshot::default() };
        let listing = self.staged_output(at, "ls-files", ["ls-files", "-s", "-z"])?;
        snap.unreadable =
            fields(&listing).find(|r| std::str::from_utf8(r).is_err()).map(|r| String::from_utf8_lossy(r).into_owned());
        for ([mode, id, stage], path) in entries(&listing) {
            if stage == "0" {
                snap.index.insert(path.to_owned(), id.to_owned());
                snap.modes.insert(path.to_owned(), mode.to_owned());
            } else {
                // A conflict in progress: stages 1-3 are not what a commit records.
                snap.unmerged.insert(path.to_owned());
            }
        }
        let has_head = match self.git.run(["rev-parse", "-q", "--verify", "HEAD"]) {
            RunOutcome::Ok(_) => true,
            RunOutcome::Unavailable(f) if f.exit == Some(1) => false,
            out => return Err(StagedTreeError(failure("rev-parse", &out))),
        };
        if has_head {
            for ([mode, kind, id], path) in
                entries(&self.staged_output(at, "ls-tree", ["ls-tree", "-r", "-z", "HEAD"])?)
            {
                if kind == "blob" {
                    snap.head.insert(path.to_owned(), id.to_owned());
                    snap.head_modes.insert(path.to_owned(), mode.to_owned());
                }
            }
        }
        snap.has_head = has_head;
        Ok(snap)
    }

    /// The paths among `paths` whose working file git does not know to equal the index (`diff-files`, which never
    /// refreshes the index: a stat-dirty file counts as different, which only costs a decrypting read).
    fn worktree_differs(&self, snap: &Snapshot, paths: &[&str]) -> Result<BTreeSet<String>, StagedTreeError> {
        if paths.is_empty() {
            return Ok(BTreeSet::new());
        }
        let mut args = vec!["--no-optional-locks", "diff-files", "--name-only", "-z", "--"];
        args.extend(paths);
        let out = self.staged_output(snap.index_file.as_deref(), "diff-files", args)?;
        Ok(names(&out).collect())
    }

    /// The raw bytes of each blob of `ids`, from one `cat-file --batch`.
    pub(crate) fn raw_blobs(&self, ids: &BTreeSet<&str>) -> Result<BTreeMap<String, Vec<u8>>, StagedTreeError> {
        self.raw_blobs_by(ids, None).map_err(BlobsStopped::failed)
    }

    /// As `raw_blobs`, git killed at `deadline` (none: no limit).
    pub(crate) fn raw_blobs_by(
        &self,
        ids: &BTreeSet<&str>,
        deadline: Option<Instant>,
    ) -> Result<BTreeMap<String, Vec<u8>>, BlobsStopped> {
        if ids.is_empty() {
            return Ok(BTreeMap::new());
        }
        let input: String = ids.iter().map(|id| format!("{id}\n")).collect();
        let command = self.git.command(["cat-file", "--batch"]).map_err(|r| StagedTreeError(r.0))?.stdin(input);
        let out = match left(deadline)? {
            Some(limit) => command.timeout(limit).run(),
            None => command.run(),
        };
        let out = match out {
            RunOutcome::Ok(out) => out.stdout,
            RunOutcome::TimedOut { .. } => return Err(BlobsStopped::Overrun),
            out => return Err(StagedTreeError(failure("cat-file", &out)).into()),
        };
        let mut found = BTreeMap::new();
        let mut rest = out.as_slice();
        for id in ids {
            let nl = rest.iter().position(|b| *b == b'\n');
            let header = nl.map(|nl| String::from_utf8_lossy(&rest[..nl]).into_owned()).unwrap_or_default();
            let words: Vec<&str> = header.split(' ').collect();
            let size = match (nl, words.as_slice()) {
                (Some(_), [got, "blob", size]) if got == id => size.parse::<usize>().ok(),
                _ => None,
            };
            let (Some(nl), Some(size)) = (nl, size) else {
                return Err(StagedTreeError(format!(
                    "git cat-file: {id}: {}",
                    if header.is_empty() { "no answer" } else { &header }
                ))
                .into());
            };
            let body = rest
                .get(nl + 1..nl + 1 + size)
                .ok_or_else(|| StagedTreeError(format!("git cat-file: output ends before {id}")))?;
            found.insert((*id).to_owned(), body.to_vec());
            rest = rest.get(nl + 2 + size..).unwrap_or_default();
        }
        Ok(found)
    }

    /// The blob `id` at `path`, decrypted when it is ciphertext (`cat-file --filters`, git's own smudge route).
    pub(crate) fn plaintext(&self, id: &str, path: &str, raw: Vec<u8>) -> Result<Vec<u8>, StagedTreeError> {
        self.plaintext_by(id, path, raw, None).map_err(BlobsStopped::failed)
    }

    /// As `plaintext`, git killed at `deadline` (none: no limit).
    fn plaintext_by(
        &self,
        id: &str,
        path: &str,
        raw: Vec<u8>,
        deadline: Option<Instant>,
    ) -> Result<Vec<u8>, BlobsStopped> {
        if !is_ciphertext(&raw) {
            return Ok(raw);
        }
        match self.smudge(id, path, deadline) {
            Ok(plain) => Ok(plain),
            Err(Unsmudged::Twice) => Err(StagedTreeError(format!(
                "{path}: still ciphertext after decryption (no key here, or encrypted twice)"
            ))
            .into()),
            Err(Unsmudged::Fails(why)) => Err(StagedTreeError(format!("{path}: does not decrypt ({why})")).into()),
            Err(Unsmudged::Overrun) => Err(BlobsStopped::Overrun),
        }
    }

    /// The encrypted blob `id` at `path` through git's own smudge route (`cat-file --filters`), git killed at
    /// `deadline` (none: no limit): its plaintext, or why it gave none. What the staged reads decrypt and what the
    /// encryption rules judge (`judge`) is this one read.
    pub(crate) fn smudge(&self, id: &str, path: &str, deadline: Option<Instant>) -> Result<Vec<u8>, Unsmudged> {
        let within = left(deadline).map_err(|_| Unsmudged::Overrun)?;
        match self.git.run_for(["cat-file", "--filters", &format!("--path={path}"), id], within) {
            RunOutcome::Ok(out) if is_ciphertext(&out.stdout) => Err(Unsmudged::Twice),
            RunOutcome::Ok(out) => Ok(out.stdout),
            RunOutcome::TimedOut { .. } => Err(Unsmudged::Overrun),
            out => Err(Unsmudged::Fails(out.detail().unwrap_or("git cat-file --filters failed").to_owned())),
        }
    }

    /// The plaintext of each (path, blob id) of `blobs`, whose raw bytes are in `raw`, through the pool; the first
    /// failure, in the order of `blobs`, is the answer.
    pub(crate) fn decrypt_all<'p>(
        &self,
        blobs: &[(&'p str, &str)],
        raw: &BTreeMap<String, Vec<u8>>,
    ) -> Result<Vec<(&'p str, Vec<u8>)>, StagedTreeError> {
        self.decrypt_all_by(blobs, raw, None).map_err(BlobsStopped::failed)
    }

    /// As `decrypt_all`, each git killed at `deadline` (none: no limit).
    pub(crate) fn decrypt_all_by<'p>(
        &self,
        blobs: &[(&'p str, &str)],
        raw: &BTreeMap<String, Vec<u8>>,
        deadline: Option<Instant>,
    ) -> Result<Vec<(&'p str, Vec<u8>)>, BlobsStopped> {
        // A worker stops at its share's first failure: the blobs after it are later in `blobs`, so the first failure
        // in their order is still the answer.
        parallel_map(
            blobs,
            |(path, id)| {
                let blob = raw.get(*id).cloned().unwrap_or_default();
                self.plaintext_by(id, path, blob, deadline).map(|plain| (*path, plain))
            },
            Result::is_err,
        )
        .into_iter()
        .map(|done| done.unwrap_or_else(|| Err(StagedTreeError("a decrypting read failed".to_owned()).into())))
        .collect()
    }

    /// The working file at `path`, when it is a regular file (a link is never followed out of the store) that can
    /// be read and is not ciphertext.
    pub(crate) fn working_file(&self, path: &str) -> Option<Vec<u8>> {
        let file = self.git.store().join(path);
        std::fs::symlink_metadata(&file).ok().filter(std::fs::Metadata::is_file)?;
        std::fs::read(file).ok().filter(|bytes| !is_ciphertext(bytes))
    }
}

/// The paths of `diff --cached --name-status -z --find-renames` (`<status>\0<path>\0`, or `R<score>\0<old>\0<new>\0`
/// for a rename): each one listed, a rename's new path only when git pairs it with an edit (a score below 100). A
/// path that is not UTF-8 or no store path fails the read: a page the commit writes is never passed over.
fn name_status(out: &[u8]) -> Result<Vec<RelPath>, StagedTreeError> {
    let mut fields = out.split(|b| *b == 0).filter(|f| !f.is_empty());
    let mut found = Vec::new();
    while let Some(status) = fields.next() {
        let status = String::from_utf8_lossy(status);
        let paired = status.starts_with('R') || status.starts_with('C');
        if paired {
            fields.next();
        }
        let path =
            fields.next().ok_or_else(|| StagedTreeError(format!("git diff --cached: no path after {status}")))?;
        let path = std::str::from_utf8(path).ok().and_then(store_path).ok_or_else(|| {
            StagedTreeError(format!("git diff --cached: a path pinax cannot read: {}", String::from_utf8_lossy(path)))
        })?;
        if status.as_ref() != "R100" {
            found.push(path);
        }
    }
    Ok(found)
}

/// `path` as a store path; one git lists that is none (not UTF-8, or outside the grammar) names no page.
fn store_path(path: &str) -> Option<RelPath> {
    RelPath::new(path).ok()
}

impl StagedTree for Repo {
    fn listed(&self) -> Result<Vec<RelPath>, StagedTreeError> {
        let snap = self.snapshot()?;
        if let Some(path) = snap.unmerged.first() {
            return Err(StagedTreeError(format!("{path}: unmerged (resolve the conflict first)")));
        }
        Ok(snap.index.keys().filter_map(|p| store_path(p)).collect())
    }

    fn changed(&self, change: Change, under: Option<&str>) -> Result<Vec<RelPath>, StagedTreeError> {
        let snap = self.snapshot()?;
        let filter = match change {
            Change::Written => "--diff-filter=ACMR",
            Change::Added => "--diff-filter=A",
            Change::Modified => "--diff-filter=MR",
        };
        // Renames found whatever the person's diff.renames says (brain's porcelain diff, with git's default): a move
        // git pairs whole (R100) is no change of these, while one it pairs with an edit is the new path's.
        let mut args = vec!["diff", "--cached", "--name-status", "-z", "--find-renames", filter];
        let dir = under.map(|d| format!("{d}/"));
        if let Some(dir) = &dir {
            args.extend(["--", dir.as_str()]);
        }
        let out = self.staged_output(snap.index_file.as_deref(), "diff --cached", args)?;
        name_status(&out)
    }

    fn texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, StagedTreeError> {
        let snap = self.snapshot()?;
        if let Some(path) = paths.iter().find(|p| snap.unmerged.contains(p.as_str())) {
            return Err(StagedTreeError(format!("{path}: unmerged (resolve the conflict first)")));
        }
        let held: Vec<(&str, &str)> =
            paths.iter().filter_map(|p| snap.index.get(p.as_str()).map(|id| (p.as_str(), id.as_str()))).collect();
        let same: Vec<&str> =
            held.iter().filter(|(p, id)| snap.head.get(*p).map(String::as_str) == Some(*id)).map(|(p, _)| *p).collect();
        let differs = self.worktree_differs(snap, &same)?;
        let mut bytes: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
        for path in same.iter().filter(|p| !differs.contains(**p)) {
            if let Some(read) = self.working_file(path) {
                bytes.insert(path, read);
            }
        }
        let read: Vec<&str> = bytes.keys().copied().collect();
        for path in self.worktree_differs(snap, &read)? {
            bytes.remove(path.as_str());
        }
        let via_blob: Vec<(&str, &str)> = held.iter().filter(|(p, _)| !bytes.contains_key(p)).copied().collect();
        let raw = self.raw_blobs(&via_blob.iter().map(|(_, id)| *id).collect())?;
        bytes.extend(self.decrypt_all(&via_blob, &raw)?);
        let mut texts = BTreeMap::new();
        for (path, data) in bytes {
            if is_ciphertext(&data) {
                return Err(StagedTreeError(format!("{path}: the staged copy is still ciphertext")));
            }
            let text = String::from_utf8(data).map_err(|e| StagedTreeError(format!("{path}: not UTF-8 ({e})")))?;
            if let Some(path) = store_path(path) {
                texts.insert(path, text);
            }
        }
        Ok(texts)
    }

    fn at_head(&self, path: &RelPath) -> Result<Option<String>, StagedTreeError> {
        Ok(self.head_texts(std::slice::from_ref(path))?.remove(path))
    }

    fn head_texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, StagedTreeError> {
        let snap = self.snapshot()?;
        let held: Vec<(&str, &str)> =
            paths.iter().filter_map(|p| snap.head.get(p.as_str()).map(|id| (p.as_str(), id.as_str()))).collect();
        let raw = self.raw_blobs(&held.iter().map(|(_, id)| *id).collect())?;
        Ok(self
            .decrypt_all(&held, &raw)?
            .into_iter()
            .filter_map(|(path, data)| Some((store_path(path)?, String::from_utf8_lossy(&data).into_owned())))
            .collect())
    }

    fn entries(&self) -> Result<BTreeMap<RelPath, Entry>, StagedTreeError> {
        let snap = self.snapshot()?;
        if let Some(record) = &snap.unreadable {
            return Err(StagedTreeError(format!("git ls-files: a path pinax cannot read: {record}")));
        }
        if let Some(path) = snap.unmerged.first() {
            return Err(StagedTreeError(format!("{path}: unmerged (resolve the conflict first)")));
        }
        snap.index
            .iter()
            .map(|(path, id)| {
                let unread = || StagedTreeError(format!("git ls-files: an entry pinax cannot read: {path} {id}"));
                let rel = store_path(path).ok_or_else(unread)?;
                let id = ObjectId::parse(id).ok_or_else(unread)?;
                Ok((rel, Entry { regular: regular(snap.modes.get(path)), id }))
            })
            .collect()
    }

    fn head_ids(&self) -> Result<BTreeMap<RelPath, ObjectId>, StagedTreeError> {
        let snap = self.snapshot()?;
        snap.head
            .iter()
            .map(|(path, id)| {
                let unread = || StagedTreeError(format!("git ls-tree: an entry pinax cannot read: {path} {id}"));
                Ok((store_path(path).ok_or_else(unread)?, ObjectId::parse(id).ok_or_else(unread)?))
            })
            .collect()
    }

    fn head(&self) -> Result<Option<BTreeMap<RelPath, Entry>>, StagedTreeError> {
        let snap = self.snapshot()?;
        if !snap.has_head {
            return Ok(None);
        }
        let entries = snap.head.iter().map(|(path, id)| {
            let unread = || StagedTreeError(format!("git ls-tree: an entry pinax cannot read: {path} {id}"));
            let rel = store_path(path).ok_or_else(unread)?;
            let id = ObjectId::parse(id).ok_or_else(unread)?;
            Ok((rel, Entry { regular: regular(snap.head_modes.get(path)), id }))
        });
        entries.collect::<Result<_, _>>().map(Some)
    }

    fn blob_bytes(&self, ids: &[ObjectId]) -> Result<BTreeMap<ObjectId, Vec<u8>>, StagedTreeError> {
        self.blob_map(ids)
    }

    fn undecryptable(&self, blobs: &[(ObjectId, RelPath)]) -> Vec<Option<Undecryptable>> {
        self.judge_all(blobs)
    }

    fn attribute_sources(&self) -> AttributeSources {
        self.attributes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_deadline_passed_stops_a_blob_read_before_git_starts() {
        assert!(matches!(left(None), Ok(None)));
        let soon = Instant::now() + Duration::from_secs(60);
        assert!(matches!(left(Some(soon)), Ok(Some(d)) if d <= Duration::from_secs(60) && !d.is_zero()));
        let past = Instant::now().checked_sub(Duration::from_secs(1)).expect("a second ago");
        assert!(matches!(left(Some(past)), Err(BlobsStopped::Overrun)));
        let repo = Repo::new(pinax_exec::tool::Tool::find("git", "PINAX_GIT", None, None), PathBuf::from("/"));
        assert!(matches!(repo.raw_blobs_by(&BTreeSet::from(["a"]), Some(past)), Err(BlobsStopped::Overrun)));
        assert!(matches!(
            repo.plaintext_by("a", "p.md", b"\0GITCRYPT\0x".to_vec(), Some(past)),
            Err(BlobsStopped::Overrun)
        ));
    }

    #[test]
    fn a_rename_git_pairs_with_an_edit_is_listed_and_a_whole_move_is_not() {
        let out = b"M\0projects/a.md\0R100\0projects/b.md\0projects/c.md\0R086\0raw/x.md\0raw/y.md\0A\0n.md\0";
        let found: Vec<String> = name_status(out).expect("listed").iter().map(ToString::to_string).collect();
        assert_eq!(found, ["projects/a.md", "raw/y.md", "n.md"]);
        assert!(name_status(b"A\0caf\xe9.md\0").is_err(), "a path that is not UTF-8 fails the read");
    }

    #[test]
    fn heads_text_is_read_for_the_paths_head_holds() {
        let (dir, repo) = crate::repo::tests::repo(&[("p.md", "a\n"), ("q.md", "q\n")]);
        std::fs::write(dir.path().join("p.md"), "a\nb\n").expect("written");
        std::fs::write(dir.path().join("n.md"), "n\n").expect("written");
        crate::repo::tests::git(dir.path(), &["add", "p.md", "n.md"]);
        let paths: Vec<RelPath> = ["n.md", "p.md"].iter().map(|p| RelPath::new(p).expect("a path")).collect();
        let found: Vec<(String, String)> =
            repo.head_texts(&paths).expect("HEAD").into_iter().map(|(p, t)| (p.to_string(), t)).collect();
        assert_eq!(found, [("p.md".to_owned(), "a\n".to_owned())]);
    }

    #[test]
    fn an_entry_is_regular_or_not_and_every_path_is_read() {
        let (dir, repo) = crate::repo::tests::repo(&[("a.md", "a\n")]);
        std::os::unix::fs::symlink("a.md", dir.path().join("l.md")).expect("a link");
        crate::repo::tests::git(dir.path(), &["add", "l.md"]);
        let entries = repo.entries().expect("the index");
        let regular: Vec<(&str, bool)> = entries.iter().map(|(p, e)| (p.as_str(), e.regular)).collect();
        assert_eq!(regular, [("a.md", true), ("l.md", false)]);
        assert_eq!(repo.head_ids().expect("HEAD").len(), 1);
    }
}
