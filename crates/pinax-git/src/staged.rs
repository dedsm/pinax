use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use pinax_activity::ports::ChangeKind;
use pinax_exec::run::RunOutcome;
use pinax_exec::stamp::at;
use pinax_gate::ports::{AttributeSources, Change, Entry, ObjectId, StagedTree, StagedTreeError, Undecryptable};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{WorkingCopies, WorkingCopy, is_ciphertext};

use crate::cmd::Prepared;
use crate::history::{Raw, raw_changes, raw_records};
use crate::listing::{entries, fields, names};
use crate::repo::{HEAD_TREE, LISTING, MOVES, Repo};
use crate::smudged::Smudged;
use crate::stands::{Stood, stood};

pub(crate) type Texts<'p> = BTreeMap<&'p str, Vec<u8>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Object {
    pub(crate) kind: String,
    pub(crate) bytes: Vec<u8>,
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

pub(crate) fn left(deadline: Option<Instant>) -> Result<Option<Duration>, BlobsStopped> {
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
    pub(crate) modes: BTreeMap<String, String>,
    unreadable: Option<String>,
    pub(crate) unmerged: BTreeSet<String>,
    pub(crate) head: BTreeMap<String, String>,
    head_modes: BTreeMap<String, String>,
    has_head: bool,
    pub(crate) index_file: Option<PathBuf>,
    pub(crate) stood: Stood,
    pub(crate) differing: OnceLock<Result<BTreeSet<String>, StagedTreeError>>,
}

pub(crate) const DIFFERING: [&str; 4] = ["--no-optional-locks", "diff-files", "--name-only", "-z"];

const GITLINK: &str = "160000";

impl Snapshot {
    pub(crate) fn entry(&self, path: &str) -> Option<(&str, &str)> {
        Some((self.modes.get(path)?, self.index.get(path)?))
    }

    pub(crate) fn head_entry(&self, path: &str) -> Option<(&str, &str)> {
        Some((self.head_modes.get(path)?, self.head.get(path)?))
    }

    pub(crate) fn staged(&self) -> Vec<String> {
        let paths: BTreeSet<&String> = self.index.keys().chain(self.head.keys()).chain(&self.unmerged).collect();
        paths.into_iter().filter(|path| self.entry(path) != self.head_entry(path)).cloned().collect()
    }

    pub(crate) fn over(&self, copy: &Path) -> Snapshot {
        Snapshot { index_file: Some(copy.to_path_buf()), ..self.clone() }
    }

    // D-067
    fn heads_by_its_moves(&mut self, moves: &[u8], store: &Path) {
        let blobs = self.modes.iter().filter(|(_, mode)| *mode != GITLINK);
        self.head_modes = blobs.map(|(path, mode)| (path.clone(), mode.clone())).collect();
        self.head = self.head_modes.keys().map(|path| (path.clone(), self.index[path].clone())).collect();
        let mut differing = BTreeSet::new();
        let mut told = BTreeSet::new();
        for Raw { modes: [mode, _], ids: [old, new], path, .. } in raw_records(moves) {
            let path = String::from_utf8_lossy(path).into_owned();
            told.insert(path.clone());
            if is_none(new) {
                differing.insert(path.clone());
            }
            if is_none(old) || mode == GITLINK {
                self.head.remove(&path);
                self.head_modes.remove(&path);
            } else {
                self.head.insert(path.clone(), old.to_owned());
                self.head_modes.insert(path, mode.to_owned());
            }
        }
        let is_gone = |path: &String| store.join(path).symlink_metadata().map_or(true, |file| file.is_dir());
        let blobs = self.modes.iter().filter(|(_, mode)| *mode != GITLINK).map(|(path, _)| path);
        for path in blobs.filter(|path| !told.contains(*path) && is_gone(path)) {
            self.head.remove(path);
            self.head_modes.remove(path);
            differing.insert(path.clone());
        }
        self.differing = OnceLock::from(Ok(differing));
    }

    pub(crate) fn may_hold_a_rename(&self) -> bool {
        let staged = self.staged();
        staged.iter().any(|path| self.entry(path).is_none())
            && staged.iter().any(|path| self.head_entry(path).is_none())
    }

    pub(crate) fn tracks(&self, path: &str) -> bool {
        is_under(self.index.keys().chain(&self.unmerged), path)
    }

    pub(crate) fn in_head(&self, path: &str) -> bool {
        is_under(self.head.keys(), path)
    }
}

fn is_none(id: &str) -> bool {
    id.bytes().all(|byte| byte == b'0')
}

fn is_under<'a>(mut paths: impl Iterator<Item = &'a String>, path: &str) -> bool {
    paths.any(|at| at.strip_prefix(path).is_some_and(|rest| rest.is_empty() || rest.starts_with('/')))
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

    pub(crate) fn snapshot(&self) -> Result<Arc<Snapshot>, StagedTreeError> {
        let mut held = self.snapshot.lock().unwrap_or_else(PoisonError::into_inner);
        held.get_or_insert_with(|| self.list().map(Arc::new)).clone()
    }

    pub(crate) fn reads_the_index_again(&self) {
        *self.snapshot.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    fn list(&self) -> Result<Snapshot, StagedTreeError> {
        match self.git_directory() {
            Ok(dir) => self.git.stands_as_listed(dir),
            Err(out) => return Err(StagedTreeError(failure("rev-parse", &out))),
        }
        let at = self.own_index();
        let mut snap = Snapshot { index_file: at.map(Path::to_path_buf), ..Snapshot::default() };
        let listing = self.staged_output(at, "ls-files", LISTING)?;
        snap.unreadable =
            fields(&listing).find(|r| std::str::from_utf8(r).is_err()).map(|r| String::from_utf8_lossy(r).into_owned());
        for ([mode, id, stage], path) in entries(&listing) {
            if stage == "0" {
                snap.index.insert(path.to_owned(), id.to_owned());
                snap.modes.insert(path.to_owned(), mode.to_owned());
            } else {
                snap.unmerged.insert(path.to_owned());
            }
        }
        snap.stood = self.git.files_stood().unwrap_or_else(|| {
            let listed: Vec<RelPath> = snap.index.keys().filter_map(|path| store_path(path)).collect();
            stood(self.git.store(), &listed)
        });
        let has_head = match self.layout(None) {
            Ok(layout) => layout.head.is_some(),
            Err(out) => return Err(StagedTreeError(failure("rev-parse", &out))),
        };
        let is_told_together = has_head && snap.unmerged.is_empty() && self.git.knows_the_files();
        if is_told_together {
            snap.heads_by_its_moves(&self.staged_output(at, "diff-index", MOVES)?, self.git.store());
        } else if has_head {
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

    pub(crate) fn differing<'s>(&self, snap: &'s Snapshot) -> Result<&'s BTreeSet<String>, StagedTreeError> {
        let ask = || {
            let out = self.staged_output(snap.index_file.as_deref(), "diff-files", DIFFERING)?;
            Ok(names(&out).collect())
        };
        snap.differing.get_or_init(ask).as_ref().map_err(Clone::clone)
    }

    pub(crate) fn raw_objects(&self, ids: &BTreeSet<&str>) -> Result<BTreeMap<String, Object>, StagedTreeError> {
        let mut found = BTreeMap::new();
        let mut ids_left = BTreeSet::new();
        {
            let answers = self.git.answers();
            for id in ids {
                match answers.objects.get(*id) {
                    Some(object) => {
                        found.insert((*id).to_owned(), object.clone());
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
        let out = match command.run() {
            RunOutcome::Ok(out) => out.stdout,
            out => return Err(StagedTreeError(failure("cat-file", &out))),
        };
        let mut rest = out.as_slice();
        for id in &ids {
            let nl = rest.iter().position(|b| *b == b'\n');
            let header = nl.map(|nl| String::from_utf8_lossy(&rest[..nl]).into_owned()).unwrap_or_default();
            let words: Vec<&str> = header.split(' ').collect();
            let told = match words[..] {
                [got, kind, size] if got == *id => size.parse::<usize>().ok().map(|size| (kind.to_owned(), size)),
                _ => None,
            };
            let (Some(nl), Some((kind, size))) = (nl, told) else {
                return Err(StagedTreeError(format!(
                    "git cat-file: {id}: {}",
                    if header.is_empty() { "no answer" } else { &header }
                )));
            };
            let body = rest
                .get(nl + 1..nl + 1 + size)
                .ok_or_else(|| StagedTreeError(format!("git cat-file: output ends before {id}")))?;
            found.insert((*id).to_owned(), Object { kind, bytes: body.to_vec() });
            rest = rest.get(nl + 2 + size..).unwrap_or_default();
        }
        let mut answers = self.git.answers();
        answers.objects.extend(ids.iter().filter_map(|id| Some(((*id).to_owned(), found.get(*id)?.clone()))));
        Ok(found)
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

    fn checked_out(&self, id: &str, path: &str, deadline: Option<Instant>) -> Result<Vec<u8>, BlobsStopped> {
        self.smudge(id, path, deadline).map_err(|why| match why {
            Unsmudged::Twice => {
                let why = "still ciphertext after decryption (no key here, or encrypted twice)";
                StagedTreeError(format!("{path}: {why}")).into()
            }
            Unsmudged::Fails(why) => StagedTreeError(format!("{path}: does not decrypt ({why})")).into(),
            Unsmudged::Overrun => BlobsStopped::Overrun,
        })
    }

    pub(crate) fn texts_read(
        &self,
        blobs: &[(&str, &str)],
        deadline: Option<Instant>,
    ) -> Result<Vec<Vec<u8>>, BlobsStopped> {
        let wanted: Vec<(&str, &str)> = blobs.iter().map(|(path, id)| (*id, *path)).collect();
        let read = self.smudged(&wanted, deadline)?;
        let text = |((path, id), smudged): (&(&str, &str), Smudged)| match smudged {
            Some((_, text)) if !is_ciphertext(&text) => Ok(text),
            _ => self.checked_out(id, path, deadline),
        };
        blobs.iter().zip(read).map(text).collect()
    }

    pub(crate) fn texts_of<'p>(&self, blobs: &[(&'p str, &str)]) -> Result<Texts<'p>, StagedTreeError> {
        let unread = self.unread(blobs);
        let read = self.texts_read(&unread, None).map_err(BlobsStopped::failed)?;
        self.remember(unread.iter().zip(read).map(|((path, id), text)| (*path, *id, text)));
        let mut answers = self.git.answers();
        let text = |(path, id): &(&'p str, &str)| Some((*path, answers.texts.of(id, path)?.clone()));
        Ok(blobs.iter().filter_map(text).collect())
    }

    pub(crate) fn unread<'p, 'i>(&self, blobs: &[(&'p str, &'i str)]) -> Vec<(&'p str, &'i str)> {
        let mut answers = self.git.answers();
        let is_unread = |(path, id): &&(&str, &str)| answers.texts.of(id, path).is_none();
        blobs.iter().filter(is_unread).copied().collect()
    }

    pub(crate) fn remember<'a>(&self, read: impl Iterator<Item = (&'a str, &'a str, Vec<u8>)>) {
        let mut answers = self.git.answers();
        for (path, id, text) in read {
            answers.texts.hold(id, path, text);
        }
    }

    // D-067
    pub(crate) fn reads_what_is_clean(&self, snap: &Snapshot, asked: &[&str]) -> Result<(), StagedTreeError> {
        self.takes_what_is_clean(snap, asked, |path| self.file_as_it_stood(snap, path))
    }

    fn file_as_it_stood(&self, snap: &Snapshot, path: &str) -> Option<Vec<u8>> {
        let text = self.working_file(path)?;
        let stood = snap.stood.get(&store_path(path)?)?;
        (at(&self.git.store().join(path)) == *stood).then_some(text)
    }

    // D-082
    pub(crate) fn copy_as_it_stood(&self, snap: &Snapshot, path: &str) -> Option<Vec<u8>> {
        let Some(copies) = self.git.copies() else { return self.file_as_it_stood(snap, path) };
        let path = store_path(path)?;
        let stood = (*snap.stood.get(&path)?)?;
        let copy = self.copied(copies, &path).filter(|copy| copy.stood == Some(stood))?;
        (at(&self.git.store().join(path.as_str())) == Some(stood)).then_some(copy.bytes)
    }

    pub(crate) fn copied(&self, copies: &dyn WorkingCopies, path: &RelPath) -> Option<WorkingCopy> {
        self.is_a_file(path.as_str()).then(|| copies.copy(path)).flatten().filter(|copy| !is_ciphertext(&copy.bytes))
    }

    fn is_a_file(&self, path: &str) -> bool {
        std::fs::symlink_metadata(self.git.store().join(path)).is_ok_and(|meta| meta.is_file())
    }

    pub(crate) fn takes_what_is_clean(
        &self,
        snap: &Snapshot,
        asked: &[&str],
        read: impl Fn(&str) -> Option<Vec<u8>>,
    ) -> Result<(), StagedTreeError> {
        let is_read = |path: &str| path.ends_with(".md") || asked.contains(&path);
        let wanted = snap.index.iter().filter(|(path, _)| is_read(path));
        let wanted: Vec<(&str, &str)> = wanted.map(|(path, id)| (path.as_str(), id.as_str())).collect();
        let unread = self.unread(&wanted);
        if unread.is_empty() {
            return Ok(());
        }
        let differing = self.differing(snap)?;
        let clean = unread.into_iter().filter(|(path, _)| !differing.contains(*path));
        self.remember(clean.filter_map(|(path, id)| Some((path, id, read(path)?))));
        Ok(())
    }

    fn versions<'p>(&self, snap: &Snapshot, blobs: &[(&'p str, &str)]) -> Result<Texts<'p>, StagedTreeError> {
        let unread = self.unread(blobs);
        let is_staged = |(path, id): &&(&str, &str)| snap.index.get(*path).map(String::as_str) == Some(*id);
        let staged: Vec<&str> = unread.iter().filter(is_staged).map(|(path, _)| *path).collect();
        if !staged.is_empty() {
            self.reads_what_is_clean(snap, &staged)?;
        }
        self.texts_of(blobs)
    }

    pub(crate) fn working_file(&self, path: &str) -> Option<Vec<u8>> {
        let read = self.is_a_file(path).then(|| std::fs::read(self.git.store().join(path)).ok()).flatten();
        read.filter(|bytes| !is_ciphertext(bytes))
    }
}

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
        let dir = under.map(|d| format!("{d}/"));
        let staged = snap.staged();
        let is_under = |path: &String| dir.as_ref().is_none_or(|dir| path.starts_with(dir));
        let (gone, held): (Vec<String>, Vec<String>) =
            staged.into_iter().filter(is_under).partition(|path| snap.entry(path).is_none());
        let is_added = |path: &String| snap.head_entry(path).is_none();
        if gone.is_empty() || !held.iter().any(is_added) {
            let is_wanted = |path: &&String| match change {
                Change::Written => true,
                Change::Added => is_added(path),
                Change::Modified => !is_added(path),
            };
            let unread = |path: &String| StagedTreeError(format!("git ls-files: a path pinax cannot read: {path}"));
            return held.iter().filter(is_wanted).map(|path| store_path(path).ok_or_else(|| unread(path))).collect();
        }
        self.settles().map_err(|why| StagedTreeError(why.to_string()))?;
        // D-042
        let mut args = vec!["diff", "--cached", "--name-status", "-z", "--find-renames"];
        if let Some(dir) = &dir {
            args.extend(["--", dir.as_str()]);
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
        let bytes = self.versions(&snap, &held)?;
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
            .versions(&snap, &held)?
            .into_iter()
            .filter_map(|(path, data)| Some((store_path(path)?, String::from_utf8_lossy(&data).into_owned())))
            .collect())
    }

    fn last_removed(&self, path: &RelPath) -> Result<Option<String>, StagedTreeError> {
        if !self.snapshot()?.has_head {
            return Ok(None);
        }
        let options = ["--no-optional-locks", "log", "-1", "--raw", "-z", "--no-renames", "--abbrev=40", "--format="];
        let args = options.into_iter().chain(["HEAD", "--", path.as_str()]);
        let last = raw_changes(&self.staged_output(None, "log", args)?).pop();
        let Some(id) = last.filter(|last| last.kind == ChangeKind::Deleted).and_then(|last| last.old) else {
            return Ok(None);
        };
        let text = self.texts_of(&[(path.as_str(), id.0.as_str())])?.pop_last();
        Ok(text.and_then(|(_, text)| String::from_utf8(text).ok()))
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
        assert!(matches!(repo.texts_read(&[("p.md", "a")], Some(past)), Err(BlobsStopped::Overrun)));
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
    fn a_text_is_as_git_checks_it_out() {
        let (dir, repo) = crate::repo::tests::repo(&[(".gitattributes", "*.md eol=crlf\n"), ("p.md", "a\n")]);
        std::fs::remove_file(dir.path().join("p.md")).expect("removed");
        crate::repo::tests::git(dir.path(), &["checkout", "--", "p.md"]);
        let p = RelPath::new("p.md").expect("a path");
        let staged = repo.texts(std::slice::from_ref(&p)).expect("the index");
        assert_eq!(staged[&p], "a\r\n", "the working file, which is the entry's");
        assert_eq!(repo.head_texts(std::slice::from_ref(&p)).expect("HEAD")[&p], "a\r\n", "as git checks it out");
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
