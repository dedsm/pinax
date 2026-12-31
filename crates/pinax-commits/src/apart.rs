use pinax_capture::log;
use pinax_capture::rotate::{Archive, Block, Limits, Moved, Rotated, Rotation, rotated};
use pinax_gate::message_rules;
use pinax_kernel::message;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, log_path};
use pinax_links::blanking::texts;
use pinax_pages::discover::pages;
use pinax_pages::milestones::{Coded, coded};

use crate::commit::Store;
use crate::ports::{HeldIndex, HoldError, HoldIndex, Holds, Index, Judged, Recorded, Stands, Unfinished};
use crate::post_commit::PushOwed;
use crate::reindex_staged::{Regenerated, regenerated};
use crate::writeset::{generated_files, git_refusal};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sides<T> {
    pub committed: T,
    pub file: T,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kept {
    Committed { past_the_index: Option<String>, push: PushOwed },
    InTheFile,
}

#[derive(Clone, Copy, Debug)]
pub struct OnPage<'a> {
    pub path: &'a RelPath,
    pub title: &'a str,
}

#[derive(Clone, Copy, Debug)]
pub enum LogEdit<'a> {
    Adds(&'a str),
    TakesBack(&'a str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryGone;

impl<'a> LogEdit<'a> {
    fn undone(self) -> LogEdit<'a> {
        match self {
            LogEdit::Adds(entry) => LogEdit::TakesBack(entry),
            LogEdit::TakesBack(entry) => LogEdit::Adds(entry),
        }
    }

    fn on(self, text: Option<&str>) -> Result<String, EntryGone> {
        match self {
            LogEdit::Adds(entry) => Ok(log::insert(text, entry)),
            LogEdit::TakesBack(entry) => text.and_then(|text| log::without(text, entry)).ok_or(EntryGone),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Whole<'a> {
    Added(&'a str),
    Removed(&'a str),
    SavedThenRemoved(&'a str),
}

#[derive(Clone, Copy, Debug)]
pub struct OnFile<'a> {
    pub path: &'a RelPath,
    pub named: &'a str,
    pub whole: Whole<'a>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WholeFile {
    pub path: RelPath,
    pub named: String,
    pub text: String,
    pub is_added: bool,
}

impl WholeFile {
    fn on(&self) -> OnFile<'_> {
        let whole = if self.is_added { Whole::Added(&self.text) } else { Whole::Removed(&self.text) };
        OnFile { path: &self.path, named: &self.named, whole }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Becomes<'t> {
    pub was: Sides<&'t str>,
    pub now: Sides<Option<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Differs {
    InTheFile(RelPath),
    InTheCommit(RelPath),
}

impl From<EntryGone> for Refusal {
    fn from(_: EntryGone) -> Refusal {
        Refusal::new(RefusalCode::BadValue, format!("`{}` has no such entry now. Try again.", log_path()))
    }
}

impl From<Differs> for Refusal {
    fn from(differs: Differs) -> Refusal {
        let why = match differs {
            Differs::InTheFile(path) => format!("`{path}` is not as it was read. Try again."),
            Differs::InTheCommit(path) => format!("`{path}` is not as it was read in the last commit. Try again."),
        };
        Refusal::new(RefusalCode::BadValue, why)
    }
}

const THEN_AGAIN: &str = "Put that right, then try again.";

pub fn right_then_again(refusal: &Refusal) -> Refusal {
    Refusal::new(refusal.code(), format!("{}\n{THEN_AGAIN}", refusal.message().trim_end()))
}

impl Unfinished {
    fn named(self) -> (&'static str, &'static str) {
        match self {
            Unfinished::Merge => ("A merge", "merge"),
            Unfinished::CherryPick => ("A cherry-pick", "cherry-pick"),
            Unfinished::Revert => ("A revert", "revert"),
            Unfinished::Rebase => ("A rebase", "rebase"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotKept {
    Taken,
    Failed(String),
}

impl From<HoldError> for NotKept {
    fn from(error: HoldError) -> NotKept {
        match error {
            HoldError::Taken => NotKept::Taken,
            HoldError::Git(why) => NotKept::Failed(why),
            HoldError::Unfinished(what) => {
                let (named, verb) = what.named();
                NotKept::Failed(format!(
                    "{named} is not finished in this store: finish it, or drop it with `git {verb} --abort`"
                ))
            }
        }
    }
}

impl From<Undone> for NotKept {
    fn from(Undone { halted, stay }: Undone) -> NotKept {
        if !stay.is_empty() {
            return NotKept::Failed(format!("what it wrote is still there: {}", stay.join("; ")));
        }
        NotKept::Failed(match halted {
            Halted::Refused(refusal) => refusal.message().to_owned(),
            Halted::Said(recorded) => recorded.what_it_said(),
        })
    }
}

impl From<NotKept> for Refusal {
    fn from(not_kept: NotKept) -> Refusal {
        match not_kept {
            NotKept::Taken => not_held(HoldError::Taken),
            NotKept::Failed(why) => right_then_again(&Refusal::new(RefusalCode::BadValue, why)),
        }
    }
}

pub(crate) fn not_held(error: HoldError) -> Refusal {
    match error {
        HoldError::Taken => Refusal::new(
            RefusalCode::BadValue,
            "Another program is using git in this store: it holds `.git/index.lock`. Let it finish, then try again. If \
             none is running, remove that file.",
        ),
        HoldError::Unfinished(what) => {
            let (named, verb) = what.named();
            let why = format!(
                "{named} is not finished in this store. Finish it, or drop it with `git {verb} --abort`, then try again."
            );
            Refusal::new(RefusalCode::DirtyTree, why)
        }
        HoldError::Git(why) => right_then_again(&Refusal::new(RefusalCode::BadValue, why)),
    }
}

fn is_staged(named: &str, it: &str) -> Refusal {
    let why = format!(
        "{named} is staged: a session is about to save {it}, and its commit would take the change back. Try again once \
         it has."
    );
    Refusal::new(RefusalCode::ForeignStaged, why)
}

fn is_whole(OnPage { path, title }: OnPage<'_>, held: &dyn HeldIndex) -> Result<(), Refusal> {
    match held.stands(path).map_err(git_refusal)? {
        Stands::Committed => Ok(()),
        Stands::Staged => Err(is_staged(&format!("“{title}”"), "this page")),
        Stands::Unknown => Err(Refusal::new(
            RefusalCode::BadValue,
            format!("“{title}” was never saved. Run `pinax commit {path}` first, then try again."),
        )),
    }
}

fn log_is_free(log: &RelPath, held: &dyn HeldIndex) -> Result<(), Refusal> {
    match held.stands(log).map_err(git_refusal)? {
        Stands::Committed | Stands::Unknown => Ok(()),
        Stands::Staged => Err(is_staged(&format!("`{log}`"), "it")),
    }
}

pub(crate) struct Written<'a> {
    pub(crate) path: RelPath,
    pub(crate) named: String,
    pub(crate) was: Option<String>,
    pub(crate) now: Option<String>,
    pub(crate) in_the_log: Option<InTheLog<'a>>,
}

pub(crate) enum InTheLog<'a> {
    Entry { edit: LogEdit<'a>, moved: Option<Moved> },
    Archived(Block),
}

impl Written<'_> {
    fn without_the_change(&self, now: Option<&[u8]>) -> Option<String> {
        let now = std::str::from_utf8(now?).ok()?;
        match self.in_the_log.as_ref()? {
            InTheLog::Entry { edit, moved } => {
                let without = edit.undone().on(Some(now)).ok();
                match moved {
                    Some(moved) => Some(moved.put_back(without.as_deref().unwrap_or(now))),
                    None => without,
                }
            }
            InTheLog::Archived(moved) => moved.taken_out(now),
        }
    }

    fn is_as_read(&self, store: &Store<'_>) -> bool {
        match (&self.was, store.files.read_text_anew(&self.path)) {
            (Some(was), Ok(now)) => *was == now,
            (None, Err(ReadError::Missing)) => true,
            _ => false,
        }
    }

    fn write(&self, store: &Store<'_>) -> Result<(), Refusal> {
        let (written, how) = match (&self.was, &self.now) {
            (_, None) => (store.writer.remove(&self.path), "removed"),
            (Some(_), Some(now)) => (store.writer.replace(&self.path, now.as_bytes()), "written"),
            (None, Some(now)) => (store.writer.write(&self.path, now.as_bytes()), "written"),
        };
        written.map_err(|why| {
            self.leaves_no_part(store);
            let why = Refusal::new(RefusalCode::BadValue, format!("{}: cannot be {how} ({why})", self.path));
            right_then_again(&why)
        })
    }

    fn leaves_no_part(&self, store: &Store<'_>) {
        let (None, Some(now)) = (&self.was, &self.now) else { return };
        if store.files.read_raw_anew(&self.path).is_ok_and(|part| now.as_bytes().starts_with(&part)) {
            let _ = store.writer.remove(&self.path);
        }
    }
}

struct Before<'a> {
    store: &'a Store<'a>,
    files: Vec<(RelPath, Option<Vec<u8>>)>,
}

impl Before<'_> {
    fn of<'a>(paths: impl IntoIterator<Item = RelPath>, store: &'a Store<'a>) -> Result<Before<'a>, Refusal> {
        let read = |path: RelPath| match store.files.read_raw_anew(&path) {
            Ok(bytes) => Ok((path, Some(bytes))),
            Err(ReadError::Missing) => Ok((path, None)),
            Err(error) => Err(Refusal::new(RefusalCode::BadValue, format!("{path}: cannot be read ({error})"))),
        };
        Ok(Before { store, files: paths.into_iter().map(read).collect::<Result<_, _>>()? })
    }

    fn comes_back(&self, wrote: &[Written<'_>]) -> Vec<String> {
        let mut stay = Vec::new();
        for (path, was) in &self.files {
            let now = self.store.files.read_raw_anew(path).ok();
            if now == *was {
                continue;
            }
            let Some(wrote) = wrote.iter().find(|wrote| wrote.path == *path) else { continue };
            if now.as_deref() != wrote.now.as_deref().map(str::as_bytes) {
                let without = wrote.without_the_change(now.as_deref());
                if without.is_none_or(|text| self.store.writer.replace(path, text.as_bytes()).is_err()) {
                    stay.push(format!("{path}: written by another program meanwhile, so it keeps the change"));
                }
                continue;
            }
            let back = match (was, now) {
                (Some(bytes), Some(_)) => self.store.writer.replace(path, bytes),
                (Some(bytes), None) => self.store.writer.write(path, bytes),
                (None, _) => self.store.writer.remove(path),
            };
            stay.extend(back.err().map(|why| format!("{path}: cannot be put back ({why})")));
        }
        stay
    }
}

pub(crate) enum Halted {
    Said(Recorded),
    Refused(Refusal),
}

impl From<Refusal> for Halted {
    fn from(refusal: Refusal) -> Halted {
        Halted::Refused(refusal)
    }
}

pub(crate) struct Undone {
    pub(crate) halted: Halted,
    pub(crate) stay: Vec<String>,
}

impl From<Refusal> for Undone {
    fn from(refusal: Refusal) -> Undone {
        Undone { halted: refusal.into(), stay: Vec::new() }
    }
}

impl From<Undone> for Refusal {
    fn from(Undone { halted, stay }: Undone) -> Refusal {
        let refusal = match halted {
            Halted::Refused(refusal) => refusal,
            Halted::Said(recorded) => right_then_again(&Refusal::new(RefusalCode::GateFailed, recorded.what_it_said())),
        };
        and_what_stays(&refusal, &stay)
    }
}

pub(crate) fn and_what_stays(refusal: &Refusal, stay: &[String]) -> Refusal {
    let said: Vec<&str> = std::iter::once(refusal.message()).chain(stay.iter().map(String::as_str)).collect();
    Refusal::new(refusal.code(), said.join("\n"))
}

#[derive(Default)]
pub(crate) struct Change<'a> {
    pub(crate) texts: Vec<(RelPath, String)>,
    pub(crate) gone: Vec<RelPath>,
    pub(crate) files: Vec<Written<'a>>,
    pub(crate) is_staged: bool,
    pub(crate) written: usize,
    pub(crate) is_of_no_page: bool,
}

impl<'a> Change<'a> {
    fn committed(&self) -> impl Iterator<Item = &RelPath> {
        self.texts.iter().map(|(path, _)| path).chain(&self.gone)
    }

    fn paths(&self, store: &Store<'_>) -> Vec<RelPath> {
        let written = self.files.iter().map(|file| &file.path);
        let mut paths: Vec<RelPath> = self.committed().chain(written).cloned().collect();
        if !self.is_of_no_page {
            paths.extend(generated_files(store.generated));
        }
        paths.sort();
        paths.dedup();
        paths
    }

    fn message(&self) -> String {
        let log = log_path();
        let is_logged = self.committed().any(|path| *path == log);
        let pages = self.committed().filter(|path| **path != log).map(RelPath::as_str);
        message::generated(pages, is_logged).unwrap_or_default()
    }

    fn logs(
        &mut self,
        logged: LogEdit<'a>,
        store: &Store<'_>,
        held: &dyn HeldIndex,
    ) -> Result<Result<(), EntryGone>, Refusal> {
        let log = log_path();
        log_is_free(&log, held)?;
        let was = match store.files.read_text(&log) {
            Ok(text) => Some(text),
            Err(ReadError::Missing) => None,
            Err(error) => return Err(unread(&log, error)),
        };
        let committed = logged.on(held.of_the_commit().staged_text(&log).map_err(git_refusal)?.as_deref());
        let (Ok(committed), Ok(now)) = (committed, logged.on(was.as_deref())) else { return Ok(Err(EntryGone)) };
        self.enters(logged, was, Sides { committed, file: now }, store, held)?;
        Ok(Ok(()))
    }

    // D-097
    pub(crate) fn enters(
        &mut self,
        edit: LogEdit<'a>,
        was: Option<String>,
        mut now: Sides<String>,
        store: &Store<'_>,
        held: &dyn HeldIndex,
    ) -> Result<(), Refusal> {
        let is_whole = matches!(edit, LogEdit::Adds(_)) && now.committed == now.file;
        let archived = if is_whole { archived(&now.file, store, held)? } else { None };
        let moved = archived.map(|Rotated { archives, log, moved, .. }| {
            for Archive { path, was, now, moved } in archives {
                self.texts.push((path.clone(), now.clone()));
                let named = format!("`{path}`");
                let in_the_log = Some(InTheLog::Archived(moved));
                self.files.push(Written { path, named, was, now: Some(now), in_the_log });
            }
            now = Sides { committed: log.clone(), file: log };
            moved
        });
        let (log, in_the_log) = (log_path(), Some(InTheLog::Entry { edit, moved }));
        let named = format!("`{log}`");
        self.texts.push((log.clone(), now.committed));
        self.files.push(Written { path: log, named, was, now: Some(now.file), in_the_log });
        Ok(())
    }

    fn whole<E: From<Refusal> + From<Differs>>(
        &mut self,
        OnFile { path, named, whole }: &OnFile<'_>,
        store: &Store<'_>,
        held: &dyn HeldIndex,
    ) -> Result<Option<(RelPath, String)>, E> {
        let stands = held.stands(path).map_err(git_refusal)?;
        if stands == Stands::Staged {
            return Err(is_staged(named, "it").into());
        }
        let file = match store.files.read_text(path) {
            Ok(text) => Some(text),
            Err(ReadError::Missing) => None,
            Err(error) => return Err(unread(path, error).into()),
        };
        let kept = |text: &str| ((*path).clone(), text.to_owned());
        let (was, now) = match whole {
            Whole::Added(text) => (None, Some((*text).to_owned())),
            Whole::Removed(text) | Whole::SavedThenRemoved(text) => (Some((*text).to_owned()), None),
        };
        if file != was {
            return Err(Differs::InTheFile((*path).clone()).into());
        }
        let mut unsaved = None;
        match (whole, stands) {
            (Whole::Added(text), Stands::Unknown) => self.texts.push(kept(text)),
            (Whole::SavedThenRemoved(text), Stands::Unknown) => unsaved = Some(kept(text)),
            (Whole::Removed(text) | Whole::SavedThenRemoved(text), Stands::Committed)
                if held.of_the_commit().staged_text(path).map_err(git_refusal)?.as_deref() == Some(*text) => {}
            _ => return Err(Differs::InTheCommit((*path).clone()).into()),
        }
        if now.is_none() {
            self.gone.push((*path).clone());
        }
        self.files.push(Written { path: (*path).clone(), named: (*named).to_owned(), was, now, in_the_log: None });
        Ok(unsaved)
    }

    // D-101
    fn codes(&mut self, store: &Store<'_>, commit: &dyn Index) -> Result<(), Refusal> {
        let staged = if self.is_staged { commit.staged(false).map_err(git_refusal)? } else { Vec::new() };
        let staged = pages(&staged.iter().filter_map(|path| RelPath::new(path).ok()).collect::<Vec<_>>());
        let Ok(mut typed) = commit.staged_texts(&staged) else { return Ok(()) };
        let removed: Vec<RelPath> =
            staged.iter().filter(|path| !typed.contains_key(*path)).chain(&self.gone).cloned().collect();
        let apart = pages(&self.texts.iter().map(|(path, _)| path.clone()).collect::<Vec<_>>());
        typed.extend(self.texts.iter().filter(|(path, _)| apart.contains(path)).cloned());
        for (path, typed) in typed {
            let committed = || {
                let own = commit.head_texts(std::slice::from_ref(&path)).map_err(git_refusal)?;
                let moved = if own.is_empty() { commit.head_texts(&removed).map_err(git_refusal)? } else { own };
                Ok::<_, Refusal>(moved.values().map(|text| texts(text)).collect())
            };
            let Some(coded) = coded(&texts(&typed), committed)? else { continue };
            self.is_given(&path, &typed, &coded, store);
            self.texts.retain(|(of, _)| *of != path);
            self.texts.push((path, coded.text));
        }
        Ok(())
    }

    fn is_given(&mut self, path: &RelPath, typed: &str, coded: &Coded, store: &Store<'_>) {
        if let Some(file) = self.files.iter_mut().find(|file| file.path == *path) {
            file.now = file.now.take().map(|now| coded.onto(typed, &now));
            return;
        }
        let Ok(was) = store.files.read_text_anew(path) else { return };
        let now = coded.onto(typed, &was);
        if now != was {
            let named = format!("`{path}`");
            self.files.push(Written { path: path.clone(), named, was: Some(was), now: Some(now), in_the_log: None });
        }
    }

    fn is_as_read(&self, store: &Store<'_>) -> Result<(), Refusal> {
        let theirs = self.files.iter().find(|file| !file.is_as_read(store));
        theirs.map_or(Ok(()), |theirs| {
            let why = format!("Another program wrote {} just now. Try again.", theirs.named);
            Err(Refusal::new(RefusalCode::BadValue, why))
        })
    }

    fn written(&mut self, store: &Store<'_>) -> Result<(), Refusal> {
        self.is_as_read(store)?;
        for file in &self.files {
            file.write(store)?;
            self.written += 1;
        }
        Ok(())
    }

    fn placed(&mut self, store: &Store<'_>, held: &dyn HeldIndex) -> Result<(), Halted> {
        let (commit, log) = (held.of_the_commit(), log_path());
        let (mut last, pages): (Vec<_>, Vec<_>) = self.texts.iter().cloned().partition(|(path, _)| *path == log);
        commit.place(&pages).map_err(git_refusal)?;
        self.gone.iter().try_for_each(|path| commit.remove(path)).map_err(git_refusal)?;
        let made = (!self.is_of_no_page).then(|| regenerated(store.generated, commit, store.files).ok()).flatten();
        for Regenerated { path, text, file } in made.unwrap_or_default() {
            if let Some(was) = file {
                let (named, now) = (format!("`{path}`"), Some(text.clone()));
                self.files.push(Written { path: path.clone(), named, was, now, in_the_log: None });
            }
            last.push((path, text));
        }
        Ok(commit.place(&last).map_err(git_refusal)?)
    }

    fn recorded(&mut self, message: &str, store: &Store<'_>, held: &dyn HeldIndex) -> Result<Recorded, Halted> {
        self.placed(store, held)?;
        let mut judged = held.judged(store.judge);
        if judged.is_right
            && let Some(why) = message_rules::commit_msg(Ok(message))
        {
            judged = Judged { is_right: false, said: format!("{}error: {why}\n", judged.said) };
        }
        if !judged.is_right {
            return Err(Halted::Said(Recorded { ok: false, stdout: Vec::new(), stderr: judged.said }));
        }
        self.written(store)?;
        let recorded = held.commit(message).map_err(git_refusal)?;
        let recorded = Recorded { stderr: format!("{}{}", judged.said, recorded.stderr), ..recorded };
        if recorded.ok { Ok(recorded) } else { Err(Halted::Said(recorded)) }
    }

    pub(crate) fn carried_out(
        &mut self,
        message: &str,
        store: &Store<'_>,
        held: &dyn HeldIndex,
    ) -> Result<Option<Recorded>, Undone> {
        self.codes(store, held.of_the_commit())?;
        let before = Before::of(self.paths(store), store)?;
        let is_committed = self.is_staged || self.committed().next().is_some();
        let done = if is_committed {
            self.recorded(message, store, held).map(Some)
        } else {
            self.written(store).map(|()| None).map_err(Halted::Refused)
        };
        done.map_err(|halted| Undone { halted, stay: before.comes_back(&self.files[..self.written]) })
    }
}

fn archived(log: &str, store: &Store<'_>, held: &dyn HeldIndex) -> Result<Option<Rotated>, Refusal> {
    let Ok(Rotation::Rotated(rotated)) = rotated(log, store.files, Limits::default()) else { return Ok(None) };
    for Archive { path, was, .. } in &rotated.archives {
        let is_staged = held.stands(path).map_err(git_refusal)? == Stands::Staged;
        if is_staged || held.of_the_commit().staged_text(path).map_err(git_refusal)? != *was {
            return Ok(None);
        }
    }
    Ok(Some(rotated))
}

fn unread(path: &RelPath, error: ReadError) -> Refusal {
    let code = if error == ReadError::Missing { RefusalCode::NotFound } else { RefusalCode::BadValue };
    right_then_again(&Refusal::new(code, format!("{path}: cannot be read ({error})")))
}

fn followed(held: Box<dyn HeldIndex + '_>, paths: &[RelPath]) -> Kept {
    let put_right = || paths.iter().map(RelPath::as_str).collect::<Vec<_>>().join(" ");
    let past_the_index = held
        .follow(paths)
        .err()
        .map(|why| format!("Git's index does not hold it yet ({why}): run `git reset -q -- {}`.", put_right()));
    Kept::Committed { past_the_index, push: PushOwed(()) }
}

struct Read<'a> {
    page: OnPage<'a>,
    texts: Sides<String>,
}

impl<'a> Read<'a> {
    fn of(page: OnPage<'a>, store: &Store<'_>, held: &dyn HeldIndex) -> Result<Read<'a>, Refusal> {
        let path = page.path;
        let file = store.files.read_text(path).map_err(|error| unread(path, error))?;
        is_whole(page, held)?;
        let committed = held.of_the_commit().staged_text(path).map_err(git_refusal)?;
        let committed =
            committed.ok_or_else(|| Refusal::new(RefusalCode::BadValue, format!("{path}: git holds no text of it")))?;
        Ok(Read { page, texts: Sides { committed, file } })
    }

    fn sides(&self) -> Sides<&str> {
        Sides { committed: &self.texts.committed, file: &self.texts.file }
    }

    fn becomes(&self, now: Sides<Option<String>>, change: &mut Change<'_>) {
        let Read { page: OnPage { path, title }, texts } = self;
        if let Some(text) = now.committed.filter(|text| *text != texts.committed) {
            change.texts.push(((*path).clone(), text));
        }
        if let Some(now) = now.file.filter(|text| *text != texts.file) {
            let (named, was) = (format!("“{title}”"), Some(texts.file.clone()));
            change.files.push(Written { path: (*path).clone(), named, was, now: Some(now), in_the_log: None });
        }
    }
}

// D-055
pub fn commit_apart<E: From<Refusal> + From<EntryGone> + From<Differs>>(
    page: OnPage<'_>,
    logged: Option<LogEdit<'_>>,
    edit: impl FnOnce(Sides<&str>) -> Result<Sides<Option<String>>, E>,
    store: &Store<'_>,
    index: &dyn HoldIndex,
) -> Result<Option<Kept>, E> {
    let edit = |pages: &mut [Becomes<'_>]| {
        pages[0].now = edit(pages[0].was.clone())?;
        Ok(Vec::new())
    };
    commit_together(&[page], logged, edit, store, index)
}

// D-070
pub fn commit_together<E: From<Refusal> + From<EntryGone> + From<Differs>>(
    pages: &[OnPage<'_>],
    logged: Option<LogEdit<'_>>,
    edit: impl FnOnce(&mut [Becomes<'_>]) -> Result<Vec<WholeFile>, E>,
    store: &Store<'_>,
    index: &dyn HoldIndex,
) -> Result<Option<Kept>, E> {
    let is_named_again = |(at, page): (usize, &OnPage<'_>)| pages[..at].iter().any(|other| other.path == page.path);
    if let Some((_, OnPage { path, .. })) = pages.iter().enumerate().find(|page| is_named_again(*page)) {
        return Err(Refusal::new(RefusalCode::BadValue, format!("{path}: changed twice in one commit")).into());
    }
    let held = index.hold(Holds::TheLastCommit).map_err(not_held)?;
    let read: Vec<Read<'_>> =
        pages.iter().map(|page| Read::of(*page, store, held.as_ref())).collect::<Result<_, _>>()?;
    if logged.is_some() {
        log_is_free(&log_path(), held.as_ref())?;
    }
    let unchanged = Sides { committed: None, file: None };
    let mut edited: Vec<Becomes<'_>> =
        read.iter().map(|read| Becomes { was: read.sides(), now: unchanged.clone() }).collect();
    let files = edit(&mut edited)?;
    let mut change = Change::default();
    for (read, Becomes { now, .. }) in read.iter().zip(edited) {
        read.becomes(now, &mut change);
    }
    for file in &files {
        change.whole::<E>(&file.on(), store, held.as_ref())?;
    }
    if let Some(logged) = logged {
        change.logs(logged, store, held.as_ref())??;
    }
    change.files.sort_by_key(|file| file.now.is_none());
    let is_committed = change.committed().next().is_some();
    let is_written = !change.files.is_empty();
    change.carried_out(&change.message(), store, held.as_ref()).map_err(Refusal::from)?;
    Ok(match (is_committed, is_written) {
        (false, false) => None,
        (false, true) => Some(Kept::InTheFile),
        (true, _) => Some(followed(held, &change.paths(store))),
    })
}

// D-063
pub fn commit_whole<E: From<Refusal> + From<EntryGone> + From<Differs>>(
    files: &[OnFile<'_>],
    logged: Option<LogEdit<'_>>,
    store: &Store<'_>,
    index: &dyn HoldIndex,
) -> Result<Kept, E> {
    let held = index.hold(Holds::TheLastCommit).map_err(not_held)?;
    let mut change = Change::default();
    let mut unsaved = Vec::new();
    for file in files {
        unsaved.extend(change.whole::<E>(file, store, held.as_ref())?);
    }
    if let Some(logged) = logged {
        change.logs(logged, store, held.as_ref())??;
    }
    change.files.sort_by_key(|file| file.now.is_none());
    change.is_as_read(store)?;
    let is_first_saved = !unsaved.is_empty();
    for text in unsaved {
        let mut first = Change { texts: vec![text], ..Change::default() };
        first.carried_out(&first.message(), store, held.as_ref()).map_err(Refusal::from)?;
    }
    let paths = change.paths(store);
    match change.carried_out(&change.message(), store, held.as_ref()).map_err(Refusal::from) {
        Ok(_) => Ok(followed(held, &paths)),
        Err(refusal) => {
            if is_first_saved {
                let _ = held.follow(&paths);
            }
            Err(refusal.into())
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Becoming {
    pub path: RelPath,
    pub text: Option<String>,
}

impl Becoming {
    fn planned(self, change: &mut Change<'_>, store: &Store<'_>, held: &dyn HeldIndex) -> Result<(), NotKept> {
        let Becoming { path, text: now } = self;
        let stands = held.stands(&path).map_err(|why| NotKept::Failed(why.to_string()))?;
        if stands == Stands::Staged {
            return Err(NotKept::Failed(format!("{path} is staged, and not committed yet")));
        }
        let was = match store.files.read_text_anew(&path) {
            Ok(text) => Some(text),
            Err(ReadError::Missing) => None,
            Err(why) => return Err(NotKept::Failed(format!("{path}: cannot be read ({why})"))),
        };
        match &now {
            Some(text) => change.texts.push((path.clone(), text.clone())),
            None if stands == Stands::Committed => change.gone.push(path.clone()),
            None => {}
        }
        if was != now {
            change.files.push(Written { named: format!("`{path}`"), path, was, now, in_the_log: None });
        }
        Ok(())
    }
}

fn leaves_no_folder(paths: &[RelPath], store: &Store<'_>) {
    for path in paths {
        let folders = path.as_str().rmatch_indices('/').map(|(at, _)| RelPath::new(&path.as_str()[..at]));
        for folder in folders.flatten() {
            let _ = store.writer.remove_empty_dir(&folder);
        }
    }
}

// D-098
pub fn commit_files(
    files: Vec<Becoming>,
    message: &str,
    store: &Store<'_>,
    index: &dyn HoldIndex,
) -> Result<Kept, NotKept> {
    let held = index.hold(Holds::TheLastCommit)?;
    let mut change = Change { is_of_no_page: true, ..Change::default() };
    for file in files {
        file.planned(&mut change, store, held.as_ref())?;
    }
    change.files.sort_by_key(|file| file.now.is_none());
    let paths = change.paths(store);
    match change.carried_out(message, store, held.as_ref()) {
        Ok(_) => Ok(followed(held, &paths)),
        Err(undone) => {
            leaves_no_folder(&paths, store);
            Err(undone.into())
        }
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::{MemoryStore, StoreFiles, StoreWriter, WriteError};

    use super::*;
    use crate::ports::{Judge, MemoryHold, MemoryIndex};

    const COMMITTED: Kept = Kept::Committed { past_the_index: None, push: PushOwed(()) };

    const TITLE: &str = "The mast";

    const UNASKED: Judge<'static> = &|_| Judged { is_right: true, said: String::new() };

    struct WrittenOver<'a>(&'a MemoryStore);

    impl StoreWriter for WrittenOver<'_> {
        fn write(&self, path: &RelPath, bytes: &[u8]) -> Result<(), WriteError> {
            self.0.write(path, bytes)?;
            self.0.write(path, b"theirs")
        }

        fn remove(&self, path: &RelPath) -> Result<(), WriteError> {
            self.0.remove(path)
        }
    }

    fn path() -> RelPath {
        RelPath::new("projects/a.md").expect("a path")
    }

    fn files() -> MemoryStore {
        MemoryStore::new().with(path(), "file")
    }

    fn index(files: &MemoryStore) -> MemoryIndex<MemoryStore> {
        MemoryIndex::new(&[("projects/a.md", "committed")], files.clone())
    }

    fn run(
        files: &MemoryStore,
        held: &MemoryHold<MemoryStore>,
        to: [Option<&str>; 2],
    ) -> Result<Option<Kept>, Refusal> {
        let store = Store { files, writer: files, generated: &[], judge: UNASKED };
        let edit = |sides: Sides<&str>| {
            assert_eq!(sides, Sides { committed: "committed", file: "file" });
            let [committed, file] = to.map(|text| text.map(str::to_owned));
            Ok(Sides { committed, file })
        };
        commit_apart(OnPage { path: &path(), title: TITLE }, None, edit, &store, held)
    }

    #[test]
    fn each_side_is_written_with_its_own_text() {
        let files = files();
        let held = MemoryHold::of(index(&files));
        assert_eq!(run(&files, &held, [Some("COMMITTED"), Some("FILE")]), Ok(Some(COMMITTED)));
        assert_eq!(held.index.indexed("projects/a.md").as_deref(), Some("COMMITTED"));
        assert_eq!(files.read_text(&path()).as_deref(), Ok("FILE"));
        assert_eq!(*held.index.commits.borrow(), ["projects: 1 file"]);
        assert!(held.followed.borrow().contains(&path()));
    }

    #[test]
    fn a_side_that_holds_it_already_is_left_and_nothing_to_write_commits_nothing() {
        let files = files();
        let held = MemoryHold::of(index(&files));
        assert_eq!(run(&files, &held, [None, Some("FILE")]), Ok(Some(Kept::InTheFile)));
        assert_eq!(files.read_text(&path()).as_deref(), Ok("FILE"));
        assert!(held.index.commits.borrow().is_empty());
        let files = self::files();
        assert_eq!(run(&files, &MemoryHold::of(index(&files)), [None, None]), Ok(None));
    }

    const ENTRY: &str = "- 2026-12-09 — mine";

    fn logging(
        files: &MemoryStore,
        held: &MemoryHold<MemoryStore>,
        logged: LogEdit<'_>,
        to: Option<&str>,
    ) -> Result<Option<Kept>, Refusal> {
        let store = Store { files, writer: files, generated: &[], judge: UNASKED };
        let edit = |_: Sides<&str>| -> Result<_, Refusal> {
            Ok(Sides { committed: to.map(str::to_owned), file: to.map(str::to_owned) })
        };
        commit_apart(OnPage { path: &path(), title: TITLE }, Some(logged), edit, &store, held)
    }

    fn with_a_log(committed: &str, file: &str) -> (MemoryStore, MemoryIndex<MemoryStore>) {
        let files = files().with(log_path(), file);
        let index = MemoryIndex::new(&[("projects/a.md", "committed"), ("log.md", committed)], files.clone());
        (files, index)
    }

    #[test]
    fn an_entry_goes_with_the_page_into_each_side_of_the_log_and_is_taken_back_from_both() {
        let (files, index) = with_a_log("# L\n\n- old\n", "# L\n\n- theirs\n- old\n");
        let held = MemoryHold::of(index);
        assert_eq!(logging(&files, &held, LogEdit::Adds(ENTRY), Some("NEW")), Ok(Some(COMMITTED)));
        assert_eq!(held.index.indexed("log.md"), Some(format!("# L\n\n{ENTRY}\n- old\n")));
        assert_eq!(files.read_text(&log_path()), Ok(format!("# L\n\n{ENTRY}\n- theirs\n- old\n")));
        assert_eq!(*held.index.commits.borrow(), ["projects: 1 file, log"]);
        assert!(held.followed.borrow().contains(&log_path()));
        assert_eq!(logging(&files, &held, LogEdit::TakesBack(ENTRY), None), Ok(Some(COMMITTED)));
        assert_eq!(held.index.indexed("log.md").as_deref(), Some("# L\n\n- old\n"));
        assert_eq!(files.read_text(&log_path()).as_deref(), Ok("# L\n\n- theirs\n- old\n"));
        assert_eq!(held.index.commits.borrow().last().map(String::as_str), Some("log"), "the page held it already");
    }

    #[test]
    fn an_entry_missing_from_either_side_is_never_half_taken_back() {
        let mine = format!("# L\n\n{ENTRY}\n");
        for (committed, file) in [("# L\n", mine.as_str()), (mine.as_str(), "# L\n")] {
            let (files, index) = with_a_log(committed, file);
            let held = MemoryHold::of(index);
            let refused = logging(&files, &held, LogEdit::TakesBack(ENTRY), Some("NEW")).expect_err("refused");
            assert_eq!(refused.message(), "`log.md` has no such entry now. Try again.");
            assert_eq!(files.read_text(&log_path()).as_deref(), Ok(file));
            assert_eq!(files.read_text(&path()).as_deref(), Ok("file"));
            assert!(held.index.commits.borrow().is_empty());
        }
    }

    struct LoggedMeanwhile<'a>(&'a MemoryStore);

    impl StoreWriter for LoggedMeanwhile<'_> {
        fn write(&self, path: &RelPath, bytes: &[u8]) -> Result<(), WriteError> {
            self.0.write(path, bytes)?;
            let text = self.0.read_text(path).unwrap_or_default();
            if *path == log_path() && !text.contains("theirs") {
                self.0.write(path, log::insert(Some(&text), "- 2026-12-09 — theirs").as_bytes())?;
            }
            Ok(())
        }

        fn remove(&self, path: &RelPath) -> Result<(), WriteError> {
            self.0.remove(path)
        }
    }

    #[test]
    fn a_change_refused_keeps_what_another_session_logged_meanwhile_and_nothing_of_its_own() {
        let mine = format!("# L\n\n{ENTRY}\n- old\n");
        for (logged, was, left) in [
            (LogEdit::Adds(ENTRY), "# L\n\n- old\n", "# L\n\n- 2026-12-09 — theirs\n- old\n".to_owned()),
            (LogEdit::TakesBack(ENTRY), mine.as_str(), format!("# L\n\n{ENTRY}\n- 2026-12-09 — theirs\n- old\n")),
        ] {
            let (files, index) = with_a_log(was, was);
            let held = MemoryHold::of(index.refused_by_git("no"));
            let writer = &LoggedMeanwhile(&files);
            let store = Store { files: &files, writer, generated: &[], judge: UNASKED };
            let edit = |_: Sides<&str>| -> Result<_, Refusal> {
                Ok(Sides { committed: Some("NEW".to_owned()), file: Some("NEW".to_owned()) })
            };
            let page = OnPage { path: &path(), title: TITLE };
            let refusal = commit_apart(page, Some(logged), edit, &store, &held).expect_err("refused");
            assert_eq!(files.read_text(&path()).as_deref(), Ok("file"));
            assert_eq!(files.read_text(&log_path()), Ok(left));
            assert!(!refusal.message().contains("meanwhile"), "{refusal}");
        }
    }

    struct WrittenOnceRead<'a>(&'a MemoryStore, &'a RelPath, &'a str);

    impl StoreFiles for WrittenOnceRead<'_> {
        fn read_raw(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
            self.0.read_raw(path)
        }

        fn read_raw_anew(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
            let read = self.0.read_raw(path);
            if path == self.1 {
                self.0.write(path, self.2.as_bytes()).expect("written");
            }
            read
        }
    }

    #[test]
    fn a_log_or_an_archive_written_since_a_commit_that_archives_read_it_keeps_what_was_written() {
        let archive = at("log-archive/2025.md");
        let entries: String = (0..401).map(|n| format!("- 2025-12-09 — thing {n}\n")).collect();
        let entries = format!("{ENTRY}\n{entries}");
        let logged = log::insert(Some(&entries), "- 2026-12-09 — theirs");
        for (theirs, wrote) in [(&log_path(), logged.as_str()), (&archive, "# A\n- 2025-01-01 — theirs\n")] {
            let files = files().with(log_path(), entries.as_str()).with(archive.clone(), "# A\n");
            let head = [("projects/a.md", "committed"), ("log.md", &entries), (archive.as_str(), "# A\n")];
            let held = MemoryHold::of(MemoryIndex::new(&head, files.clone()));
            let read = WrittenOnceRead(&files, theirs, wrote);
            let store = Store { files: &read, writer: &files, generated: &[], judge: UNASKED };
            let edit = |_: Sides<&str>| -> Result<_, Refusal> {
                Ok(Sides { committed: Some("NEW".to_owned()), file: Some("NEW".to_owned()) })
            };
            let page = OnPage { path: &path(), title: TITLE };
            let refusal = commit_apart(page, Some(LogEdit::Adds(ENTRY)), edit, &store, &held).expect_err("refused");
            assert_eq!(refusal.message(), format!("Another program wrote `{theirs}` just now. Try again."));
            assert!(held.index.indexed(archive.as_str()).is_some_and(|text| text.contains("thing 400")));
            for (kept, was) in [(&log_path(), entries.as_str()), (&archive, "# A\n"), (&path(), "file")] {
                let left = if kept == theirs { wrote } else { was };
                assert_eq!(files.read_text(kept).as_deref(), Ok(left), "{kept}");
            }
            assert!(held.index.commits.borrow().is_empty());
        }
    }

    struct Unwritten;

    impl StoreWriter for Unwritten {
        fn write(&self, path: &RelPath, _: &[u8]) -> Result<(), WriteError> {
            panic!("{path} is written though the gate refused the commit")
        }

        fn remove(&self, path: &RelPath) -> Result<(), WriteError> {
            panic!("{path} is removed though the gate refused the commit")
        }
    }

    #[test]
    fn a_change_the_gate_refuses_is_written_nowhere() {
        let (files, index) = with_a_log("# L\n", "# L\n");
        let held = MemoryHold::of(index.refused_by_the_gate("no"));
        let store = Store { files: &files, writer: &Unwritten, generated: &[], judge: UNASKED };
        let edit = |_: Sides<&str>| -> Result<_, Refusal> {
            Ok(Sides { committed: Some("NEW".to_owned()), file: Some("NEW".to_owned()) })
        };
        let page = OnPage { path: &path(), title: TITLE };
        commit_apart(page, Some(LogEdit::Adds(ENTRY)), edit, &store, &held).expect_err("refused");
    }

    #[test]
    fn a_store_with_no_log_gets_one_and_none_when_it_is_refused() {
        let files = files();
        let held = MemoryHold::of(index(&files));
        assert!(logging(&files, &held, LogEdit::Adds(ENTRY), Some("NEW")).is_ok());
        let made = files.read_text(&log_path()).expect("a log");
        assert!(made.ends_with(&format!("\n\n{ENTRY}\n")), "{made}");
        assert_eq!(held.index.indexed("log.md"), Some(made));
        let files = self::files();
        let held = MemoryHold::of(index(&files).refused_by_the_gate("no"));
        logging(&files, &held, LogEdit::Adds(ENTRY), Some("NEW")).expect_err("refused");
        assert_eq!(files.read_text(&log_path()), Err(ReadError::Missing));
        assert_eq!(files.read_text(&path()).as_deref(), Ok("file"));
    }

    #[test]
    fn what_stops_a_commit_leaves_the_file_as_it_was() {
        let files = files();
        let both = [Some("COMMITTED"), Some("FILE")];
        let refused = |held: MemoryHold<MemoryStore>| {
            let refusal = run(&files, &held, both).expect_err("refused");
            assert_eq!(files.read_text(&path()).as_deref(), Ok("file"), "{refusal}");
            assert!(held.followed.borrow().is_empty(), "{refusal}");
            (refusal.code(), refusal.message().to_owned())
        };
        let says = refused(MemoryHold::of(index(&files).refused_by_the_gate("parent cycle\n")));
        assert_eq!(says, (RefusalCode::GateFailed, "parent cycle\nPut that right, then try again.".to_owned()));
        for (stands, code) in [(Stands::Staged, RefusalCode::ForeignStaged), (Stands::Unknown, RefusalCode::BadValue)] {
            assert_eq!(refused(MemoryHold { stands, ..MemoryHold::of(index(&files)) }).0, code);
        }
        for (error, says) in [
            (HoldError::Taken, "index.lock"),
            (HoldError::Unfinished(Unfinished::CherryPick), "git cherry-pick --abort"),
            (HoldError::Git("no".to_owned()), "no\nPut that right"),
        ] {
            let said = refused(MemoryHold { refuses: Some(error), ..MemoryHold::of(index(&files)) }).1;
            assert!(said.contains(says), "{said}");
        }
    }

    #[test]
    fn what_another_program_writes_meanwhile_is_never_lost() {
        let refused = |writer: &dyn StoreWriter, files: &MemoryStore, at_once: bool| {
            let held = MemoryHold::of(index(files).refused_by_git("no"));
            let store = Store { files, writer, generated: &[], judge: UNASKED };
            let edit = |_: Sides<&str>| -> Result<_, Refusal> {
                if at_once {
                    files.write(&path(), b"theirs").expect("written");
                }
                Ok(Sides { committed: Some("COMMITTED".to_owned()), file: Some("FILE".to_owned()) })
            };
            let refusal =
                commit_apart(OnPage { path: &path(), title: TITLE }, None, edit, &store, &held).expect_err("refused");
            assert_eq!(files.read_text(&path()).as_deref(), Ok("theirs"), "{refusal}");
            refusal.message().to_owned()
        };
        let files = files();
        assert_eq!(refused(&files, &files, true), "Another program wrote “The mast” just now. Try again.");
        let files = self::files();
        let said = refused(&WrittenOver(&files), &files, false);
        assert!(said.ends_with("written by another program meanwhile, so it keeps the change"), "{said}");
    }

    struct Remembers<'a> {
        files: &'a MemoryStore,
        read: std::cell::RefCell<std::collections::BTreeMap<RelPath, Result<Vec<u8>, ReadError>>>,
    }

    impl StoreFiles for Remembers<'_> {
        fn read_raw(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
            self.read.borrow_mut().entry(path.clone()).or_insert_with(|| self.files.read_raw(path)).clone()
        }

        fn read_raw_anew(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
            self.read.borrow_mut().remove(path);
            self.read_raw(path)
        }
    }

    #[test]
    fn what_another_program_writes_meanwhile_is_seen_past_what_the_run_remembers() {
        for at_once in [true, false] {
            let files = files();
            let held = MemoryHold::of(index(&files).refused_by_git("no"));
            let (remembers, over) = (Remembers { files: &files, read: Default::default() }, WrittenOver(&files));
            let store = Store { files: &remembers, writer: &over, generated: &[], judge: UNASKED };
            let edit = |_: Sides<&str>| -> Result<_, Refusal> {
                if at_once {
                    files.write(&path(), b"theirs").expect("written");
                }
                Ok(Sides { committed: Some("COMMITTED".to_owned()), file: Some("FILE".to_owned()) })
            };
            let refused = commit_apart(OnPage { path: &path(), title: TITLE }, None, edit, &store, &held);
            let said = refused.expect_err("refused").message().to_owned();
            assert!(said.contains(if at_once { "just now" } else { "by another program meanwhile" }), "{said}");
            assert_eq!(files.read_text(&path()).as_deref(), Ok("theirs"), "{said}");
        }
    }

    struct Torn<'a>(&'a MemoryStore);

    impl StoreWriter for Torn<'_> {
        fn write(&self, path: &RelPath, _: &[u8]) -> Result<(), WriteError> {
            self.0.write(path, b"")?;
            Err(WriteError("no space left".to_owned()))
        }

        fn remove(&self, path: &RelPath) -> Result<(), WriteError> {
            self.0.remove(path)
        }

        fn replace(&self, _: &RelPath, _: &[u8]) -> Result<(), WriteError> {
            Err(WriteError("no space left".to_owned()))
        }
    }

    #[test]
    fn a_page_is_replaced_whole_or_not_at_all() {
        let files = files();
        let held = MemoryHold::of(index(&files));
        let store = Store { files: &files, writer: &Torn(&files), generated: &[], judge: UNASKED };
        let edit = |_: Sides<&str>| -> Result<_, Refusal> {
            Ok(Sides { committed: Some("COMMITTED".to_owned()), file: Some("FILE".to_owned()) })
        };
        let refusal =
            commit_apart(OnPage { path: &path(), title: TITLE }, None, edit, &store, &held).expect_err("refused");
        assert!(refusal.message().contains("cannot be written (no space left)\nPut that right"), "{refusal}");
        assert_eq!(files.read_text(&path()).as_deref(), Ok("file"));
    }

    const NOTE: &str = "raw/inbox/a.md";

    const MADE: &str = "projects/made.md";

    fn at(path: &str) -> RelPath {
        RelPath::new(path).expect("a path")
    }

    fn with_a_note(committed: Option<&str>) -> (MemoryStore, MemoryIndex<MemoryStore>) {
        let files = MemoryStore::new().with(at(NOTE), "note").with(log_path(), "# L\n\n- old\n");
        let head: Vec<(&str, &str)> =
            [("log.md", "# L\n\n- old\n")].into_iter().chain(committed.map(|text| (NOTE, text))).collect();
        let index = MemoryIndex::new(&head, files.clone());
        (files, index)
    }

    fn whole(
        files: &MemoryStore,
        writer: &dyn StoreWriter,
        held: &MemoryHold<MemoryStore>,
        edits: &[(&str, Whole<'_>)],
        logged: LogEdit<'_>,
    ) -> Result<Kept, Refusal> {
        let store = Store { files, writer, generated: &[], judge: UNASKED };
        let edits: Vec<(RelPath, Whole<'_>)> = edits.iter().map(|(path, whole)| (at(path), *whole)).collect();
        let edits: Vec<OnFile<'_>> =
            edits.iter().map(|(path, whole)| OnFile { path, named: "This note", whole: *whole }).collect();
        commit_whole(&edits, Some(logged), &store, held)
    }

    #[test]
    fn files_are_added_and_removed_with_an_entry_in_one_commit_and_put_back_in_one() {
        let (files, index) = with_a_note(Some("note"));
        let held = MemoryHold::of(index);
        let edits = [(MADE, Whole::Added("made")), (NOTE, Whole::SavedThenRemoved("note"))];
        assert_eq!(whole(&files, &files, &held, &edits, LogEdit::Adds(ENTRY)), Ok(COMMITTED));
        assert_eq!(held.index.indexed(NOTE), None);
        assert_eq!(held.index.indexed(MADE).as_deref(), Some("made"));
        assert_eq!(files.read_text(&at(NOTE)), Err(ReadError::Missing));
        assert_eq!(files.read_text(&at(MADE)).as_deref(), Ok("made"));
        assert_eq!(*held.index.commits.borrow(), ["projects: 1 file; raw: 1 file, log"]);
        let back = [(MADE, Whole::Removed("made")), (NOTE, Whole::Added("note"))];
        assert_eq!(whole(&files, &files, &held, &back, LogEdit::TakesBack(ENTRY)), Ok(COMMITTED));
        assert_eq!(files.read_text(&at(NOTE)).as_deref(), Ok("note"));
        assert_eq!(files.read_text(&at(MADE)), Err(ReadError::Missing));
        assert_eq!(files.read_text(&log_path()).as_deref(), Ok("# L\n\n- old\n"));
        assert_eq!(held.index.commits.borrow().len(), 2);
    }

    #[test]
    fn a_file_nobody_saved_is_committed_alone_before_it_goes_and_never_when_the_rest_is_stopped() {
        let (files, index) = with_a_note(None);
        let held = MemoryHold::of(index);
        let edits = [(NOTE, Whole::SavedThenRemoved("note"))];
        assert_eq!(whole(&files, &files, &held, &edits, LogEdit::Adds(ENTRY)), Ok(COMMITTED));
        assert_eq!(*held.index.commits.borrow(), ["raw: 1 file", "raw: 1 file, log"]);
        for stops in [LogEdit::TakesBack("- none"), LogEdit::Adds(ENTRY)] {
            let (files, index) = with_a_note(None);
            let held = MemoryHold::of(index);
            let edits: &[_] = match stops {
                LogEdit::TakesBack(_) => &edits,
                LogEdit::Adds(_) => &[edits[0], ("log-archive/none.md", Whole::Removed("none"))],
            };
            whole(&files, &files, &held, edits, stops).expect_err("refused");
            assert!(held.index.commits.borrow().is_empty());
            assert_eq!(files.read_text(&at(NOTE)).as_deref(), Ok("note"));
        }
    }

    #[test]
    fn a_file_that_is_not_as_it_was_given_is_left_whichever_side_differs() {
        for (committed, given, differs) in [
            (Some("note"), Whole::Removed("shown"), ". Try again."),
            (Some("saved"), Whole::SavedThenRemoved("note"), " in the last commit. Try again."),
            (None, Whole::Removed("note"), " in the last commit. Try again."),
            (Some("note"), Whole::Added("note"), ". Try again."),
        ] {
            let (files, index) = with_a_note(committed);
            let held = MemoryHold::of(index);
            let refused = whole(&files, &files, &held, &[(NOTE, given)], LogEdit::Adds(ENTRY)).expect_err("refused");
            assert_eq!(refused.message(), format!("`{NOTE}` is not as it was read{differs}"));
            assert_eq!(files.read_text(&at(NOTE)).as_deref(), Ok("note"));
            assert!(held.index.commits.borrow().is_empty() && held.followed.borrow().is_empty());
        }
    }

    fn together(
        files: &MemoryStore,
        held: &MemoryHold<MemoryStore>,
        to: &str,
        whole: (&str, bool),
    ) -> Result<Option<Kept>, Refusal> {
        let store = Store { files, writer: files, generated: &[], judge: UNASKED };
        let (first, second) = (path(), at(NOTE));
        let pages = [&first, &second].map(|path| OnPage { path, title: TITLE });
        let edit = |pages: &mut [Becomes<'_>]| -> Result<_, Refusal> {
            let each = |text: &str| Some(format!("{text}{to}"));
            for Becomes { was, now } in pages {
                *now = Sides { committed: each(was.committed), file: each(was.file) };
            }
            let (text, is_added) = whole;
            let file = WholeFile { path: at(MADE), named: "It".to_owned(), text: text.to_owned(), is_added };
            Ok(vec![file])
        };
        commit_together(&pages, None, edit, &store, held)
    }

    fn of_two() -> (MemoryStore, MemoryIndex<MemoryStore>) {
        let files = files().with(at(NOTE), "theirs");
        let index = MemoryIndex::new(&[("projects/a.md", "committed"), (NOTE, "note")], files.clone());
        (files, index)
    }

    #[test]
    fn several_pages_and_a_whole_file_are_changed_in_one_commit_each_side_apart() {
        let (files, index) = of_two();
        let held = MemoryHold::of(index);
        assert_eq!(together(&files, &held, "+", ("made", true)), Ok(Some(COMMITTED)));
        let read = |path: &str| files.read_text(&at(path));
        assert_eq!(held.index.indexed("projects/a.md").as_deref(), Some("committed+"));
        assert_eq!((held.index.indexed(NOTE).as_deref(), read(NOTE).as_deref()), (Some("note+"), Ok("theirs+")));
        assert_eq!((held.index.indexed(MADE).as_deref(), read(MADE).as_deref()), (Some("made"), Ok("made")));
        assert_eq!(held.index.commits.borrow().len(), 1);
        assert_eq!(together(&files, &held, "-", ("made", false)), Ok(Some(COMMITTED)));
        assert_eq!((held.index.indexed(MADE), read(MADE)), (None, Err(ReadError::Missing)));
        assert_eq!(held.index.commits.borrow().len(), 2);
    }

    #[test]
    fn a_page_named_twice_in_one_commit_is_refused() {
        let (files, index) = of_two();
        let held = MemoryHold::of(index);
        let store = Store { files: &files, writer: &files, generated: &[], judge: UNASKED };
        let (page, other) = (path(), at(NOTE));
        let twice = [&page, &other, &page].map(|path| OnPage { path, title: TITLE });
        let edit = |_: &mut [Becomes<'_>]| -> Result<_, Refusal> { panic!("nothing is edited") };
        let refused = commit_together(&twice, None, edit, &store, &held).expect_err("refused");
        assert!(refused.message().contains("projects/a.md"), "{refused}");
    }

    #[test]
    fn of_several_what_stops_one_leaves_them_all() {
        let (files, index) = of_two();
        let refused = |held: &MemoryHold<MemoryStore>, whole: (&str, bool)| {
            let refusal = together(&files, held, "+", whole).expect_err("refused");
            assert_eq!(files.read_text(&path()).as_deref(), Ok("file"), "{refusal}");
            assert_eq!(files.read_text(&at(NOTE)).as_deref(), Ok("theirs"), "{refusal}");
            assert_eq!(files.read_text(&at(MADE)), Err(ReadError::Missing), "{refusal}");
            assert!(held.index.commits.borrow().is_empty() && held.followed.borrow().is_empty(), "{refusal}");
        };
        refused(&MemoryHold::of(index), ("made", false));
        refused(&MemoryHold::of(of_two().1.refused_by_the_gate("no")), ("made", true));
        refused(&MemoryHold::of(of_two().1.refused_by_git("no")), ("made", true));
        files.write(&at(MADE), b"another").expect("written");
        let held = MemoryHold::of(of_two().1);
        together(&files, &held, "+", ("made", true)).expect_err("refused");
        assert_eq!(files.read_text(&at(MADE)).as_deref(), Ok("another"));
    }

    #[test]
    fn a_refusal_puts_the_file_back_and_takes_away_what_was_added() {
        let edits = [(MADE, Whole::Added("made")), (NOTE, Whole::SavedThenRemoved("note"))];
        let left = |files: &MemoryStore| {
            assert_eq!(files.read_text(&at(NOTE)).as_deref(), Ok("note"));
            assert_eq!(files.read_text(&at(MADE)), Err(ReadError::Missing));
            assert_eq!(files.read_text(&log_path()).as_deref(), Ok("# L\n\n- old\n"));
        };
        let (files, index) = with_a_note(Some("note"));
        let held = MemoryHold::of(index.refused_by_the_gate("no"));
        whole(&files, &files, &held, &edits, LogEdit::Adds(ENTRY)).expect_err("refused");
        left(&files);
        let (files, index) = with_a_note(Some("note"));
        let held = MemoryHold::of(index);
        whole(&files, &Torn(&files), &held, &edits, LogEdit::Adds(ENTRY)).expect_err("refused");
        left(&files);
    }
}
