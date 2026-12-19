//! The staged tree, as the commit gate reads it (the Gate's StagedTree; brain.py 1161–1357 `_snapshot`,
//! `_staged_texts`, `_blobs`, `_decrypt`; 2081–2160 `_staged_added_lines`; 3438–3450).
//!
//! The index is the one git commits: a commit hook on the store is given it in GIT_INDEX_FILE (`.git/index.lock`
//! under `git commit -a`, a temporary index under `git commit <paths>`), which every other git run here clears with
//! the caller's repository variables. The staged reads keep it when it is a file of the store's own git directory, so
//! another repository's index never stands in for the store's.
//!
//! The snapshot (the index's entries and HEAD's tree, by path) is listed once a run. A text the commit changes (the
//! index's blob is not HEAD's) comes from its blob, decrypted through git's own smudge route (`cat-file --filters`);
//! an unchanged one from the working file when git lists no difference before and after the read, else from its
//! blob. The lines the commit adds come from `diff --cached -U0 --textconv`, at most 200 pages a diff, the diffs read
//! side by side as the decrypting reads are, each file's section named by its blob ids (`--full-index`), so no path
//! is read back out of git's quoting. Every read fails closed.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use pinax_exec::run::{Command, RunOutcome};
use pinax_gate::ports::{AttributeSources, Change, Entry, ObjectId, StagedTree, StagedTreeError, Undecryptable};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::is_ciphertext;

use crate::repo::Repo;

/// The lines a commit adds to a page, by their numbers in its text, from 1.
type Added = BTreeSet<usize>;

/// What one decrypting worker read: each path's plaintext, or the first failure.
type Decrypted<'p> = Result<Vec<(&'p str, Vec<u8>)>, BlobsStopped>;

/// Why a read of blobs given a deadline stopped: it failed, or it ran past the deadline and git was killed (the
/// activity clock's budget; the gate's reads have none).
#[derive(Debug)]
pub(crate) enum BlobsStopped {
    Failed(StagedTreeError),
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

/// How many pages one staged diff reads.
const CHUNK: usize = 200;

/// How long one staged diff may run before it fails closed (brain's 120 s): a textconv waiting on a key never hangs
/// the commit.
const DIFF_LIMIT: Duration = Duration::from_secs(120);

/// How many blobs are decrypted, or staged diffs read, at once (brain's `_DECRYPT_WORKERS`): each is a git process
/// and its git-crypt runs.
pub(crate) const DECRYPT_WORKERS: usize = 8;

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
    /// The index file the staged reads name, when it is not the store's default one.
    pub(crate) index_file: Option<PathBuf>,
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

/// The records of git's `-z` output: one entry of `ls-files -s` (`<mode> <id> <stage>\t<path>`) or `ls-tree`
/// (`<mode> <type> <id>\t<path>`), its three words and its path.
fn records(bytes: &[u8]) -> impl Iterator<Item = ([&str; 3], &str)> {
    bytes.split(|b| *b == 0).filter_map(|record| {
        let record = std::str::from_utf8(record).ok()?;
        let (meta, path) = record.split_once('\t')?;
        let mut words = meta.split(' ');
        Some(([words.next()?, words.next()?, words.next()?], path))
    })
}

/// The new-side lines each hunk header of a diff section adds (`@@ -a[,b] +c[,d] @@`).
fn hunk_lines(section: &str) -> Added {
    let mut added = Added::new();
    for line in section.lines() {
        let Some(rest) = line.strip_prefix("@@ -") else { continue };
        let Some(new) = rest.split(' ').nth(1).and_then(|w| w.strip_prefix('+')) else { continue };
        let (start, count) = new.split_once(',').unwrap_or((new, "1"));
        if let (Ok(start), Ok(count)) = (start.parse::<usize>(), count.parse::<usize>()) {
            added.extend(start..start + count);
        }
    }
    added
}

/// The sections of a staged diff, one a file, each keyed by its blob ids (HEAD's, the index's).
fn sections(diff: &str) -> BTreeMap<(String, String), Added> {
    let mut found = BTreeMap::new();
    for section in diff.split("\ndiff --git ").filter(|s| !s.trim().is_empty()) {
        let ids = section.lines().find_map(|l| {
            let (old, new) = l.strip_prefix("index ")?.split(' ').next()?.split_once("..")?;
            Some((old.to_owned(), new.to_owned()))
        });
        if let Some(ids) = ids {
            found.insert(ids, hunk_lines(section));
        }
    }
    found
}

impl Repo {
    /// The same repository, whose staged reads name `index` (a commit hook's GIT_INDEX_FILE, absolute, with the
    /// directory pinax runs in) when that directory is in the store's own repository, wherever the index file is.
    pub fn with_hook_index(mut self, index: Option<(PathBuf, PathBuf)>) -> Repo {
        self.hook_index = index;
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

    /// The hook's index, when the directory pinax runs in is in the repository whose git directory is `gitdir` (the
    /// store's): the hook is the store's, and git commits that index.
    pub(crate) fn own_index(&self, gitdir: &Path) -> Option<PathBuf> {
        let (index, cwd) = self.hook_index.as_ref()?;
        let theirs = match self.git.run([
            OsStr::new("-C"),
            cwd.as_os_str(),
            OsStr::new("rev-parse"),
            OsStr::new("--absolute-git-dir"),
        ]) {
            RunOutcome::Ok(out) => PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()),
            _ => return None,
        };
        let same = std::fs::canonicalize(theirs).ok()? == std::fs::canonicalize(gitdir).ok()?;
        same.then(|| index.clone())
    }

    /// The snapshot, listed once a run.
    pub(crate) fn snapshot(&self) -> Result<&Snapshot, StagedTreeError> {
        self.snapshot.get_or_init(|| self.list()).as_ref().map_err(Clone::clone)
    }

    fn list(&self) -> Result<Snapshot, StagedTreeError> {
        let out = self.git.run(["rev-parse", "--absolute-git-dir"]);
        let gitdir = match out {
            RunOutcome::Ok(out) => String::from_utf8_lossy(&out.stdout).trim().to_owned(),
            out => return Err(StagedTreeError(failure("rev-parse", &out))),
        };
        let index_file = self.own_index(Path::new(&gitdir));
        let at = index_file.as_deref();
        let mut snap = Snapshot { index_file: index_file.clone(), ..Snapshot::default() };
        let listing = self.staged_output(at, "ls-files", ["ls-files", "-s", "-z"])?;
        snap.unreadable = listing
            .split(|b| *b == 0)
            .find(|r| std::str::from_utf8(r).is_err())
            .map(|r| String::from_utf8_lossy(r).into_owned());
        for ([mode, id, stage], path) in records(&listing) {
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
            for ([_, kind, id], path) in records(&self.staged_output(at, "ls-tree", ["ls-tree", "-r", "-z", "HEAD"])?) {
                if kind == "blob" {
                    snap.head.insert(path.to_owned(), id.to_owned());
                }
            }
        }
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
        Ok(out.split(|b| *b == 0).filter(|p| !p.is_empty()).map(|p| String::from_utf8_lossy(p).into_owned()).collect())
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
        let out = self.git.run_for(["cat-file", "--filters", &format!("--path={path}"), id], left(deadline)?);
        match out {
            RunOutcome::Ok(out) if is_ciphertext(&out.stdout) => Err(StagedTreeError(format!(
                "{path}: still ciphertext after decryption (no key here, or encrypted twice)"
            ))
            .into()),
            RunOutcome::Ok(out) => Ok(out.stdout),
            RunOutcome::TimedOut { .. } => Err(BlobsStopped::Overrun),
            out => Err(StagedTreeError(format!(
                "{path}: does not decrypt ({})",
                out.detail().unwrap_or("git cat-file --filters failed")
            ))
            .into()),
        }
    }

    /// The plaintext of each (path, blob id) of `blobs`, whose raw bytes are in `raw`, up to `DECRYPT_WORKERS` at a
    /// time; the first failure, in the order of `blobs`, is the answer.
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
        let size = blobs.len().div_ceil(DECRYPT_WORKERS).max(1);
        let done: Vec<Decrypted<'p>> = std::thread::scope(|scope| {
            let workers: Vec<_> = blobs
                .chunks(size)
                .map(|part| {
                    scope.spawn(move || {
                        part.iter()
                            .map(|(path, id)| {
                                let blob = raw.get(*id).cloned().unwrap_or_default();
                                self.plaintext_by(id, path, blob, deadline).map(|plain| (*path, plain))
                            })
                            .collect()
                    })
                })
                .collect();
            workers
                .into_iter()
                .map(|w| {
                    w.join().unwrap_or_else(|_| Err(StagedTreeError("a decrypting read failed".to_owned()).into()))
                })
                .collect()
        });
        let mut out = Vec::new();
        for part in done {
            out.extend(part?);
        }
        Ok(out)
    }

    /// The staged diff of `chunk` (`diff --cached -U0 --textconv`, blob ids in full), or why git could not give it:
    /// a failure, or a page git shows as binary because the textconv did not run.
    fn staged_diff(&self, snap: &Snapshot, chunk: &[&RelPath]) -> Result<String, StagedTreeError> {
        let first = chunk.first().map(|p| p.as_str()).unwrap_or_default();
        let mut args = vec![
            "diff",
            "--cached",
            "-U0",
            "--textconv",
            "--no-color",
            "--no-renames",
            "--no-ext-diff",
            "--full-index",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            "--",
        ];
        args.extend(chunk.iter().map(|p| p.as_str()));
        let command = self.staged_command(snap.index_file.as_deref(), args).map_err(StagedTreeError)?;
        let diff = match command.timeout(DIFF_LIMIT).run() {
            RunOutcome::Ok(out) => String::from_utf8_lossy(&out.stdout).into_owned(),
            out => {
                let why = failure("diff --cached --textconv", &out);
                return Err(StagedTreeError(format!("cannot read the staged diff of {first}: {why}")));
            }
        };
        if diff.lines().any(|l| l.starts_with("Binary files ") && l.ends_with(" differ")) {
            return Err(StagedTreeError(format!(
                "cannot read the staged diff of {first}: git shows a page as binary (the git-crypt textconv did not \
                 run)"
            )));
        }
        Ok(diff)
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
        let snap = self.snapshot()?;
        let Some(id) = snap.head.get(path.as_str()) else { return Ok(None) };
        let raw = self.raw_blobs(&BTreeSet::from([id.as_str()]))?.remove(id).unwrap_or_default();
        let data = self.plaintext(id, path.as_str(), raw)?;
        Ok(String::from_utf8(data).ok())
    }

    fn added_lines(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, Added>, StagedTreeError> {
        let snap = self.snapshot()?;
        let mut found = BTreeMap::new();
        // A page HEAD does not hold adds every line it holds: its staged text says which, with no diff to run.
        let new: Vec<RelPath> = paths.iter().filter(|p| !snap.head.contains_key(p.as_str())).cloned().collect();
        for (path, text) in self.texts(&new)? {
            let lines = if text.is_empty() { 0 } else { text.split('\n').count() };
            found.insert(path, (1..=lines).collect());
        }
        let old: Vec<&RelPath> = paths.iter().filter(|p| snap.head.contains_key(p.as_str())).collect();
        // At most CHUNK pages a diff (one command line), spread over the workers: each page costs two textconv runs.
        let size = old.len().div_ceil(DECRYPT_WORKERS).clamp(1, CHUNK);
        let chunks: Vec<&[&RelPath]> = old.chunks(size).collect();
        for wave in chunks.chunks(DECRYPT_WORKERS) {
            let diffs: Vec<Result<String, StagedTreeError>> = std::thread::scope(|scope| {
                let workers: Vec<_> = wave.iter().map(|chunk| scope.spawn(|| self.staged_diff(snap, chunk))).collect();
                workers
                    .into_iter()
                    .map(|w| w.join().unwrap_or_else(|_| Err(StagedTreeError("a staged diff failed".to_owned()))))
                    .collect()
            });
            for (chunk, diff) in wave.iter().zip(diffs) {
                let sections = sections(&format!("\n{}", diff?));
                for path in *chunk {
                    let ids = (snap.head.get(path.as_str()).cloned(), snap.index.get(path.as_str()).cloned());
                    let lines = match ids {
                        (Some(old), Some(new)) => sections.get(&(old, new)).cloned().unwrap_or_default(),
                        _ => Added::new(),
                    };
                    found.insert((*path).clone(), lines);
                }
            }
        }
        Ok(found)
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
                let regular = matches!(snap.modes.get(path).map(String::as_str), Some("100644" | "100755"));
                Ok((rel, Entry { regular, id }))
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
    fn a_hunk_header_names_the_lines_it_adds() {
        let section = "a/x b/x\nindex 1..2 100644\n--- a/x\n+++ b/x\n@@ -1,0 +2,3 @@\n+a\n+b\n+c\n@@ -9 +12 @@\n-x\n+y\n@@ -4 +4,0 @@\n-z\n";
        assert_eq!(hunk_lines(section), BTreeSet::from([2, 3, 4, 12]));
    }

    #[test]
    fn sections_are_named_by_their_blob_ids() {
        let diff = "\ndiff --git \"a/\\303\\251.md\" \"b/\\303\\251.md\"\nindex aa..bb 100644\n@@ -1 +1,2 @@\n+x\n\
                    diff --git a/m b/m\nold mode 100644\nnew mode 100755\n";
        let found = sections(diff);
        assert_eq!(found.len(), 1);
        assert_eq!(found.get(&("aa".to_owned(), "bb".to_owned())), Some(&BTreeSet::from([1, 2])));
    }

    #[test]
    fn a_page_git_shows_as_binary_fails_the_read() {
        let (dir, repo) = crate::repo::tests::repo(&[(".gitattributes", "*.md -diff\n"), ("p.md", "a\n")]);
        std::fs::write(dir.path().join("p.md"), "a\nb\n").expect("written");
        crate::repo::tests::git(dir.path(), &["add", "p.md"]);
        let error = repo.added_lines(&[RelPath::new("p.md").expect("a path")]).expect_err("no lines");
        assert!(error.0.contains("git shows a page as binary"), "{error}");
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
