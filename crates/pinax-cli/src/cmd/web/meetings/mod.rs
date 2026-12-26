mod closing;

use pinax_commits::apart::{Differs, OnFile, Sides, Whole, commit_whole, right_then_again};
use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_meetings::evidence::is_review_or_evidence;
use pinax_meetings::meet::change::{Edit, NotMade};
use pinax_meetings::meet::notes::{ends_the_section, notes_in, trimmed};
use pinax_meetings::meet::{Meet, World, plan, title};
use pinax_meetings::state::{Meeting, Node, SeriesState, is_series, meeting_of};
use pinax_pages::frontmatter::parse;
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_tasks::people::Tags;
use pinax_tasks::task::TaskRead;
use pinax_views::inbox::{in_the_way, is_linked_to};
use pinax_views::page::{
    ALL_MEETINGS, DECISION_ADDED, NOTES_SAVED, Owing, UNDONE, between_those_of, ends_the_notes, is_open, no_meeting,
    no_topic, notes_changed, takes_a_topic, ticked, topic_added, unsaved_topic,
};
use pinax_views::privacy::{CANNOT_CHANGE, Veil};
use pinax_web::meetings::{Asks, NotesAsked, OfAMeeting};
use pinax_web::shared::closed::Shut;
use pinax_web::shared::saving::{Outcome, Undo, Undone};
use pinax_web::shared::sheet::Titled;

use self::closing::Closed;
use super::shared::eyes::{Shown, gives, gives_a_page, takes_a_page_back};
use super::shared::sheet::crumbs;
use super::shared::writing::{Halt, Write, and_what_is_left, of_what_is_saved, undone_or_not, written};
use super::shared::{Served, is_linked, read_unless_unlocking, shut_store};
use crate::cmd::Context;
use crate::cmd::perf::config;
use crate::cmd::state::Briefed;

const THIS_PAGE: &str = "The meeting's page";

pub(super) type WasNow = (Option<String>, String);

pub(super) struct Made {
    path: RelPath,
    title: String,
    edit: Edit,
    sides: Sides<Option<WasNow>>,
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

pub(super) enum What {
    Page(Made),
    Closed(Box<Closed>),
}

impl From<Made> for What {
    fn from(made: Made) -> What {
        What::Page(made)
    }
}

pub(super) struct Done {
    pub said: String,
    pub left: Option<String>,
    pub made: What,
}

impl What {
    fn path(&self) -> &RelPath {
        match self {
            What::Page(made) => &made.path,
            What::Closed(closed) => closed.path(),
        }
    }

    fn undone(&self, cx: &Context<'_>, eyes: &Shown) -> Result<Option<String>, Halt> {
        match self {
            What::Closed(closed) => closed.opened_again(cx, eyes),
            What::Page(made) => match taken_away(cx, eyes, made) {
                Err(Halt::Differs(_)) => taken_out(cx, eyes, made),
                left => left,
            },
        }
    }
}

fn changes_what_stays(asked: &OfAMeeting, path: &RelPath, veil: &Veil<'_>) -> bool {
    match asked {
        OfAMeeting::Topic { .. } | OfAMeeting::Decision { .. } => false,
        OfAMeeting::Closing { .. } => true,
        OfAMeeting::Notes(_) => !veil.keeps_the_notes(path),
        OfAMeeting::Tick { topic, .. } => !veil.keeps_the_topic(path, topic),
    }
}

pub fn asks(served: Served<'_>) -> Asks<'_> {
    let Served { cx, eyes, .. } = served;
    Asks {
        meeting: Box::new(move |sight, path, asked| served.behind(sight, |veil| meeting(cx, eyes, veil, path, asked))),
    }
}

fn meeting<'c>(
    cx: &'c Context<'_>,
    eyes: &'c Shown,
    veil: Option<&Veil<'_>>,
    named: &str,
    asked: &OfAMeeting,
) -> Outcome<'c> {
    let shut = |shut: Shut| Outcome::Stopped(shut.in_a_line());
    let gone = || Outcome::Gone(no_meeting(named));
    read_unless_unlocking(cx, shut, |now| {
        if let Some(screen) = shut_store(now) {
            return shut(screen);
        }
        let listed = now.universe.files();
        let pages = store_pages(&listed, now.files);
        let index = RefIndex::of(&pages);
        let node = pages.iter().find(|(path, page)| path.as_str() == named && !is_review_or_evidence(page));
        let node = node.filter(|(path, _)| veil.is_none_or(|veil| veil.shows(path)));
        let Some(node) = node else { return gone() };
        let asking = Asking { cx: now, eyes, listed: &listed, pages: &pages, index: &index };
        let made = match (meeting_of(node, &index), asked) {
            (Some(_), _) if veil.is_some_and(|veil| changes_what_stays(asked, &node.0, veil)) => {
                return Outcome::Stopped(CANNOT_CHANGE.to_owned());
            }
            (Some((meeting, series)), _) if asking.is_taken(&meeting, series, asked) => match asked {
                OfAMeeting::Closing { notes, next } => asking.closes(&meeting, series, notes, *next),
                asked => asking.changes(node, series, asked),
            },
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
                path: Some(made.path().to_string()),
                undo: Some(undo(cx, eyes, made)),
            },
            Err(Halt::Already) => Outcome::Already,
            Err(Halt::Says(said)) => Outcome::Stopped(said),
            Err(Halt::NotesChanged { said, now }) => Outcome::NotesChanged { said, now },
            Err(Halt::Refused(refusal)) if refusal.code() == RefusalCode::NotFound => gone(),
            Err(Halt::Refused(refusal)) => Outcome::Refused(refusal),
            Err(Halt::Differs(Differs::InTheFile(path) | Differs::InTheCommit(path))) => {
                Outcome::Stopped(in_the_way(path.as_str()))
            }
            Err(Halt::ChangedSince) => gone(),
        }
    })
}

pub(super) struct Asking<'a> {
    pub cx: &'a Context<'a>,
    pub eyes: &'a Shown,
    pub listed: &'a [RelPath],
    pub pages: &'a [Node],
    pub index: &'a RefIndex<'a>,
}

fn sentence(refusal: &Refusal) -> String {
    format!("{}.", refusal.message().trim_end_matches('.'))
}

pub(super) fn not_taken(refusal: Refusal) -> Halt {
    Halt::Says(sentence(&refusal))
}

pub(super) fn not_taken_as_saved(refusal: Refusal) -> Halt {
    let why = Refusal::new(refusal.code(), sentence(&refusal));
    Halt::Refused(right_then_again(&of_what_is_saved(&why)))
}

fn both(text: String) -> Sides<Option<WasNow>> {
    Sides { committed: Some((None, text.clone())), file: Some((None, text)) }
}

pub(super) fn of_the_notes(NotesAsked { was, to }: &NotesAsked) -> Result<Option<Edit>, Halt> {
    if trimmed(was) == trimmed(to) {
        return Ok(None);
    }
    match ends_the_section(to) {
        Some(ends) => Err(Halt::Says(ends_the_notes(&ends))),
        None => Ok(Some(Edit::Notes(to.clone()))),
    }
}

pub(super) fn stand_as_opened(text: &str, NotesAsked { was, to }: &NotesAsked) -> Result<(), Halt> {
    let held = notes_in(text).unwrap_or_default();
    if held == trimmed(was) || held == trimmed(to) {
        return Ok(());
    }
    Err(Halt::NotesChanged { said: notes_changed(was != to), now: held.to_owned() })
}

impl Asking<'_> {
    fn is_taken(&self, meeting: &Meeting<'_>, (_, series): &Node, asked: &OfAMeeting) -> bool {
        match asked {
            OfAMeeting::Topic { on, .. } => takes_a_topic(meeting, series) && meeting.date == *on,
            OfAMeeting::Tick { .. } | OfAMeeting::Notes(_) | OfAMeeting::Closing { .. } => {
                is_open(meeting, self.cx.clock.today())
            }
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
            OfAMeeting::Notes(notes) | OfAMeeting::Closing { notes, .. } => {
                of_the_notes(notes)?.ok_or(Halt::Already)?
            }
        })
    }

    fn changes(&self, (path, page): &Node, series: &Node, asked: &OfAMeeting) -> Result<Done, Halt> {
        let (cx, eyes, title) = (self.cx, self.eyes, title(path, page));
        let edit = self.edit(series, asked)?;
        let topic = match asked {
            OfAMeeting::Topic { topic, .. } | OfAMeeting::Tick { topic, .. } => topic.as_str(),
            _ => "",
        };
        let write = Write { cx, path, title, listed: self.listed };
        let mut sides = Sides { committed: None, file: None };
        let change = |texts: Sides<&str>| {
            if let OfAMeeting::Notes(notes) = asked {
                stand_as_opened(texts.file, notes)?;
            }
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
        let left = write.write(None, change, |own| gives(cx, eyes, &own))?;
        let said = match asked {
            OfAMeeting::Topic { on, .. } => topic_added(*on, cx.clock.today()),
            OfAMeeting::Tick { topic, to } => ticked(topic, *to),
            OfAMeeting::Decision { .. } => DECISION_ADDED.to_owned(),
            OfAMeeting::Notes(_) | OfAMeeting::Closing { .. } => NOTES_SAVED.to_owned(),
        };
        let made = Made { path: path.clone(), title: title.to_owned(), edit, sides, is_new: false };
        Ok(Done { said, left, made: made.into() })
    }

    fn makes_its_page(&self, series: &Node, topic: &str, on: Date) -> Result<Done, Halt> {
        let (cx, eyes, today) = (self.cx, self.eyes, self.cx.clock.today());
        let (path, text) = self.planned(series, topic, on, &cx.task_read())?.write.ok_or(Halt::Already)?;
        let edit = Edit::topic(topic, on, today).map_err(not_taken)?;
        let title = parse(&text).map(|page| title(&path, &page).to_owned()).unwrap_or_default();
        let made = Made { path, title, edit, sides: both(text), is_new: true };
        let left = written(cx, |store| {
            let kept = commit_whole::<Halt>(&[made.page(Whole::Added)], None, store, cx.git)?;
            gives_a_page(cx, eyes, &made.path, made.text(), None);
            Ok(kept)
        })?;
        Ok(Done { said: topic_added(on, today), left, made: made.into() })
    }
}

fn undo<'c>(cx: &'c Context<'_>, eyes: &'c Shown, made: What) -> Undo<'c> {
    Box::new(move || {
        let shut = |shut: Shut| Undone::Stopped(shut.in_a_line());
        read_unless_unlocking(cx, shut, |now| {
            if let Some(screen) = shut_store(now) {
                return shut(screen);
            }
            let left = made.undone(now, eyes);
            undone_or_not(left.map(|left| and_what_is_left(UNDONE.to_owned(), left)).map_err(|halt| match halt {
                Halt::Refused(refusal) if refusal.code() == RefusalCode::NotFound => {
                    Halt::Says(no_meeting(made.path().as_str()))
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
    write.write(None, change, |own| gives(cx, eyes, &own))
}

pub fn between_them(cx: &Context<'_>, store: &Briefed, index: &RefIndex<'_>, series: &Node, tags: &Tags) -> Vec<Owing> {
    let tasks = TaskRead::Ok(store.tasks.clone());
    let (pages, config, today) = (&store.pages, &store.resolved, store.today);
    let world = World { pages, index, files: cx.files, config, tasks: &tasks, today };
    let state = SeriesState::of(series, pages, index);
    let theirs = world.series_tasks(&state).into_iter().map(|task| task.uuid.as_str()).collect();
    between_those_of(&state, &theirs, &store.briefing, tags.owed_tag().is_some(), tags.waiting_tag().is_some())
}

pub fn crumbs_of_a_meeting(above: &[&Node]) -> Vec<Titled> {
    let mut crumbs = crumbs(above);
    if let (Some(last), Some((series, _))) = (crumbs.last_mut(), above.first()) {
        *last = Titled::new(series, ALL_MEETINGS);
    }
    crumbs
}
