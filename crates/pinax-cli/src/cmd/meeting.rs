use pinax_commits::apart::{Differs, OnFile, Sides, Whole, commit_whole, right_then_again};
use pinax_commits::seen::Given;
use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_meetings::evidence::is_review_or_evidence;
use pinax_meetings::meet::change::{Edit, NotMade};
use pinax_meetings::meet::{Meet, World, plan, title};
use pinax_meetings::state::{Meeting, Node, SeriesState, is_series, meeting_of};
use pinax_pages::frontmatter::parse;
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_promises::task::TaskRead;
use pinax_views::inbox::{in_the_way, is_linked_to};
use pinax_views::page::{
    DECISION_ADDED, UNDONE, no_meeting, no_topic, takes_a_tick, takes_a_topic, ticked, topic_added, unsaved_topic,
};
use pinax_web::change::{OfAMeeting, Outcome, Undo, Undone};
use pinax_web::screen::Screen;

use super::Context;
use super::change::{Halt, Write, and_what_is_left, of_what_is_saved, undone_or_not, written};
use super::changed::{Shown, gives, gives_a_page, takes_a_page_back};
use super::inbox::is_linked;
use super::perf::config;
use super::web::{read_unless_unlocking, shut_store};

const THIS_PAGE: &str = "The meeting's page";

type WasNow = (Option<String>, String);

struct Made {
    path: RelPath,
    title: String,
    edit: Edit,
    sides: Sides<Option<WasNow>>,
    given: Option<Given>,
    is_new: bool,
}

impl Made {
    fn text(&self) -> &str {
        self.sides.file.as_ref().map_or("", |(_, now)| now)
    }

    fn page<'m>(&'m self, whole: impl FnOnce(&'m str) -> Whole<'m>) -> OnFile<'m> {
        OnFile { path: &self.path, named: THIS_PAGE, whole: whole(self.text()) }
    }
}

struct Done {
    said: String,
    left: Option<String>,
    made: Made,
}

pub fn meeting<'c>(cx: &'c Context<'_>, eyes: &'c Shown, named: &str, asked: &OfAMeeting) -> Outcome<'c> {
    let shut = |shut: Screen| Outcome::Stopped(shut.in_a_line());
    let gone = || Outcome::Gone(no_meeting(named));
    read_unless_unlocking(cx, shut, |now| {
        if let Some(screen) = shut_store(now) {
            return shut(screen);
        }
        let listed = now.universe.files();
        let pages = store_pages(&listed, now.files);
        let index = RefIndex::of(&pages);
        let node = pages.iter().find(|(path, page)| path.as_str() == named && !is_review_or_evidence(page));
        let Some(node) = node else { return gone() };
        let asking = Asking { cx: now, eyes, listed: &listed, pages: &pages, index: &index };
        let made = match (meeting_of(node, &index), asked) {
            (Some((meeting, series)), _) if asking.is_taken(&meeting, series, asked) => {
                asking.changes(node, series, asked)
            }
            (None, OfAMeeting::Topic { topic, on }) if is_series(&node.1) => {
                let state = SeriesState::of(node, &pages, &index);
                if state.next_without_a_page(now.clock.today()) != Some(*on) {
                    return gone();
                }
                asking.makes_its_page(node, topic, *on)
            }
            _ => return gone(),
        };
        match made {
            Ok(Done { said, left, made }) => Outcome::Made {
                said: and_what_is_left(said, left),
                path: Some(made.path.to_string()),
                undo: Some(undo(cx, eyes, made)),
            },
            Err(Halt::Already) => Outcome::Already,
            Err(Halt::Says(said)) => Outcome::Stopped(said),
            Err(Halt::Refused(refusal)) if refusal.code() == RefusalCode::NotFound => gone(),
            Err(Halt::Refused(refusal)) => Outcome::Stopped(refusal.message().to_owned()),
            Err(Halt::Differs(Differs::InTheFile(path) | Differs::InTheCommit(path))) => {
                Outcome::Stopped(in_the_way(path.as_str()))
            }
            Err(Halt::ChangedSince) => gone(),
        }
    })
}

struct Asking<'a> {
    cx: &'a Context<'a>,
    eyes: &'a Shown,
    listed: &'a [RelPath],
    pages: &'a [Node],
    index: &'a RefIndex<'a>,
}

fn sentence(refusal: &Refusal) -> String {
    format!("{}.", refusal.message().trim_end_matches('.'))
}

fn not_taken(refusal: Refusal) -> Halt {
    Halt::Says(sentence(&refusal))
}

fn not_taken_as_saved(refusal: Refusal) -> Halt {
    let why = Refusal::new(refusal.code(), sentence(&refusal));
    Halt::Refused(right_then_again(&of_what_is_saved(&why)))
}

fn both(text: String) -> Sides<Option<WasNow>> {
    Sides { committed: Some((None, text.clone())), file: Some((None, text)) }
}

impl Asking<'_> {
    fn is_taken(&self, meeting: &Meeting<'_>, (_, series): &Node, asked: &OfAMeeting) -> bool {
        match asked {
            OfAMeeting::Topic { on, .. } => takes_a_topic(meeting, series) && meeting.date == *on,
            OfAMeeting::Tick { .. } => takes_a_tick(meeting, self.cx.clock.today()),
            OfAMeeting::Decision { .. } => true,
        }
    }

    fn planned(&self, series: &Node, topic: &str, on: Date, tasks: &TaskRead) -> Result<Meet, Halt> {
        let (config, today) = (config(self.cx), self.cx.clock.today());
        let world = World { pages: self.pages, index: self.index, files: self.cx.files, config: &config, tasks, today };
        plan(&world, series, Some(&on.to_string()), Some(topic)).map_err(not_taken)
    }

    fn edit(&self, series: &Node, asked: &OfAMeeting) -> Result<Edit, Halt> {
        Ok(match asked {
            OfAMeeting::Topic { topic, on } => {
                self.planned(series, topic, *on, &TaskRead::Skipped)?;
                Edit::topic(topic, *on, self.cx.clock.today()).map_err(not_taken)?
            }
            OfAMeeting::Tick { topic, to } => Edit::Tick { topic: topic.clone(), to: *to },
            OfAMeeting::Decision { what, why } => Edit::decision(what, why).map_err(not_taken)?,
        })
    }

    fn changes(&self, (path, page): &Node, series: &Node, asked: &OfAMeeting) -> Result<Done, Halt> {
        let (cx, eyes, title) = (self.cx, self.eyes, title(path, page));
        let edit = self.edit(series, asked)?;
        let topic = match asked {
            OfAMeeting::Topic { topic, .. } | OfAMeeting::Tick { topic, .. } => topic.as_str(),
            OfAMeeting::Decision { .. } => "",
        };
        let write = Write { cx, path, title, listed: self.listed };
        let mut sides = Sides { committed: None, file: None };
        let mut given = None;
        let change = |texts: Sides<&str>| {
            let file = edit.on(texts.file).map_err(|why| match why {
                NotMade::Refused(refusal) => not_taken(refusal),
                NotMade::NoSuchTopic => Halt::Says(no_topic(topic)),
            })?;
            let file = file.ok_or(Halt::Already)?;
            let committed = edit.on(texts.committed).map_err(|why| match why {
                NotMade::Refused(refusal) => not_taken_as_saved(refusal),
                NotMade::NoSuchTopic => Halt::Says(unsaved_topic(topic, path.as_str())),
            })?;
            let from = |was: &str, now: &String| (Some(was.to_owned()), now.clone());
            sides = Sides {
                committed: committed.as_ref().map(|now| from(texts.committed, now)),
                file: Some(from(texts.file, &file)),
            };
            Ok(Sides { committed, file: Some(file) })
        };
        let left = write.write(None, change, |own| {
            given = gives(cx, eyes, &own, None, &|seen| edit.on(seen).ok().flatten());
        })?;
        let said = match asked {
            OfAMeeting::Topic { on, .. } => topic_added(*on, cx.clock.today()),
            OfAMeeting::Tick { topic, to } => ticked(topic, *to),
            OfAMeeting::Decision { .. } => DECISION_ADDED.to_owned(),
        };
        let made = Made { path: path.clone(), title: title.to_owned(), edit, sides, given, is_new: false };
        Ok(Done { said, left, made })
    }

    fn makes_its_page(&self, series: &Node, topic: &str, on: Date) -> Result<Done, Halt> {
        let (cx, eyes, today) = (self.cx, self.eyes, self.cx.clock.today());
        let (path, text) = self.planned(series, topic, on, &cx.task_read())?.write.ok_or(Halt::Already)?;
        let edit = Edit::topic(topic, on, today).map_err(not_taken)?;
        let title = parse(&text).map(|page| title(&path, &page).to_owned()).unwrap_or_default();
        let made = Made { path, title, edit, sides: both(text), given: None, is_new: true };
        let left = written(cx, |store| {
            let kept = commit_whole::<Halt>(&[made.page(Whole::Added)], None, store, cx.git)?;
            gives_a_page(cx, eyes, &made.path, made.text(), None);
            Ok(kept)
        })?;
        Ok(Done { said: topic_added(on, today), left, made })
    }
}

fn undo<'c>(cx: &'c Context<'_>, eyes: &'c Shown, made: Made) -> Undo<'c> {
    Box::new(move || {
        let shut = |shut: Screen| Undone::Stopped(shut.in_a_line());
        read_unless_unlocking(cx, shut, |now| {
            if let Some(screen) = shut_store(now) {
                return shut(screen);
            }
            let left = match taken_away(now, eyes, &made) {
                Err(Halt::Differs(_)) => taken_out(now, eyes, &made),
                left => left,
            };
            undone_or_not(left.map(|left| and_what_is_left(UNDONE.to_owned(), left)).map_err(|halt| match halt {
                Halt::Refused(refusal) if refusal.code() == RefusalCode::NotFound => {
                    Halt::Says(no_meeting(made.path.as_str()))
                }
                halt => halt,
            }))
        })
    })
}

fn taken_away(cx: &Context<'_>, eyes: &Shown, made: &Made) -> Result<Option<String>, Halt> {
    let is_as_made = || cx.files.read_text(&made.path).as_deref() == Ok(made.text());
    if !made.is_new || !is_as_made() {
        return Err(Halt::Differs(Differs::InTheFile(made.path.clone())));
    }
    written(cx, |store| {
        if is_as_made() && is_linked(cx, &made.path, None) {
            return Err(Halt::Says(is_linked_to(&made.title)));
        }
        let kept = commit_whole::<Halt>(&[made.page(Whole::Removed)], None, store, cx.git)?;
        takes_a_page_back(cx, eyes, &made.path, None);
        Ok(kept)
    })
}

fn taken_out(cx: &Context<'_>, eyes: &Shown, made: &Made) -> Result<Option<String>, Halt> {
    let listed = cx.universe.files();
    let write = Write { cx, path: &made.path, title: &made.title, listed: &listed };
    let back = |side: &Option<WasNow>, text: &str| match side {
        Some((was, now)) => made.edit.back(was.as_deref(), now, text).map(Some).ok_or(Halt::ChangedSince),
        None => Ok(None),
    };
    let change = |texts: Sides<&str>| {
        Ok(Sides {
            committed: back(&made.sides.committed, texts.committed)?,
            file: back(&made.sides.file, texts.file)?,
        })
    };
    write.write(None, change, |own| {
        gives(cx, eyes, &own, made.given.as_ref(), &|seen| back(&made.sides.file, seen).ok().flatten());
    })
}
