use pinax_capture::log;
use pinax_kernel::message;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, log_path};

use crate::commit::Store;
use crate::ports::{HeldIndex, HoldError, HoldIndex, IndexError, Recorded, Stands, Unfinished};
use crate::post_commit::{PUSH_LATER, PushOwed};
use crate::writeset::{CheckedBlob, checked_blob, generated_files, git_refusal, place};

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
pub enum Differs {
    InTheFile(RelPath),
    InTheCommit(RelPath),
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

fn not_held(error: HoldError) -> Refusal {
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

struct Written<'a> {
    path: RelPath,
    named: String,
    was: Option<String>,
    now: Option<String>,
    logged: Option<LogEdit<'a>>,
}

impl Written<'_> {
    fn without_the_change(&self, now: Option<&[u8]>) -> Option<String> {
        let now = std::str::from_utf8(now?).ok()?;
        self.logged?.undone().on(Some(now)).ok()
    }

    fn is_as_read(&self, store: &Store<'_>) -> bool {
        match (&self.was, store.files.read_text(&self.path)) {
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
}

impl Written<'_> {
    fn leaves_no_part(&self, store: &Store<'_>) {
        let (None, Some(now)) = (&self.was, &self.now) else { return };
        if store.files.read_raw(&self.path).is_ok_and(|part| now.as_bytes().starts_with(&part)) {
            let _ = store.writer.remove(&self.path);
        }
    }
}

struct Before<'a> {
    store: &'a Store<'a>,
    files: Vec<(RelPath, Option<Vec<u8>>)>,
    wrote: &'a [Written<'a>],
}

impl Before<'_> {
    fn of<'a>(
        paths: impl IntoIterator<Item = RelPath>,
        wrote: &'a [Written<'a>],
        store: &'a Store<'a>,
    ) -> Result<Before<'a>, Refusal> {
        let read = |path: RelPath| match store.files.read_raw(&path) {
            Ok(bytes) => Ok((path, Some(bytes))),
            Err(ReadError::Missing) => Ok((path, None)),
            Err(error) => Err(Refusal::new(RefusalCode::BadValue, format!("{path}: cannot be read ({error})"))),
        };
        Ok(Before { store, wrote, files: paths.into_iter().map(read).collect::<Result<_, _>>()? })
    }

    fn comes_back(&self, refusal: Refusal) -> Refusal {
        let mut stay = Vec::new();
        for (path, was) in &self.files {
            let now = self.store.files.read_raw(path).ok();
            if now == *was {
                continue;
            }
            let is_theirs =
                |wrote: &&Written| wrote.path == *path && now.as_deref() != wrote.now.as_deref().map(str::as_bytes);
            if let Some(wrote) = self.wrote.iter().find(is_theirs) {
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
        if stay.is_empty() {
            return refusal;
        }
        Refusal::new(refusal.code(), format!("{}\n{}", refusal.message(), stay.join("\n")))
    }

    fn index_put_right(&self, change: &Change<'_>) -> String {
        let is_changed = |(path, was): &&(RelPath, Option<Vec<u8>>)| {
            change.committed().any(|own| own == path) || self.store.files.read_raw(path).ok() != *was
        };
        let changed: Vec<&str> = self.files.iter().filter(is_changed).map(|(path, _)| path.as_str()).collect();
        format!("run `git reset -q -- {}`", changed.join(" "))
    }
}

fn refused_by_the_gate(recorded: &Recorded) -> Refusal {
    let stdout = String::from_utf8_lossy(&recorded.stdout);
    let said = [recorded.stderr.trim(), stdout.trim()].into_iter().find(|said| !said.is_empty());
    right_then_again(&Refusal::new(RefusalCode::GateFailed, said.unwrap_or("The commit failed.")))
}

#[derive(Default)]
struct Change<'a> {
    blobs: Vec<CheckedBlob>,
    gone: Vec<RelPath>,
    files: Vec<Written<'a>>,
}

impl<'a> Change<'a> {
    fn committed(&self) -> impl Iterator<Item = &RelPath> {
        self.blobs.iter().map(|blob| &blob.path).chain(&self.gone)
    }

    fn paths(&self, store: &Store<'_>) -> Vec<RelPath> {
        let written = self.files.iter().map(|file| &file.path);
        let mut paths: Vec<RelPath> = self.committed().chain(written).cloned().collect();
        paths.extend(generated_files(store.generated));
        paths.sort();
        paths.dedup();
        paths
    }

    fn logs(
        &mut self,
        logged: LogEdit<'a>,
        store: &Store<'_>,
        held: &dyn HeldIndex,
    ) -> Result<Result<(), EntryGone>, Refusal> {
        let (log, commit) = (&log_path(), held.of_the_commit());
        log_is_free(log, held)?;
        let was = match store.files.read_text(log) {
            Ok(text) => Some(text),
            Err(ReadError::Missing) => None,
            Err(error) => return Err(unread(log, error)),
        };
        let committed = logged.on(commit.staged_text(log).map_err(git_refusal)?.as_deref());
        let (Ok(committed), Ok(now)) = (committed, logged.on(was.as_deref())) else { return Ok(Err(EntryGone)) };
        self.blobs.push(checked_blob(log, &committed, (store.encrypted)(log), commit)?);
        let (path, named, now) = (log.clone(), format!("`{log}`"), Some(now));
        self.files.push(Written { path, named, was, now, logged: Some(logged) });
        Ok(Ok(()))
    }

    fn is_as_read(&self, store: &Store<'_>) -> Result<(), Refusal> {
        let theirs = self.files.iter().find(|file| !file.is_as_read(store));
        theirs.map_or(Ok(()), |theirs| {
            let why = format!("Another program wrote {} just now. Try again.", theirs.named);
            Err(Refusal::new(RefusalCode::BadValue, why))
        })
    }

    fn is_committed(&self, held: &dyn HeldIndex) -> Result<bool, IndexError> {
        match (self.blobs.first(), self.gone.first()) {
            (Some(blob), _) => held.is_committed(&blob.path, Some(&blob.id)),
            (None, Some(path)) => held.is_committed(path, None),
            (None, None) => Ok(false),
        }
    }

    fn placed(&self, held: &dyn HeldIndex) -> Result<Recorded, Refusal> {
        let commit = held.of_the_commit();
        self.blobs.iter().try_for_each(|blob| place(blob, commit))?;
        self.gone.iter().try_for_each(|path| commit.remove(path)).map_err(git_refusal)?;
        let log = log_path();
        let is_logged = self.committed().any(|path| *path == log);
        let pages = self.committed().filter(|path| **path != log).map(RelPath::as_str);
        let message = message::generated(pages, is_logged).unwrap_or_default();
        held.commit(&message, PUSH_LATER).map_err(git_refusal)
    }

    fn carried_out(&self, store: &Store<'_>, held: &dyn HeldIndex) -> Result<String, Refusal> {
        let before = Before::of(self.paths(store), &self.files, store)?;
        self.is_as_read(store)?;
        for file in &self.files {
            file.write(store).map_err(|refusal| before.comes_back(refusal))?;
        }
        if self.committed().next().is_none() {
            return Ok(String::new());
        }
        let refusal = match self.placed(held) {
            Ok(recorded) if recorded.ok => return Ok(before.index_put_right(self)),
            Ok(recorded) => refused_by_the_gate(&recorded),
            Err(refusal) => refusal,
        };
        match self.is_committed(held) {
            Ok(true) => Ok(before.index_put_right(self)),
            Ok(false) => Err(before.comes_back(refusal)),
            Err(why) => {
                let unsure = format!(
                    "Git does not say whether it saved the change ({why}), so the page keeps it: {}, then see `git \
                     status`.",
                    before.index_put_right(self)
                );
                Err(Refusal::new(refusal.code(), format!("{}\n{unsure}", refusal.message())))
            }
        }
    }
}

fn unread(path: &RelPath, error: ReadError) -> Refusal {
    let code = if error == ReadError::Missing { RefusalCode::NotFound } else { RefusalCode::BadValue };
    right_then_again(&Refusal::new(code, format!("{path}: cannot be read ({error})")))
}

fn followed(held: Box<dyn HeldIndex + '_>, paths: &[RelPath], put_right: &str) -> Kept {
    let past_the_index =
        held.follow(paths).err().map(|why| format!("Git's index does not hold it yet ({why}): {put_right}."));
    Kept::Committed { past_the_index, push: PushOwed(()) }
}

// D-055
pub fn commit_apart<E: From<Refusal> + From<EntryGone>>(
    page: OnPage<'_>,
    logged: Option<LogEdit<'_>>,
    edit: impl FnOnce(Sides<&str>) -> Result<Sides<Option<String>>, E>,
    store: &Store<'_>,
    index: &dyn HoldIndex,
) -> Result<Option<Kept>, E> {
    let held = index.hold().map_err(not_held)?;
    let path = page.path;
    let file = store.files.read_text(path).map_err(|error| unread(path, error))?;
    is_whole(page, held.as_ref())?;
    if logged.is_some() {
        log_is_free(&log_path(), held.as_ref())?;
    }
    let commit = held.of_the_commit();
    let committed = commit
        .staged_text(path)
        .map_err(git_refusal)?
        .ok_or_else(|| Refusal::new(RefusalCode::BadValue, format!("{path}: git holds no text of it")))?;
    let now = edit(Sides { committed: &committed, file: &file })?;
    let mut change = Change::default();
    if let Some(text) = now.committed.as_ref().filter(|text| **text != committed) {
        change.blobs.push(checked_blob(path, text, (store.encrypted)(path), commit)?);
    }
    if let Some(now) = now.file.filter(|text| *text != file) {
        let named = format!("“{}”", page.title);
        change.files.push(Written { path: path.clone(), named, was: Some(file), now: Some(now), logged: None });
    }
    if let Some(logged) = logged {
        change.logs(logged, store, held.as_ref())??;
    }
    let put_right = change.carried_out(store, held.as_ref())?;
    Ok(match (change.blobs.is_empty(), change.files.is_empty()) {
        (true, true) => None,
        (true, false) => Some(Kept::InTheFile),
        (false, _) => Some(followed(held, &change.paths(store), &put_right)),
    })
}

fn saved_first(blob: CheckedBlob, store: &Store<'_>, held: &dyn HeldIndex) -> Result<(), Refusal> {
    let saves = Change { blobs: vec![blob], ..Change::default() };
    let before = Before::of(generated_files(store.generated), &[], store)?;
    let refusal = match saves.placed(held) {
        Ok(recorded) if recorded.ok => return Ok(()),
        Ok(recorded) => refused_by_the_gate(&recorded),
        Err(refusal) => refusal,
    };
    if saves.is_committed(held) == Ok(true) { Ok(()) } else { Err(before.comes_back(refusal)) }
}

// D-063
pub fn commit_whole<E: From<Refusal> + From<EntryGone> + From<Differs>>(
    files: &[OnFile<'_>],
    logged: Option<LogEdit<'_>>,
    store: &Store<'_>,
    index: &dyn HoldIndex,
) -> Result<Kept, E> {
    let held = index.hold().map_err(not_held)?;
    let commit = held.of_the_commit();
    let mut change = Change::default();
    let mut unsaved = Vec::new();
    for OnFile { path, named, whole } in files {
        let stands = held.stands(path).map_err(git_refusal)?;
        if stands == Stands::Staged {
            return Err(is_staged(named, "it").into());
        }
        let file = match store.files.read_text(path) {
            Ok(text) => Some(text),
            Err(ReadError::Missing) => None,
            Err(error) => return Err(unread(path, error).into()),
        };
        let blob = |text: &str| checked_blob(path, text, (store.encrypted)(path), commit);
        let (was, now) = match whole {
            Whole::Added(text) => (None, Some((*text).to_owned())),
            Whole::Removed(text) | Whole::SavedThenRemoved(text) => (Some((*text).to_owned()), None),
        };
        if file != was {
            return Err(Differs::InTheFile((*path).clone()).into());
        }
        match (whole, stands) {
            (Whole::Added(text), Stands::Unknown) => change.blobs.push(blob(text)?),
            (Whole::SavedThenRemoved(text), Stands::Unknown) => unsaved.push(blob(text)?),
            (Whole::Removed(text) | Whole::SavedThenRemoved(text), Stands::Committed)
                if commit.staged_text(path).map_err(git_refusal)?.as_deref() == Some(*text) => {}
            _ => return Err(Differs::InTheCommit((*path).clone()).into()),
        }
        if now.is_none() {
            change.gone.push((*path).clone());
        }
        change.files.push(Written { path: (*path).clone(), named: (*named).to_owned(), was, now, logged: None });
    }
    if let Some(logged) = logged {
        change.logs(logged, store, held.as_ref())??;
    }
    change.files.sort_by_key(|file| file.now.is_none());
    change.is_as_read(store)?;
    let is_first_saved = !unsaved.is_empty();
    unsaved.into_iter().try_for_each(|blob| saved_first(blob, store, held.as_ref()))?;
    let paths = change.paths(store);
    match change.carried_out(store, held.as_ref()) {
        Ok(put_right) => Ok(followed(held, &paths, &put_right)),
        Err(refusal) => {
            if is_first_saved {
                let _ = held.follow(&paths);
            }
            Err(refusal.into())
        }
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::{MemoryStore, StoreFiles, StoreWriter, WriteError};

    use super::*;
    use crate::ports::{MemoryHold, MemoryIndex};

    const COMMITTED: Kept = Kept::Committed { past_the_index: None, push: PushOwed(()) };

    const TITLE: &str = "The mast";

    impl From<EntryGone> for Refusal {
        fn from(_: EntryGone) -> Refusal {
            Refusal::new(RefusalCode::BadValue, "gone")
        }
    }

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
        let store = Store { index: &held.index, files, writer: files, generated: &[], encrypted: &|_| true };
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
        let store = Store { index: &held.index, files, writer: files, generated: &[], encrypted: &|_| true };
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
            assert_eq!(refused.message(), "gone");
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
            let held = MemoryHold::of(index.refused_by_the_gate("no"));
            let writer = &LoggedMeanwhile(&files);
            let store = Store { index: &held.index, files: &files, writer, generated: &[], encrypted: &|_| true };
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
        assert_eq!(refused(MemoryHold::of(index(&files).with_plain_filter())).0, RefusalCode::PlaintextStaged);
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
            let held = MemoryHold::of(index(files).refused_by_the_gate("no"));
            let store = Store { index: &held.index, files, writer, generated: &[], encrypted: &|_| true };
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
        let store =
            Store { index: &held.index, files: &files, writer: &Torn(&files), generated: &[], encrypted: &|_| true };
        let edit = |_: Sides<&str>| -> Result<_, Refusal> {
            Ok(Sides { committed: Some("COMMITTED".to_owned()), file: Some("FILE".to_owned()) })
        };
        let refusal =
            commit_apart(OnPage { path: &path(), title: TITLE }, None, edit, &store, &held).expect_err("refused");
        assert!(refusal.message().contains("cannot be written (no space left)\nPut that right"), "{refusal}");
        assert_eq!(files.read_text(&path()).as_deref(), Ok("file"));
    }

    #[test]
    fn what_git_did_before_it_died_says_what_becomes_of_the_change() {
        let both = [Some("COMMITTED"), Some("FILE")];
        let dying = |files: &MemoryStore, dies| MemoryHold {
            dies: Some(dies),
            ..MemoryHold::of(index(files).refused_by_the_gate("killed"))
        };
        let files = files();
        let made = dying(&files, Ok(true));
        assert_eq!(run(&files, &made, both), Ok(Some(COMMITTED)));
        assert_eq!(files.read_text(&path()).as_deref(), Ok("FILE"));
        assert!(made.followed.borrow().contains(&path()));
        let files = self::files();
        let unsure = dying(&files, Err(IndexError::Git("no HEAD".to_owned())));
        let refusal = run(&files, &unsure, both).expect_err("refused");
        assert!(
            refusal.message().contains("(no HEAD), so the page keeps it: run `git reset -q -- projects/a.md`"),
            "{refusal}"
        );
        assert_eq!(files.read_text(&path()).as_deref(), Ok("FILE"), "what may be saved is not taken back");
    }

    const NOTE: &str = "raw/inbox/a.md";

    const MADE: &str = "projects/made.md";

    impl From<Differs> for Refusal {
        fn from(differs: Differs) -> Refusal {
            Refusal::new(RefusalCode::BadValue, format!("{differs:?}"))
        }
    }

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
        let store = Store { index: &held.index, files, writer, generated: &[], encrypted: &|_| true };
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
            (Some("note"), Whole::Removed("shown"), "InTheFile"),
            (Some("saved"), Whole::SavedThenRemoved("note"), "InTheCommit"),
            (None, Whole::Removed("note"), "InTheCommit"),
            (Some("note"), Whole::Added("note"), "InTheFile"),
        ] {
            let (files, index) = with_a_note(committed);
            let held = MemoryHold::of(index);
            let refused = whole(&files, &files, &held, &[(NOTE, given)], LogEdit::Adds(ENTRY)).expect_err("refused");
            assert!(refused.message().starts_with(differs), "{refused}");
            assert_eq!(files.read_text(&at(NOTE)).as_deref(), Ok("note"));
            assert!(held.index.commits.borrow().is_empty() && held.followed.borrow().is_empty());
        }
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
