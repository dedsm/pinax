use std::ffi::OsStr;
use std::sync::{Mutex, MutexGuard, PoisonError};

use pinax_commits::apart::{Kept, OnPage, Sides, commit_apart, right_then_again};
use pinax_commits::commit::Store as Commits;
use pinax_commits::post_commit::PushOwed;
use pinax_exec::run::Command;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};
use pinax_meetings::meet::title;
use pinax_pages::change::{Changed, PutBack, Replaced, change as change_page, put_back};
use pinax_pages::discover;
use pinax_pages::new::Store;
use pinax_pages::page::Page;
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_pages::set::{EditError, read};
use pinax_views::change::{Chosen, Meets, can_change, no_work};
use pinax_web::change::{Outcome, Undo, Undone};
use pinax_web::screen::Screen;

use super::commit::may_commit;
use super::edit::Links;
use super::web::{read_unless_unlocking, shut_store};
use super::{Context, encrypted, generated_files, unreadable};

static WRITING: Mutex<()> = Mutex::new(());

pub fn no_change_half_written() -> MutexGuard<'static, ()> {
    WRITING.lock().unwrap_or_else(PoisonError::into_inner)
}

enum Halt {
    Refused(Refusal),
    Says(String),
    Already,
    ChangedSince,
}

impl From<Refusal> for Halt {
    fn from(refusal: Refusal) -> Halt {
        Halt::Refused(refusal)
    }
}

struct Over<'a> {
    files: &'a dyn StoreFiles,
    path: &'a RelPath,
    text: &'a str,
}

impl StoreFiles for Over<'_> {
    fn read_raw(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
        if path == self.path { Ok(self.text.as_bytes().to_vec()) } else { self.files.read_raw(path) }
    }
}

type Edited<T> = Result<T, EditError>;

fn refusal(error: EditError) -> Refusal {
    match error {
        EditError::Refused(refusal) => right_then_again(&refusal),
        EditError::Unreadable(at) => unreadable(&at.path, at.error),
    }
}

struct Write<'a, 'c> {
    cx: &'a Context<'c>,
    path: &'a RelPath,
    title: &'a str,
    listed: &'a [RelPath],
}

impl Write<'_, '_> {
    fn on<T>(&self, text: &str, edit: impl FnOnce(&Store<'_>) -> Edited<T>) -> Edited<T> {
        let files = Over { files: self.cx.files, path: self.path, text };
        edit(&Store { files: &files, listed: self.listed, extra: &self.cx.extra_fields() })
    }

    fn sides<T>(&self, texts: &Sides<&str>, edit: impl Fn(&Store<'_>, bool) -> Edited<T>) -> Result<Sides<T>, Refusal> {
        let file = self.on(texts.file, |store| edit(store, false)).map_err(refusal)?;
        let committed = self.on(texts.committed, |store| edit(store, true)).map_err(|error| {
            let why = refusal(error);
            Refusal::new(why.code(), format!("Of this page as it was last saved: {}", why.message()))
        })?;
        Ok(Sides { committed, file })
    }

    fn write(
        &self,
        edit: impl FnOnce(Sides<&str>) -> Result<Sides<Option<String>>, Halt>,
    ) -> Result<Option<String>, Halt> {
        let cx = self.cx;
        let _whole = no_change_half_written();
        may_commit(cx).map_err(|refusal| right_then_again(&refusal))?;
        let generated = generated_files(cx);
        let encrypted = encrypted(&cx.crypt_state());
        let store =
            Commits { index: cx.git, files: cx.files, writer: cx.writer, generated: &generated, encrypted: &encrypted };
        let page = OnPage { path: self.path, title: self.title };
        let kept = commit_apart(page, edit, &store, cx.git).map_err(|halt| match halt {
            Halt::Refused(refusal) if refusal.code() == RefusalCode::NotFound => gone(self.path),
            halt => halt,
        });
        match kept?.ok_or(Halt::Already)? {
            Kept::InTheFile => Ok(None),
            Kept::Committed { past_the_index, push: owed } => {
                push(owed, cx);
                Ok(past_the_index)
            }
        }
    }
}

fn push(owed: PushOwed, cx: &Context<'_>) {
    if !owed.is_due(cx.autopush, cx.hook_push, cx.git) {
        return;
    }
    if let Ok(exe) = cx.exe {
        let store = [OsStr::new("--store"), cx.store.as_os_str()];
        let _ = Command::new(exe).args(store).args(["hook", "post-commit"]).detach();
    }
}

fn and_what_is_left(said: String, left: Option<String>) -> String {
    match left {
        Some(left) => format!("{said}. {left}"),
        None => said,
    }
}

fn gone(path: &RelPath) -> Halt {
    Halt::Refused(Refusal::new(RefusalCode::NotFound, no_work(path.as_str())))
}

fn page_of(path: &RelPath, files: &dyn StoreFiles) -> Result<Page, Halt> {
    read(files, path).map_err(|error| match error {
        EditError::Unreadable(at) if at.error == ReadError::Missing => gone(path),
        error => Halt::Refused(refusal(error)),
    })
}

pub fn change<'c>(cx: &'c Context<'_>, named: &str, chosen: Chosen) -> Option<Outcome<'c>> {
    let shut = |shut: Screen| Some(Outcome::Stopped(shut.in_a_line()));
    read_unless_unlocking(cx, shut, |now| {
        if let Some(screen) = shut_store(now) {
            return shut(screen);
        }
        let listed = now.universe.files();
        let path = discover::pages(&listed).into_iter().find(|path| path.as_str() == named)?;
        let pages = store_pages(&listed, now.files);
        let Some((_, page)) = pages.iter().find(|(at, _)| *at == path) else {
            return match page_of(&path, now.files) {
                Err(Halt::Refused(refusal)) if refusal.code() != RefusalCode::NotFound => {
                    Some(Outcome::Stopped(refusal.message().to_owned()))
                }
                _ => None,
            };
        };
        if !can_change(page, &RefIndex::of(&pages)) || !chosen.is_of(page) {
            return None;
        }
        Some(match changed(now, &path, &listed, page, chosen) {
            Ok((said, sides)) => Outcome::Made { said, undo: undo(cx, path, chosen, sides) },
            Err(Halt::Already) => Outcome::Already,
            Err(Halt::Says(said)) => Outcome::Stopped(said),
            Err(Halt::Refused(refusal)) => Outcome::Stopped(refusal.message().to_owned()),
            Err(Halt::ChangedSince) => return None,
        })
    })
}

fn changed(
    cx: &Context<'_>,
    path: &RelPath,
    listed: &[RelPath],
    page: &Page,
    chosen: Chosen,
) -> Result<(String, Sides<Vec<Replaced>>), Halt> {
    let today = cx.clock.today();
    let meets = |page: &Page| match chosen.meets(title(path, page), page, today) {
        Meets::Free => Ok(()),
        Meets::Already => Err(Halt::Already),
        Meets::Another(said) => Err(Halt::Says(said)),
    };
    meets(page)?;
    let write = Write { cx, path, title: title(path, page), listed };
    let mut replaced = Sides { committed: Vec::new(), file: Vec::new() };
    let kept = write.write(|texts| {
        meets(&page_of(path, &Over { files: cx.files, path, text: texts.file })?)?;
        let made = write.sides(&texts, |store, _| change_page(chosen.change(), path, store, &Links(listed), today))?;
        let apart = |made: Option<Changed>| made.map(|made| (Some(made.text), made.replaced)).unwrap_or_default();
        let ((committed, of_the_commit), (file, of_the_file)) = (apart(made.committed), apart(made.file));
        replaced = Sides { committed: of_the_commit, file: of_the_file };
        Ok(Sides { committed, file })
    })?;
    Ok((and_what_is_left(chosen.made(title(path, page), today), kept), replaced))
}

fn undo<'c>(cx: &'c Context<'_>, path: RelPath, chosen: Chosen, replaced: Sides<Vec<Replaced>>) -> Undo<'c> {
    Box::new(move || {
        let shut = |shut: Screen| Undone::Stopped(shut.in_a_line());
        read_unless_unlocking(cx, shut, |now| {
            if let Some(screen) = shut_store(now) {
                return shut(screen);
            }
            match undone(now, &path, chosen, &replaced) {
                Ok(said) => Undone::Made(said),
                Err(Halt::Refused(refusal)) => Undone::Stopped(refusal.message().to_owned()),
                Err(Halt::Says(said)) => Undone::Stopped(said),
                Err(Halt::ChangedSince | Halt::Already) => {
                    Undone::ChangedSince("What this would put back was changed since, so nothing is undone.".to_owned())
                }
            }
        })
    })
}

fn undone(cx: &Context<'_>, path: &RelPath, chosen: Chosen, replaced: &Sides<Vec<Replaced>>) -> Result<String, Halt> {
    let listed = cx.universe.files();
    let pages = store_pages(&listed, cx.files);
    let page = page_of(path, cx.files)?;
    if !can_change(&page, &RefIndex::of(&pages)) {
        return Err(gone(path));
    }
    let write = Write { cx, path, title: title(path, &page), listed: &listed };
    let mut said = String::new();
    let kept = write.write(|texts| {
        let back = write.sides(&texts, |store, is_committed| {
            let replaced = if is_committed { &replaced.committed } else { &replaced.file };
            if replaced.is_empty() { Ok(None) } else { put_back(replaced, path, store).map(Some) }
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
    })?;
    Ok(and_what_is_left(said, kept))
}
