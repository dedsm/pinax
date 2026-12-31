use std::cell::RefCell;
use std::io;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use pinax_commits::apart::{Differs, EntryGone, Kept, LogEdit, OnPage, Sides, commit_apart, right_then_again};
use pinax_commits::commit::Store as Commits;
use pinax_commits::hooks::require;
use pinax_commits::ports::{Remote, RemoteError};
use pinax_commits::post_commit::{PushOwed, is_due};
use pinax_gate::ports::StagedTree;
use pinax_git::repo::Repo;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_pages::change::Over;
use pinax_pages::new::Store;
use pinax_pages::set::EditError;
use pinax_views::change::no_work;
use pinax_web::shared::closed::Shut;
use pinax_web::shared::saving::Undone;

use super::eyes::Own;
use super::{read_unless_unlocking, shut_store};
use crate::cmd::check::judged;
use crate::cmd::commit::may_commit;
use crate::cmd::hook::{sends_looked_at, warm};
use crate::cmd::{Context, generated_files, unreadable};

static WRITING: Mutex<()> = Mutex::new(());

static SENDING: Mutex<()> = Mutex::new(());

pub fn no_change_half_written() -> MutexGuard<'static, ()> {
    WRITING.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn in_the_order_of_the_pushes() -> MutexGuard<'static, ()> {
    SENDING.lock().unwrap_or_else(PoisonError::into_inner)
}

pub enum Halt {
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

type Edited<T> = Result<T, EditError>;

pub fn refusal(error: EditError) -> Refusal {
    match error {
        EditError::Refused(refusal) => right_then_again(&refusal),
        EditError::Unreadable(at) => unreadable(&at.path, at.error),
    }
}

pub struct Write<'a, 'c> {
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

    pub fn sides<T>(
        &self,
        texts: &Sides<&str>,
        edit: impl Fn(&Store<'_>, bool) -> Edited<T>,
    ) -> Result<Sides<T>, Refusal> {
        let file = self.on(texts.file, |store| edit(store, false)).map_err(refusal)?;
        let committed =
            self.on(texts.committed, |store| edit(store, true)).map_err(|error| of_what_is_saved(&refusal(error)))?;
        Ok(Sides { committed, file })
    }

    pub fn write(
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

pub fn of_what_is_saved(why: &Refusal) -> Refusal {
    Refusal::new(why.code(), format!("Of this page as it was last saved: {}", why.message()))
}

pub fn written(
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
            warm(cx);
            push(owed, Ok(()), cx);
            Ok(past_the_index)
        }
    }
}

pub fn sends_when_looked_at(owed: PushOwed, cx: &Context<'_>) {
    push(owed, require(cx.git), cx);
}

fn push(owed: PushOwed, look: Result<(), Refusal>, cx: &Context<'_>) {
    if owed.is_due(cx.hook_push, cx.git) {
        sends_beside(look, cx);
    }
}

pub fn sends_a_sync(cx: &Context<'_>) {
    if is_due(cx.hook_push, cx.git) {
        sends_beside(Ok(()), cx);
    }
}

fn sends_beside(look: Result<(), Refusal>, cx: &Context<'_>) {
    let (git, hook_push) = (cx.git.beside(), cx.hook_push.map(str::to_owned));
    std::thread::spawn(move || {
        let _in_its_turn = in_the_order_of_the_pushes();
        let beside = BesideTheChanges { git, whole: RefCell::default() };
        sends_looked_at(&beside, look, hook_push.as_deref(), &mut io::stderr());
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

    fn fetched(&self) -> Option<i64> {
        self.git.fetched()
    }
}

pub fn asked<T>(cx: &Context<'_>, stopped: impl Fn(String) -> T, ask: impl FnOnce(&Context<'_>) -> T) -> T {
    let shut = |shut: Shut| stopped(shut.in_a_line());
    read_unless_unlocking(cx, shut, |now| match shut_store(now) {
        Some(screen) => shut(screen),
        None => {
            let _whole = no_change_half_written();
            ask(now)
        }
    })
}

pub fn and_what_is_left(said: String, left: Option<String>) -> String {
    match left {
        Some(left) => format!("{}. {left}", said.strip_suffix('.').unwrap_or(&said)),
        None => said,
    }
}

pub fn gone(path: &RelPath) -> Halt {
    Halt::Refused(Refusal::new(RefusalCode::NotFound, no_work(path.as_str())))
}

pub fn undone_or_not(undone: Result<String, Halt>) -> Undone {
    match undone {
        Ok(said) => Undone::Made(said),
        Err(Halt::Refused(refusal)) => Undone::Refused(refusal),
        Err(Halt::Says(said) | Halt::NotesChanged { said, .. }) => Undone::Stopped(said),
        Err(Halt::ChangedSince | Halt::Differs(_) | Halt::Already) => {
            Undone::ChangedSince("What this would put back was changed since, so nothing is undone.".to_owned())
        }
    }
}
