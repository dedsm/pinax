mod milestones;

use pinax_capture::log::{Message, entry};
use pinax_commits::apart::{LogEdit, Sides};
use pinax_kernel::refusal::RefusalCode;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};
use pinax_meetings::meet::title;
use pinax_pages::change::{Changed, Over, PutBack, Replaced, change as change_page, put_back};
use pinax_pages::discover;
use pinax_pages::page::Page;
use pinax_pages::resolve::{RefIndex, link_ref, shared_stems, store_pages};
use pinax_pages::set::{EditError, read};
use pinax_views::change::{Chosen, Meets, can_change, no_work};
use pinax_views::privacy::{CANNOT_CHANGE, Veil};
use pinax_web::shared::closed::Shut;
use pinax_web::shared::saving::{Outcome, Undo, Undone};
use pinax_web::work::Asks;

use super::shared::eyes::{Shown, gives};
use super::shared::writing::{Halt, Write, and_what_is_left, gone, refusal, undone_or_not};
use super::shared::{Served, read_unless_unlocking, shut_store};
use crate::cmd::Context;
use crate::cmd::edit::Links;

struct Made {
    chosen: Chosen,
    replaced: Sides<Replaced>,
    entry: Option<String>,
}

fn page_of(path: &RelPath, files: &dyn StoreFiles) -> Result<Page, Halt> {
    read(files, path).map_err(|error| match error {
        EditError::Unreadable(at) if at.error == ReadError::Missing => gone(path),
        error => Halt::Refused(refusal(error)),
    })
}

pub fn asks(served: Served<'_>) -> Asks<'_> {
    let Served { cx, eyes, .. } = served;
    Asks {
        change: Box::new(move |sight, path, chosen| served.behind(sight, |veil| change(cx, eyes, veil, path, &chosen))),
        milestone: Box::new(move |sight, path, chosen| {
            served.behind(sight, |veil| milestones::change(cx, eyes, veil, path, chosen))
        }),
    }
}

fn with_the_page<'c>(
    cx: &'c Context<'_>,
    veil: Option<&Veil<'_>>,
    named: &str,
    can_change: impl FnOnce(&Page, &RefIndex<'_>) -> bool,
    make: impl FnOnce(&Context<'_>, &RelPath, &[RelPath], &Page) -> Result<(String, Undo<'c>), Halt>,
) -> Outcome<'c> {
    let shut = |shut: Shut| Outcome::Stopped(shut.in_a_line());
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
        if !can_change(page, &RefIndex::of(&pages)) {
            return no_work();
        }
        match make(now, &path, &listed, page) {
            Ok((said, undo)) => Outcome::Made { said, path: Some(named.to_owned()), undo: Some(undo) },
            Err(Halt::Already) => Outcome::Already,
            Err(Halt::Says(said) | Halt::NotesChanged { said, .. }) => Outcome::Stopped(said),
            Err(Halt::Refused(refusal)) => Outcome::Refused(refusal),
            Err(Halt::ChangedSince | Halt::Differs(_)) => no_work(),
        }
    })
}

fn undoing<'c>(cx: &'c Context<'_>, undone: impl Fn(&Context<'_>) -> Result<String, Halt> + 'c) -> Undo<'c> {
    Box::new(move || {
        let shut = |shut: Shut| Undone::Stopped(shut.in_a_line());
        read_unless_unlocking(cx, shut, |now| match shut_store(now) {
            Some(screen) => shut(screen),
            None => undone_or_not(undone(now)),
        })
    })
}

fn change<'c>(
    cx: &'c Context<'_>,
    eyes: &'c Shown,
    veil: Option<&Veil<'_>>,
    named: &str,
    chosen: &Chosen,
) -> Outcome<'c> {
    let is_of = |page: &Page, index: &RefIndex<'_>| can_change(page, index) && chosen.is_of(page);
    with_the_page(cx, veil, named, is_of, |now, path, listed, page| {
        if chosen.changes_the_step() && veil.is_some_and(|veil| !veil.keeps_the_step(path)) {
            return Err(Halt::Says(CANNOT_CHANGE.to_owned()));
        }
        let (said, made) = changed(now, eyes, path, listed, page, chosen.clone())?;
        let path = path.clone();
        let undo: Undo<'c> = undoing(cx, move |now| undone(now, eyes, &path, &made));
        Ok((said, undo))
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
