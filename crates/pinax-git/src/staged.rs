//! The staged tree, as the commit gate reads it (the Gate's StagedTree; brain.py 1161–1357 `_snapshot`,
//! `_staged_texts`, `_blobs`, `_decrypt`; 3438–3450). Every read fails closed.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use pinax_exec::run::RunOutcome;
use pinax_gate::ports::{AttributeSources, Change, Entry, ObjectId, StagedTree, StagedTreeError, Undecryptable};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::is_ciphertext;

use crate::cmd::Prepared;
use crate::listing::{entries, fields, names};
use crate::pool::parallel_map;
use crate::repo::{HEAD_TREE, Repo};

type Texts<'p> = BTreeMap<&'p str, Vec<u8>>;

#[derive(Clone, Copy)]
enum Kept {
    Decrypted,
    Staged,
}

#[derive(Debug)]
pub(crate) enum BlobsStopped {
    Failed(StagedTreeError),
    Overrun,
}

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
    fn failed(self) -> StagedTreeError {
        match self {
            BlobsStopped::Failed(e) => e,
            BlobsStopped::Overrun => StagedTreeError("git: killed past a deadline no read was given".to_owned()),
        }
    }
}

fn left(deadline: Option<Instant>) -> Result<Option<Duration>, BlobsStopped> {
    match deadline {
        None => Ok(None),
        Some(at) => {
            at.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()).map(Some).ok_or(BlobsStopped::Overrun)
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Snapshot {
    pub(crate) index: BTreeMap<String, String>,
    modes: BTreeMap<String, String>,
    // No rule may pass an unreadable path over.
    unreadable: Option<String>,
    pub(crate) unmerged: BTreeSet<String>,
    head: BTreeMap<String, String>,
    head_modes: BTreeMap<String, String>,
    has_head: bool,
    pub(crate) index_file: Option<PathBuf>,
}

fn regular(mode: Option<&String>) -> bool {
    matches!(mode.map(String::as_str), Some("100644" | "100755"))
}

pub(crate) fn failure(verb: &str, out: &RunOutcome) -> String {
    let last = match out {
        RunOutcome::Unavailable(f) => f.stderr.lines().rev().map(str::trim).find(|l| !l.is_empty()),
        _ => None,
    };
    format!("git {verb}: {}", last.or(out.detail()).unwrap_or_default())
}

impl Repo {
    /// The same repository, whose staged reads name `index` (a commit hook's GIT_INDEX_FILE, absolute, with the
    /// directory pinax runs in) when that directory is in the store's own repository.
    pub fn with_hook_index(mut self, index: Option<(PathBuf, PathBuf)>) -> Repo {
        self.hook_index = index;
        self.own_index = OnceLock::new();
        self
    }

    pub(crate) fn staged_command<I, S>(&self, index: Option<&Path>, args: I) -> Result<Prepared<'_>, String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<std::ffi::OsStr>,
    {
        let c = self.git.command(args).map_err(|r| r.0)?;
        Ok(match index {
            Some(index) => c.index(index),
            None => c,
        })
    }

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

    // The hook's index is the store's own when the directory pinax runs in is in the store's repository: git commits
    // that index, so another repository's never stands in for it.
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
        let has_head = match self.layout(None) {
            Ok(layout) => layout.head.is_some(),
            Err(out) => return Err(StagedTreeError(failure("rev-parse", &out))),
        };
        if has_head {
            for ([mode, kind, id], path) in entries(&self.staged_output(None, "ls-tree", HEAD_TREE)?) {
                if kind == "blob" {
                    snap.head.insert(path.to_owned(), id.to_owned());
                    snap.head_modes.insert(path.to_owned(), mode.to_owned());
                }
            }
        }
        snap.has_head = has_head;
        Ok(snap)
    }

    // `diff-files` never refreshes the index: a stat-dirty file counts as different, which only costs a decrypting read.
    fn worktree_differs(&self, snap: &Snapshot, paths: &[&str]) -> Result<BTreeSet<String>, StagedTreeError> {
        if paths.is_empty() {
            return Ok(BTreeSet::new());
        }
        let mut args = vec!["--no-optional-locks", "diff-files", "--name-only", "-z", "--"];
        args.extend(paths);
        let out = self.staged_output(snap.index_file.as_deref(), "diff-files", args)?;
        Ok(names(&out).collect())
    }

    pub(crate) fn raw_blobs(&self, ids: &BTreeSet<&str>) -> Result<BTreeMap<String, Vec<u8>>, StagedTreeError> {
        self.raw_blobs_by(ids, None).map_err(BlobsStopped::failed)
    }

    pub(crate) fn raw_blobs_by(
        &self,
        ids: &BTreeSet<&str>,
        deadline: Option<Instant>,
    ) -> Result<BTreeMap<String, Vec<u8>>, BlobsStopped> {
        let mut found = BTreeMap::new();
        let mut ids_left = BTreeSet::new();
        {
            let answers = self.git.answers();
            for id in ids {
                match answers.blobs.get(*id) {
                    Some(bytes) => {
                        found.insert((*id).to_owned(), bytes.clone());
                    }
                    None => {
                        ids_left.insert(*id);
                    }
                }
            }
        }
        let ids = ids_left;
        if ids.is_empty() {
            return Ok(found);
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
        let mut rest = out.as_slice();
        for id in &ids {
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
        // A blob's bytes are its id's: nothing changes them.
        let mut answers = self.git.answers();
        answers.blobs.extend(ids.iter().filter_map(|id| Some(((*id).to_owned(), found.get(*id)?.clone()))));
        Ok(found)
    }

    pub(crate) fn plaintext(&self, id: &str, path: &str, raw: Vec<u8>) -> Result<Vec<u8>, StagedTreeError> {
        self.plaintext_by(id, path, raw, None).map_err(BlobsStopped::failed)
    }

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

    pub(crate) fn smudge(&self, id: &str, path: &str, deadline: Option<Instant>) -> Result<Vec<u8>, Unsmudged> {
        let within = left(deadline).map_err(|_| Unsmudged::Overrun)?;
        match self.git.run_for(["cat-file", "--filters", &format!("--path={path}"), id], within) {
            RunOutcome::Ok(out) if is_ciphertext(&out.stdout) => Err(Unsmudged::Twice),
            RunOutcome::Ok(out) => Ok(out.stdout),
            RunOutcome::TimedOut { .. } => Err(Unsmudged::Overrun),
            out => Err(Unsmudged::Fails(out.detail().unwrap_or("git cat-file --filters failed").to_owned())),
        }
    }

    pub(crate) fn decrypt_all<'p>(
        &self,
        blobs: &[(&'p str, &str)],
        raw: &BTreeMap<String, Vec<u8>>,
    ) -> Result<Vec<(&'p str, Vec<u8>)>, StagedTreeError> {
        self.decrypt_all_by(blobs, raw, None).map_err(BlobsStopped::failed)
    }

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

    // Of `blobs` (each a path and the blob it holds there), the texts this run has read, and the blobs it has not.
    fn read_before<'p, 'i>(&self, kept: Kept, blobs: &[(&'p str, &'i str)]) -> (Texts<'p>, Vec<(&'p str, &'i str)>) {
        let answers = self.git.answers();
        let held = match kept {
            Kept::Decrypted => &answers.decrypted,
            Kept::Staged => &answers.staged,
        };
        let mut known = BTreeMap::new();
        let mut unread = Vec::new();
        for (path, id) in blobs {
            match held.get(&((*id).to_owned(), (*path).to_owned())) {
                Some(text) => {
                    known.insert(*path, text.clone());
                }
                None => unread.push((*path, *id)),
            }
        }
        (known, unread)
    }

    fn remember<'a>(&self, kept: Kept, read: impl Iterator<Item = (&'a str, &'a str, &'a Vec<u8>)>) {
        let mut answers = self.git.answers();
        let held = match kept {
            Kept::Decrypted => &mut answers.decrypted,
            Kept::Staged => &mut answers.staged,
        };
        for (path, id, text) in read {
            held.insert((id.to_owned(), path.to_owned()), text.clone());
        }
    }

    // Each of `blobs` decrypted once a run, however many reads ask for it; the first failure in their order fails it.
    fn plaintexts<'p>(&self, blobs: &[(&'p str, &str)]) -> Result<Vec<(&'p str, Vec<u8>)>, StagedTreeError> {
        let (mut known, unread) = self.read_before(Kept::Decrypted, blobs);
        let raw = self.raw_blobs(&unread.iter().map(|(_, id)| *id).collect())?;
        // An encrypted blob whose working file the staged read took is that file's text: git's checkout and `cat-file
        // --filters` convert the blob alike. A plaintext blob is read as it is stored, which its file may not be (its
        // line endings converted), so it is never taken from the file.
        let encrypted: Vec<(&str, &str)> =
            unread.iter().filter(|(_, id)| raw.get(*id).is_some_and(|b| is_ciphertext(b))).copied().collect();
        let (checked_out, _) = self.read_before(Kept::Staged, &encrypted);
        let unread: Vec<(&str, &str)> = unread.into_iter().filter(|(p, _)| !checked_out.contains_key(p)).collect();
        let read = self.decrypt_all(&unread, &raw)?;
        self.remember(Kept::Decrypted, unread.iter().zip(&read).map(|((path, id), (_, text))| (*path, *id, text)));
        known.extend(checked_out);
        Ok(known.into_iter().chain(read).collect())
    }

    pub(crate) fn working_file(&self, path: &str) -> Option<Vec<u8>> {
        let file = self.git.store().join(path);
        // A link is never followed out of the store.
        std::fs::symlink_metadata(&file).ok().filter(std::fs::Metadata::is_file)?;
        std::fs::read(file).ok().filter(|bytes| !is_ciphertext(bytes))
    }
}

// A path that is not UTF-8 or no store path fails the read: a page the commit writes is never passed over. Only the
// changes whose status letter is among `wanted` are read, as `--diff-filter` would keep them.
fn name_status(out: &[u8], wanted: &str) -> Result<Vec<RelPath>, StagedTreeError> {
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
        if !status.chars().next().is_some_and(|letter| wanted.contains(letter)) {
            continue;
        }
        let path = std::str::from_utf8(path).ok().and_then(store_path).ok_or_else(|| {
            StagedTreeError(format!("git diff --cached: a path pinax cannot read: {}", String::from_utf8_lossy(path)))
        })?;
        if status.as_ref() != "R100" {
            found.push(path);
        }
    }
    Ok(found)
}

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
        let wanted = match change {
            Change::Written => "ACMR",
            Change::Added => "A",
            Change::Modified => "MR",
        };
        // Renames found whatever the person's diff.renames says (brain's porcelain diff, with git's default): a move
        // git pairs whole (R100) is no change of these, while one it pairs with an edit is the new path's. The whole
        // store's changes are one question, each kind of change read from its answer; a directory's is its own, since
        // git pairs renames only within the paths it is asked about.
        let mut args = vec!["diff", "--cached", "--name-status", "-z", "--find-renames"];
        let filter = format!("--diff-filter={wanted}");
        let dir = under.map(|d| format!("{d}/"));
        if let Some(dir) = &dir {
            args.extend([filter.as_str(), "--", dir.as_str()]);
        }
        let out = self.staged_output(snap.index_file.as_deref(), "diff --cached", args)?;
        name_status(&out, wanted)
    }

    fn texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, StagedTreeError> {
        let snap = self.snapshot()?;
        if let Some(path) = paths.iter().find(|p| snap.unmerged.contains(p.as_str())) {
            return Err(StagedTreeError(format!("{path}: unmerged (resolve the conflict first)")));
        }
        let held: Vec<(&str, &str)> =
            paths.iter().filter_map(|p| snap.index.get(p.as_str()).map(|id| (p.as_str(), id.as_str()))).collect();
        let (mut bytes, unread) = self.read_before(Kept::Staged, &held);
        let same: Vec<&str> = unread
            .iter()
            .filter(|(p, id)| snap.head.get(*p).map(String::as_str) == Some(*id))
            .map(|(p, _)| *p)
            .collect();
        // Each read is checked once made: a file git sees as changed since its entry is read from its blob instead.
        let mut working: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
        for path in same {
            if let Some(read) = self.working_file(path) {
                working.insert(path, read);
            }
        }
        let read: Vec<&str> = working.keys().copied().collect();
        for path in self.worktree_differs(snap, &read)? {
            working.remove(path.as_str());
        }
        let via_blob: Vec<(&str, &str)> = unread.iter().filter(|(p, _)| !working.contains_key(p)).copied().collect();
        working.extend(self.plaintexts(&via_blob)?);
        self.remember(Kept::Staged, unread.iter().filter_map(|(p, id)| Some((*p, *id, working.get(p)?))));
        bytes.extend(working);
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
        Ok(self
            .plaintexts(&held)?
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
        let found: Vec<String> = name_status(out, "ACMR").expect("listed").iter().map(ToString::to_string).collect();
        assert_eq!(found, ["projects/a.md", "raw/y.md", "n.md"]);
        assert!(name_status(b"A\0caf\xe9.md\0", "A").is_err(), "a path that is not UTF-8 fails the read");
        let found = name_status(b"D\0caf\xe9.md\0M\0a.md\0A\0n.md\0", "A").expect("listed");
        assert_eq!(found.iter().map(ToString::to_string).collect::<Vec<_>>(), ["n.md"], "only the changes asked for");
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
    fn heads_text_is_the_blobs_whatever_the_staged_read_took_from_the_working_file() {
        let (dir, repo) = crate::repo::tests::repo(&[(".gitattributes", "*.md eol=crlf\n"), ("p.md", "a\n")]);
        std::fs::remove_file(dir.path().join("p.md")).expect("removed");
        crate::repo::tests::git(dir.path(), &["checkout", "--", "p.md"]);
        let p = RelPath::new("p.md").expect("a path");
        let staged = repo.texts(std::slice::from_ref(&p)).expect("the index");
        assert_eq!(staged[&p], "a\r\n", "the working file, which is the entry's");
        assert_eq!(repo.head_texts(std::slice::from_ref(&p)).expect("HEAD")[&p], "a\n", "the blob");
        assert_eq!(repo.texts(std::slice::from_ref(&p)).expect("the index again")[&p], "a\r\n");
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
