use pinax_commits::apart::{Becomes, OnPage, Sides, WholeFile, commit_together};
use pinax_kernel::date::Date;
use pinax_kernel::refusal::Refusal;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::ReadError;
use pinax_meetings::meet::change::{Edit, NotMade};
use pinax_meetings::meet::closing::{Next, NextPage};
use pinax_meetings::meet::{World, title};
use pinax_meetings::state::{Meeting, Node, SeriesState};
use pinax_pages::change::{Change, Changed, PutBack, Replaced, change as change_page, put_back};
use pinax_pages::frontmatter::parse;
use pinax_pages::resolve::RefIndex;
use pinax_views::inbox::is_linked_to;
use pinax_views::page::{MEETING_CLOSED, not_the_next};
use pinax_web::meetings::NotesAsked;

use super::{Asking, Done, WasNow, What, not_taken, not_taken_as_saved, of_the_notes, stand_as_opened};
use crate::cmd::Context;
use crate::cmd::edit::Links;
use crate::cmd::perf::config;
use crate::cmd::web::shared::eyes::{Own, Shown, gives, gives_a_page, takes_a_page_back};
use crate::cmd::web::shared::is_linked;
use crate::cmd::web::shared::writing::{Halt, Write, written};

const THE_NEXT_PAGE: &str = "The next meeting's page";

const FINISH: Change = Change::Finish { with_its_step: false };

struct Named {
    path: RelPath,
    title: String,
}

enum NextMade {
    New { page: Named, text: String },
    There { carried: Edit, sides: Sides<Option<WasNow>> },
}

struct Finished {
    noted: String,
    done: String,
    replaced: Replaced,
}

pub struct Closed {
    pages: Vec<Named>,
    finished: Sides<Finished>,
    next: Option<NextMade>,
}

impl Named {
    fn of(path: &RelPath, title: &str) -> Named {
        Named { path: path.clone(), title: title.to_owned() }
    }
}

fn on(pages: &[Named]) -> Vec<OnPage<'_>> {
    pages.iter().map(|page| OnPage { path: &page.path, title: &page.title }).collect()
}

fn whole(page: &Named, text: &str, is_added: bool) -> WholeFile {
    WholeFile { path: page.path.clone(), named: THE_NEXT_PAGE.to_owned(), text: text.to_owned(), is_added }
}

fn on_both(edit: &Edit, texts: &Sides<&str>) -> Result<Sides<Option<String>>, Halt> {
    let made = |text: &str, not_taken: fn(Refusal) -> Halt| {
        edit.on(text).map_err(|why| match why {
            NotMade::Refused(refusal) => not_taken(refusal),
            NotMade::NoSuchTopic => Halt::ChangedSince,
        })
    };
    Ok(Sides { file: made(texts.file, not_taken)?, committed: made(texts.committed, not_taken_as_saved)? })
}

#[derive(Default)]
struct Told(Vec<(String, String)>);

impl Told {
    fn holds(&mut self, pages: &[Becomes<'_>]) {
        let file = |Becomes { was, now }: &Becomes<'_>| {
            let was = was.file.to_owned();
            (was.clone(), now.file.clone().unwrap_or(was))
        };
        self.0 = pages.iter().map(file).collect();
    }

    fn gives(&self, cx: &Context<'_>, eyes: &Shown, pages: &[Named]) {
        for (Named { path, .. }, (was, now)) in pages.iter().zip(&self.0) {
            gives(cx, eyes, &Own { path, was, now, entry: None });
        }
    }
}

impl Asking<'_> {
    fn next_page(&self, closed: &RelPath, text: &str, series: &RelPath, on: Date) -> Result<Option<NextPage>, Halt> {
        let as_closed = |(path, page): &Node| {
            let page = parse(text).filter(|_| path == closed).unwrap_or_else(|| page.clone());
            (path.clone(), page)
        };
        let pages: Vec<Node> = self.pages.iter().map(as_closed).collect();
        let (config, index) = (config(self.cx), RefIndex::of(&pages));
        let (tasks, today) = (&self.cx.task_read(), self.cx.clock.today());
        let world = World { pages: &pages, index: &index, files: self.cx.files, config: &config, tasks, today };
        let series = pages.iter().find(|(path, _)| path == series).ok_or(Halt::ChangedSince)?;
        world.next_page(series, on).map_err(not_taken)
    }

    fn held(
        &self,
        page: &Named,
        texts: &Sides<&str>,
        notes: &NotesAsked,
        edit: Option<&Edit>,
    ) -> Result<Sides<Finished>, Halt> {
        stand_as_opened(texts.file, notes)?;
        let noted = edit.map(|edit| on_both(edit, texts)).transpose()?;
        let noted = noted.unwrap_or(Sides { committed: None, file: None });
        let noted = Sides {
            committed: noted.committed.as_deref().unwrap_or(texts.committed),
            file: noted.file.as_deref().unwrap_or(texts.file),
        };
        let today = self.cx.clock.today();
        let write = Write { cx: self.cx, path: &page.path, title: &page.title, listed: self.listed };
        let done =
            write.sides(&noted, |store, _| change_page(&FINISH, &page.path, store, &Links(self.listed), today))?;
        let finished = |done: Option<Changed>, noted: &str| {
            let unchanged = || Changed { text: noted.to_owned(), replaced: Replaced::default() };
            let Changed { text: done, replaced } = done.unwrap_or_else(unchanged);
            Finished { noted: noted.to_owned(), done, replaced }
        };
        Ok(Sides { committed: finished(done.committed, noted.committed), file: finished(done.file, noted.file) })
    }

    pub(super) fn closes(
        &self,
        meeting: &Meeting<'_>,
        series: &Node,
        notes: &NotesAsked,
        next: Option<Date>,
    ) -> Result<Done, Halt> {
        let (cx, eyes, today) = (self.cx, self.eyes, self.cx.clock.today());
        let state = SeriesState::of(series, self.pages, self.index);
        if let Some(why) = Next::after(meeting, &state, today).is_not(next, &state, today) {
            return Err(Halt::Says(not_the_next(why, today)));
        }
        let of_the_notes = of_the_notes(notes)?;
        let there = state.meetings.iter().find(|other| Some(other.date) == next);
        let pages: Vec<Named> =
            [meeting].into_iter().chain(there).map(|held| Named::of(held.path, title(held.path, held.page))).collect();
        let mut made = None;
        let mut told = Told::default();
        let edit = |both: &mut [Becomes<'_>]| {
            let finished = self.held(&pages[0], &both[0].was, notes, of_the_notes.as_ref())?;
            let text = finished.file.done.as_str();
            let next = next.map(|next| self.next_page(meeting.path, text, &series.0, next)).transpose()?.flatten();
            both[0].now = Sides { committed: Some(finished.committed.done.clone()), file: Some(text.to_owned()) };
            let mut files = Vec::new();
            let next = match next {
                None => None,
                Some(NextPage::New(path, text)) => {
                    let page = parse(&text).map(|page| Named::of(&path, title(&path, &page)));
                    let page = page.unwrap_or_else(|| Named::of(&path, path.as_str()));
                    files.push(whole(&page, &text, true));
                    Some(NextMade::New { page, text })
                }
                Some(NextPage::There(carried)) => {
                    let Becomes { was, now } = &mut both[1];
                    *now = on_both(&carried, was)?;
                    let from = |was: &str, now: &Option<String>| Some((Some(was.to_owned()), now.clone()?));
                    let sides =
                        Sides { committed: from(was.committed, &now.committed), file: from(was.file, &now.file) };
                    Some(NextMade::There { carried, sides })
                }
            };
            told.holds(both);
            made = Some((finished, next));
            Ok(files)
        };
        let left =
            written(cx, |store| commit_together::<Halt>(&on(&pages), None, edit, store, cx.git)?.ok_or(Halt::Already))?;
        let (finished, next) = made.ok_or(Halt::Already)?;
        told.gives(cx, eyes, &pages);
        if let Some(NextMade::New { page, text }) = &next {
            gives_a_page(cx, eyes, &page.path, text, None);
        }
        let made = What::Closed(Box::new(Closed { pages, finished, next }));
        Ok(Done { said: MEETING_CLOSED.to_owned(), left, made })
    }
}

impl Closed {
    pub(super) fn path(&self) -> &RelPath {
        &self.pages[0].path
    }

    fn reopened(&self, cx: &Context<'_>, texts: &Sides<&str>) -> Result<Sides<Option<String>>, Halt> {
        let Named { path, title } = &self.pages[0];
        let listed = cx.universe.files();
        let back = Write { cx, path, title, listed: &listed }.sides(texts, |store, is_committed| {
            let (Finished { noted, done, replaced }, text) = match is_committed {
                true => (&self.finished.committed, texts.committed),
                false => (&self.finished.file, texts.file),
            };
            if replaced.is_nothing() {
                return Ok(None);
            }
            if text == done {
                Ok(Some(PutBack::Text(noted.clone())))
            } else {
                put_back(replaced, path, store).map(Some)
            }
        })?;
        let text = |back: Option<PutBack>| match back {
            None => Ok(None),
            Some(PutBack::Text(text)) => Ok(Some(text)),
            Some(PutBack::ChangedSince) => Err(Halt::ChangedSince),
        };
        Ok(Sides { committed: text(back.committed)?, file: text(back.file)? })
    }

    pub(super) fn opened_again(&self, cx: &Context<'_>, eyes: &Shown) -> Result<Option<String>, Halt> {
        let mut told = Told::default();
        let edit = |both: &mut [Becomes<'_>]| {
            both[0].now = self.reopened(cx, &both[0].was)?;
            let mut files = Vec::new();
            match &self.next {
                None => {}
                Some(NextMade::New { page, text }) => files.push(whole(page, text, false)),
                Some(NextMade::There { carried, sides }) => {
                    let back = |side: &Option<WasNow>, text: &str| match side {
                        Some((was, now)) => carried.back(was.as_deref(), now, text).map(Some).ok_or(Halt::ChangedSince),
                        None => Ok(None),
                    };
                    let Becomes { was, now } = &mut both[1];
                    *now =
                        Sides { committed: back(&sides.committed, was.committed)?, file: back(&sides.file, was.file)? };
                }
            }
            told.holds(both);
            Ok(files)
        };
        let is_gone = |page: &Named| cx.files.read_text(&page.path) == Err(ReadError::Missing);
        if self.pages.iter().skip(1).any(is_gone) {
            return Err(Halt::ChangedSince);
        }
        let left = written(cx, |store| {
            if let Some(NextMade::New { page, text }) = &self.next
                && cx.files.read_text(&page.path).as_ref() == Ok(text)
                && is_linked(cx, &page.path, None)
            {
                return Err(Halt::Says(is_linked_to(&page.title)));
            }
            commit_together::<Halt>(&on(&self.pages), None, edit, store, cx.git)?.ok_or(Halt::Already)
        })?;
        told.gives(cx, eyes, &self.pages);
        if let Some(NextMade::New { page, .. }) = &self.next {
            takes_a_page_back(cx, eyes, &page.path, None);
        }
        Ok(left)
    }
}
