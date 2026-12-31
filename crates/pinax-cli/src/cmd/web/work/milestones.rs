use pinax_commits::apart::Sides;
use pinax_kernel::relpath::RelPath;
use pinax_links::blanking::texts;
use pinax_meetings::meet::title;
use pinax_pages::change::PutBack;
use pinax_pages::frontmatter::parse;
use pinax_pages::milestone_edits::{
    Astray, LineChange, LineChanged, LineReplaced, Standing, Tick, add_line, change_line, code_of_a_new, milestones,
    put_line_back, stands,
};
use pinax_pages::milestones::{Milestone, Shown as OfAPage};
use pinax_pages::page::Page;
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_views::change::milestone::{MilestoneChosen, can_change_milestones};
use pinax_views::privacy::Veil;
use pinax_web::shared::saving::{Outcome, Undo};

use super::super::shared::eyes::{Shown, gives};
use super::super::shared::writing::{Halt, Write, and_what_is_left, gone};
use super::{page_of, undoing, with_the_page};
use crate::cmd::Context;

type Replaced = Sides<LineReplaced>;

pub fn change<'c>(
    cx: &'c Context<'_>,
    eyes: &'c Shown,
    veil: Option<&Veil<'_>>,
    named: &str,
    chosen: &MilestoneChosen,
) -> Outcome<'c> {
    with_the_page(cx, veil, named, can_change_milestones, |now, path, listed, page| {
        let (said, replaced) = changed(now, eyes, path, listed, page, chosen)?;
        let (path, chosen) = (path.clone(), chosen.clone());
        let undo: Undo<'c> = undoing(cx, move |now| undone(now, eyes, &path, &chosen, &replaced));
        Ok((said, undo))
    })
}

fn held(text: &str) -> Vec<Milestone> {
    parse(text).map(|page| milestones(&page, &texts(text))).unwrap_or_default()
}

fn changed(
    cx: &Context<'_>,
    eyes: &Shown,
    path: &RelPath,
    listed: &[RelPath],
    page: &Page,
    chosen: &MilestoneChosen,
) -> Result<(String, Replaced), Halt> {
    let today = cx.clock.today();
    let write = Write { cx, path, title: title(path, page), listed };
    let mut replaced = None;
    let edit = |sides: Sides<&str>| {
        let held = Sides { committed: held(sides.committed), file: held(sides.file) };
        let line = |of: &OfAPage, to: LineChange| {
            let Standing { in_the_file, in_the_commit, code } =
                stands(of, &held.file, &held.committed).map_err(|astray| match astray {
                    Astray::ChangedSince => Halt::Says(chosen.changed_since()),
                    Astray::NotCommitted => Halt::Says(chosen.not_committed(path.as_str())),
                })?;
            if chosen.is_so_already() {
                return Err(Halt::Already);
            }
            let made = write.sides(&sides, |store, is_committed| {
                let nth = if is_committed { in_the_commit } else { in_the_file };
                change_line((nth, &code), to, path, store, &texts, today)
            })?;
            Ok(made)
        };
        let Sides { committed, file } = match chosen {
            MilestoneChosen::Reached(of) => line(of, LineChange::Ticked(Tick::Reached))?,
            MilestoneChosen::Reopened(of) => line(of, LineChange::Ticked(Tick::Reopened))?,
            MilestoneChosen::Dated(of, to) => line(of, LineChange::Dated(*to))?,
            MilestoneChosen::Added { on, text } => {
                let code = code_of_a_new(*on, text, &held.file, &held.committed);
                write.sides(&sides, |store, _| add_line((*on, text, &code), path, store, &texts, today))?
            }
        };
        let apart = |LineChanged { text, replaced }| (Some(text), replaced);
        let ((committed, of_the_commit), (file, of_the_file)) = (apart(committed), apart(file));
        replaced = Some(Sides { committed: of_the_commit, file: of_the_file });
        Ok(Sides { committed, file })
    };
    let kept = write.write(None, edit, |own| gives(cx, eyes, &own))?;
    let replaced = replaced.ok_or(Halt::ChangedSince)?;
    Ok((and_what_is_left(chosen.made(today), kept), replaced))
}

fn undone(
    cx: &Context<'_>,
    eyes: &Shown,
    path: &RelPath,
    chosen: &MilestoneChosen,
    replaced: &Replaced,
) -> Result<String, Halt> {
    let listed = cx.universe.files();
    let pages = store_pages(&listed, cx.files);
    let page = page_of(path, cx.files)?;
    if !can_change_milestones(&page, &RefIndex::of(&pages)) {
        return Err(gone(path));
    }
    let write = Write { cx, path, title: title(path, &page), listed: &listed };
    let edit = |sides: Sides<&str>| {
        let back = write.sides(&sides, |store, is_committed| {
            let replaced = if is_committed { &replaced.committed } else { &replaced.file };
            put_line_back(replaced, path, store, &texts)
        })?;
        let text = |back: PutBack| match back {
            PutBack::Text(text) => Ok(Some(text)),
            PutBack::ChangedSince => Err(Halt::ChangedSince),
        };
        Ok(Sides { committed: text(back.committed)?, file: text(back.file)? })
    };
    let kept = write.write(None, edit, |own| gives(cx, eyes, &own))?;
    Ok(and_what_is_left(chosen.undone(cx.clock.today()), kept))
}
