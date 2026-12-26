use std::cell::RefCell;
use std::io;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use pinax_capture::log::{Message, entry};
use pinax_commits::apart::{Differs, EntryGone, Kept, LogEdit, OnPage, Sides, commit_apart, right_then_again};
use pinax_commits::commit::Store as Commits;
use pinax_commits::hooks::require;
use pinax_commits::ports::{Remote, RemoteError};
use pinax_commits::post_commit::PushOwed;
use pinax_gate::ports::StagedTree;
use pinax_git::repo::Repo;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};
use pinax_meetings::meet::title;
use pinax_pages::change::{Changed, Over, PutBack, Replaced, change as change_page, put_back};
use pinax_pages::discover;
use pinax_pages::new::Store;
use pinax_pages::page::Page;
use pinax_pages::resolve::{RefIndex, link_ref, shared_stems, store_pages};
use pinax_pages::set::{EditError, read};
use pinax_views::change::{Chosen, Meets, can_change, no_work};
use pinax_views::privacy::{CANNOT_CHANGE, Veil};
use pinax_web::change::{Outcome, Undo, Undone};
use pinax_web::screen::Screen;

use super::changed::{Own, Shown, gives};
use super::check::judged;
use super::commit::may_commit;
use super::edit::Links;
use super::hook::{sends, sends_tasks, warm};
use super::web::{read_unless_unlocking, shut_store};
use super::{Context, generated_files, unreadable};

static WRITING: Mutex<()> = Mutex::new(());

static SENDING: Mutex<()> = Mutex::new(());

pub fn no_change_half_written() -> MutexGuard<'static, ()> {
    WRITING.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) enum Halt {
    Refused(Refusal),
    Says(String),
    NotesChanged { said: String, now: String },
    Already,
    ChangedSince,
    Differs(Differs),
}

impl From<Refusal> for Halt {
    fn from(refusal: Refusal) -> Halt {
        Halt::Refused(refusal)
    }
}

impl From<EntryGone> for Halt {
    fn from(_: EntryGone) -> Halt {
        Halt::ChangedSince
    }
}

impl From<Differs> for Halt {
    fn from(differs: Differs) -> Halt {
        Halt::Differs(differs)
    }
}

struct Made {
    chosen: Chosen,
    replaced: Sides<Replaced>,
    entry: Option<String>,
}

type Edited<T> = Result<T, EditError>;

pub(super) fn refusal(error: EditError) -> Refusal {
    match error {
        EditError::Refused(refusal) => right_then_again(&refusal),
        EditError::Unreadable(at) => unreadable(&at.path, at.error),
    }
}

pub(super) struct Write<'a, 'c> {
    pub cx: &'a Context<'c>,
    pub path: &'a RelPath,
    pub title: &'a str,
    pub listed: &'a [RelPath],
}

impl Write<'_, '_> {
    fn on<T>(&self, text: &str, edit: impl FnOnce(&Store<'_>) -> Edited<T>) -> Edited<T> {
        let files = Over { files: self.cx.files, path: self.path, text };
        edit(&Store { files: &files, listed: self.listed, extra: &self.cx.extra_fields() })
    }

    pub(super) fn sides<T>(
        &self,
        texts: &Sides<&str>,
        edit: impl Fn(&Store<'_>, bool) -> Edited<T>,
    ) -> Result<Sides<T>, Refusal> {
        let file = self.on(texts.file, |store| edit(store, false)).map_err(refusal)?;
        let committed =
            self.on(texts.committed, |store| edit(store, true)).map_err(|error| of_what_is_saved(&refusal(error)))?;
        Ok(Sides { committed, file })
    }

    pub(super) fn write(
        &self,
        logged: Option<LogEdit<'_>>,
        edit: impl FnOnce(Sides<&str>) -> Result<Sides<Option<String>>, Halt>,
        gives: impl FnOnce(Own<'_>),
    ) -> Result<Option<String>, Halt> {
        let cx = self.cx;
        let page = OnPage { path: self.path, title: self.title };
        written(cx, |store| {
            let mut texts = (String::new(), String::new());
            let edit = |sides: Sides<&str>| {
                let was = sides.file.to_owned();
                let made = edit(sides)?;
                texts = (was.clone(), made.file.clone().unwrap_or(was));
                Ok(made)
            };
            let kept = commit_apart(page, logged, edit, store, cx.git).map_err(|halt| match halt {
                Halt::Refused(refusal) if refusal.code() == RefusalCode::NotFound => gone(self.path),
                halt => halt,
            });
            let kept = kept?.ok_or(Halt::Already)?;
            gives(Own { path: self.path, was: &texts.0, now: &texts.1, entry: logged });
            Ok(kept)
        })
    }
}

pub(super) fn of_what_is_saved(why: &Refusal) -> Refusal {
    Refusal::new(why.code(), format!("Of this page as it was last saved: {}", why.message()))
}

pub(super) fn written(
    cx: &Context<'_>,
    write: impl FnOnce(&Commits<'_>) -> Result<Kept, Halt>,
) -> Result<Option<String>, Halt> {
    let _whole = no_change_half_written();
    may_commit(cx).map_err(|refusal| right_then_again(&refusal))?;
    let generated = generated_files(cx);
    let judge = |tree: &dyn StagedTree| judged(tree, cx);
    let store = Commits { files: cx.files, writer: cx.writer, generated: &generated, judge: &judge };
    match write(&store)? {
        Kept::InTheFile => Ok(None),
        Kept::Committed { past_the_index, push: owed } => {
            push(owed, cx);
            Ok(past_the_index)
        }
    }
}

pub(super) fn send_tasks(cx: &Context<'_>) {
    let Some(git) = cx.tasks.repo() else { return };
    let (look, hook_push) = (require(cx.git), cx.hook_push.map(str::to_owned));
    std::thread::spawn(move || {
        let _in_its_turn = SENDING.lock().unwrap_or_else(PoisonError::into_inner);
        sends_tasks(
            &BesideTheChanges { git, whole: RefCell::default() },
            look,
            hook_push.as_deref(),
            &mut io::stderr(),
        );
    });
}

fn push(owed: PushOwed, cx: &Context<'_>) {
    warm(cx);
    if !owed.is_due(cx.hook_push, cx.git) {
        return;
    }
    let (git, hook_push) = (cx.git.beside(), cx.hook_push.map(str::to_owned));
    std::thread::spawn(move || {
        let _in_its_turn = SENDING.lock().unwrap_or_else(PoisonError::into_inner);
        sends(&BesideTheChanges { git, whole: RefCell::default() }, hook_push.as_deref(), &mut io::stderr());
    });
}

struct BesideTheChanges {
    git: Repo,
    whole: RefCell<Option<MutexGuard<'static, ()>>>,
}

impl Remote for BesideTheChanges {
    fn has_origin(&self) -> bool {
        self.git.has_origin()
    }

    fn branch(&self) -> Option<String> {
        self.git.branch()
    }

    fn push(&self, branch: &str) -> Result<(), RemoteError> {
        self.git.push(branch)
    }

    fn is_clean(&self) -> bool {
        self.whole.borrow_mut().get_or_insert_with(no_change_half_written);
        self.git.is_clean()
    }

    fn rebase(&self, branch: &str) -> Result<(), RemoteError> {
        self.git.rebase(branch)
    }

    fn conflicted(&self) -> Vec<String> {
        self.git.conflicted()
    }

    fn abort(&self) {
        self.git.abort();
    }

    fn fetch(&self, branch: &str, limit: Duration) {
        self.git.fetch(branch, limit);
    }

    fn counts(&self, branch: &str) -> Option<(u64, u64)> {
        self.git.counts(branch)
    }

    fn unsent(&self, branch: &str) -> u64 {
        self.git.unsent(branch)
    }

    fn fetched(&self) -> Option<i64> {
        self.git.fetched()
    }
}

pub(super) fn and_what_is_left(said: String, left: Option<String>) -> String {
    match left {
        Some(left) => format!("{said}. {left}"),
        None => said,
    }
}

fn gone(path: &RelPath) -> Halt {
    Halt::Refused(Refusal::new(RefusalCode::NotFound, no_work(path.as_str())))
}

pub(super) fn undone_or_not(undone: Result<String, Halt>) -> Undone {
    match undone {
        Ok(said) => Undone::Made(said),
        Err(Halt::Refused(refusal)) => Undone::Refused(refusal),
        Err(Halt::Says(said) | Halt::NotesChanged { said, .. }) => Undone::Stopped(said),
        Err(Halt::ChangedSince | Halt::Differs(_) | Halt::Already) => {
            Undone::ChangedSince("What this would put back was changed since, so nothing is undone.".to_owned())
        }
    }
}

fn page_of(path: &RelPath, files: &dyn StoreFiles) -> Result<Page, Halt> {
    read(files, path).map_err(|error| match error {
        EditError::Unreadable(at) if at.error == ReadError::Missing => gone(path),
        error => Halt::Refused(refusal(error)),
    })
}

pub fn change<'c>(
    cx: &'c Context<'_>,
    eyes: &'c Shown,
    veil: Option<&Veil<'_>>,
    named: &str,
    chosen: Chosen,
) -> Outcome<'c> {
    let shut = |shut: Screen| Outcome::Stopped(shut.in_a_line());
    let no_work = || Outcome::Gone(no_work(named));
    read_unless_unlocking(cx, shut, |now| {
        if let Some(screen) = shut_store(now) {
            return shut(screen);
        }
        let listed = now.universe.files();
        let is_there = |path: &RelPath| path.as_str() == named && veil.is_none_or(|veil| veil.shows(path));
        let Some(path) = discover::pages(&listed).into_iter().find(is_there) else {
            return no_work();
        };
        let pages = store_pages(&listed, now.files);
        let Some((_, page)) = pages.iter().find(|(at, _)| *at == path) else {
            return match page_of(&path, now.files) {
                Err(Halt::Refused(refusal)) if refusal.code() != RefusalCode::NotFound => Outcome::Refused(refusal),
                _ => no_work(),
            };
        };
        if !can_change(page, &RefIndex::of(&pages)) || !chosen.is_of(page) {
            return no_work();
        }
        if chosen.changes_the_step() && veil.is_some_and(|veil| !veil.keeps_the_step(&path)) {
            return Outcome::Stopped(CANNOT_CHANGE.to_owned());
        }
        match changed(now, eyes, &path, &listed, page, chosen) {
            Ok((said, made)) => {
                Outcome::Made { said, path: Some(named.to_owned()), undo: Some(undo(cx, eyes, path, made)) }
            }
            Err(Halt::Already) => Outcome::Already,
            Err(Halt::Says(said) | Halt::NotesChanged { said, .. }) => Outcome::Stopped(said),
            Err(Halt::Refused(refusal)) => Outcome::Refused(refusal),
            Err(Halt::ChangedSince | Halt::Differs(_)) => no_work(),
        }
    })
}

fn changed(
    cx: &Context<'_>,
    eyes: &Shown,
    path: &RelPath,
    listed: &[RelPath],
    page: &Page,
    chosen: Chosen,
) -> Result<(String, Made), Halt> {
    let today = cx.clock.today();
    let meets = |page: &Page| match chosen.meets(title(path, page), page, today) {
        Meets::Free => Ok(()),
        Meets::Already => Err(Halt::Already),
        Meets::Another(said) => Err(Halt::Says(said)),
    };
    meets(page)?;
    let write = Write { cx, path, title: title(path, page), listed };
    let logged = chosen.logged(link_ref(path.as_str(), &shared_stems(listed)));
    let entry = logged.map(|says| Message::new(&says).map(|says| entry(today, &says))).transpose()?;
    let mut replaced = Sides { committed: Replaced::default(), file: Replaced::default() };
    let edit = |texts: Sides<&str>| {
        meets(&page_of(path, &Over { files: cx.files, path, text: texts.file })?)?;
        let made = write.sides(&texts, |store, _| change_page(&chosen.change(), path, store, &Links(listed), today))?;
        let apart = |made: Option<Changed>| made.map(|made| (Some(made.text), made.replaced)).unwrap_or_default();
        let ((committed, of_the_commit), (file, of_the_file)) = (apart(made.committed), apart(made.file));
        replaced = Sides { committed: of_the_commit, file: of_the_file };
        Ok(Sides { committed, file })
    };
    let kept = write.write(entry.as_deref().map(LogEdit::Adds), edit, |own| gives(cx, eyes, &own))?;
    Ok((and_what_is_left(chosen.made(title(path, page), today), kept), Made { chosen, replaced, entry }))
}

fn undo<'c>(cx: &'c Context<'_>, eyes: &'c Shown, path: RelPath, made: Made) -> Undo<'c> {
    Box::new(move || {
        let shut = |shut: Screen| Undone::Stopped(shut.in_a_line());
        read_unless_unlocking(cx, shut, |now| {
            if let Some(screen) = shut_store(now) {
                return shut(screen);
            }
            undone_or_not(undone(now, eyes, &path, &made))
        })
    })
}

fn undone(cx: &Context<'_>, eyes: &Shown, path: &RelPath, made: &Made) -> Result<String, Halt> {
    let Made { chosen, replaced, entry } = made;
    let listed = cx.universe.files();
    let pages = store_pages(&listed, cx.files);
    let page = page_of(path, cx.files)?;
    if !can_change(&page, &RefIndex::of(&pages)) {
        return Err(gone(path));
    }
    let write = Write { cx, path, title: title(path, &page), listed: &listed };
    let mut said = String::new();
    let edit = |texts: Sides<&str>| {
        let back = write.sides(&texts, |store, is_committed| {
            let replaced = if is_committed { &replaced.committed } else { &replaced.file };
            if replaced.is_nothing() { Ok(None) } else { put_back(replaced, path, store).map(Some) }
        })?;
        let text = |back: Option<PutBack>| match back {
            None => Ok(None),
            Some(PutBack::Text(text)) => Ok(Some(text)),
            Some(PutBack::ChangedSince) => Err(Halt::ChangedSince),
        };
        let sides = Sides { committed: text(back.committed)?, file: text(back.file)? };
        let text = sides.file.as_deref().unwrap_or(texts.file);
        let page = page_of(path, &Over { files: cx.files, path, text })?;
        said = chosen.undone(title(path, &page), &page, cx.clock.today());
        Ok(sides)
    };
    let kept = write.write(entry.as_deref().map(LogEdit::TakesBack), edit, |own| gives(cx, eyes, &own))?;
    Ok(and_what_is_left(said, kept))
}
