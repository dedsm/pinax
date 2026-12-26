use pinax_capture::capture::{self, Capture, Text};
use pinax_capture::inbox::{Note, captures, notes, pending};
use pinax_capture::log::{Message, entries_for, entry};
use pinax_commits::apart::{self as commits, Differs, LogEdit, OnFile, commit_whole, right_then_again};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::ReadError;
use pinax_links::lint::backlinks;
use pinax_pages::new::{NewError, Request, Store, new_named_after_its_title};
use pinax_pages::page::Page;
use pinax_pages::resolve::{RefIndex, link_ref, shared_stems, store_pages};
use pinax_pages::schema::{Kind, Status};
use pinax_views::inbox::{
    CAPTURED, InboxEntry, InboxWords, NOT_CAPTURED, NoteWords, Read, TAKEN_OFF, THIS_NOTE, WAITS_AGAIN, added_to,
    another_note, holds_projects, in_the_way, is_linked_to, no_note, no_parent, no_place, started, takes_notes,
    unsaved_words,
};
use pinax_views::page::named_in_words;
use pinax_views::privacy::Veil;
use pinax_web::change::{CaptureAsked, Filed, NoteAsked, Outcome, ProjectAsked, Undo, Undone};
use pinax_web::screen::Screen;

use super::change::{Halt, and_what_is_left, undone_or_not, written};
use super::changed::{Shown, gives_a_page, gives_an_entry, takes_a_page_back};
use super::edit::Links;
use super::web::{read_unless_unlocking, shut_store};
use super::{Context, unreadable};

type Node = (RelPath, Page);

pub fn inbox(cx: &Context<'_>) -> Screen {
    read_unless_unlocking(
        cx,
        |shut| shut,
        |cx| {
            if let Some(shut) = shut_store(cx) {
                return shut;
            }
            let listed = cx.universe.files();
            let pages = store_pages(&listed, cx.files);
            let (index, today) = (RefIndex::of(&pages), cx.clock.today());
            let words = notes(&listed, cx.files).into_iter().map(|note| match note {
                Err((path, why)) => NoteWords::unread(&path, &why.to_string()),
                Ok(note) => {
                    let read = Read {
                        path: &note.path,
                        mark: note.mark(),
                        text: &note.text,
                        captured: note.captured.as_ref(),
                        about: note.about.as_deref(),
                        name: note.names(),
                    };
                    NoteWords::of(read, &index, today)
                }
            });
            Screen::inbox(InboxWords::of(words.collect()))
        },
    )
}

pub fn waiting(cx: &Context<'_>) -> InboxEntry {
    InboxEntry::of(Some(pending(&cx.universe.files())))
}

enum Ends {
    Halted(Halt),
    Gone(String),
}

impl<T: Into<Halt>> From<T> for Ends {
    fn from(halt: T) -> Ends {
        Ends::Halted(halt.into())
    }
}

struct Made {
    said: String,
    left: Option<String>,
    path: Option<String>,
    back: Back,
}

enum Back {
    Captured(Whole),
    TakenOff(Whole),
    Added { note: Whole, page: RelPath, entry: String },
    Started { note: Whole, page: Whole, title: String, entry: String },
}

struct Whole {
    path: RelPath,
    text: String,
}

impl Whole {
    fn added(&self) -> OnFile<'_> {
        OnFile { path: &self.path, named: THIS_NOTE, whole: commits::Whole::Added(&self.text) }
    }

    fn removed(&self) -> OnFile<'_> {
        OnFile { path: &self.path, named: THIS_NOTE, whole: commits::Whole::Removed(&self.text) }
    }

    fn filed(&self) -> OnFile<'_> {
        OnFile { path: &self.path, named: THIS_NOTE, whole: commits::Whole::SavedThenRemoved(&self.text) }
    }
}

fn makes<'c>(
    cx: &'c Context<'_>,
    eyes: &'c Shown,
    make: impl FnOnce(&Context<'_>) -> Result<Made, Ends>,
) -> Outcome<'c> {
    let shut = |shut: Screen| Outcome::Stopped(shut.in_a_line());
    read_unless_unlocking(cx, shut, |now| {
        if let Some(screen) = shut_store(now) {
            return shut(screen);
        }
        match make(now) {
            Ok(Made { said, left, path, back }) => {
                Outcome::Made { said: and_what_is_left(said, left), path, undo: Some(undo(cx, eyes, back)) }
            }
            Err(Ends::Gone(said)) => Outcome::Gone(said),
            Err(Ends::Halted(halt)) => match halt {
                Halt::Refused(refusal) => Outcome::Refused(refusal),
                Halt::Says(said) | Halt::NotesChanged { said, .. } => Outcome::Stopped(said),
                Halt::Differs(Differs::InTheFile(path) | Differs::InTheCommit(path)) => {
                    Outcome::Stopped(in_the_way(path.as_str()))
                }
                Halt::Already | Halt::ChangedSince => Outcome::Already,
            },
        }
    })
}

fn named<'a>(pages: &'a [Node], path: &str, can_be: fn(&Page) -> bool) -> Option<&'a Node> {
    pages.iter().find(|(at, page)| at.as_str() == path && can_be(page))
}

pub fn capture<'c>(cx: &'c Context<'_>, eyes: &'c Shown, veil: Option<&Veil<'_>>, asked: &CaptureAsked) -> Outcome<'c> {
    let made = makes(cx, eyes, |cx| {
        let listed = cx.universe.files();
        let pages = store_pages(&listed, cx.files);
        let about = match &asked.about {
            Some(path) => {
                let node = named(&pages, path, takes_notes);
                let node = node.filter(|(path, _)| veil.is_none_or(|veil| veil.shows(path)));
                Some(node.ok_or_else(|| Ends::Gone(no_place(path)))?)
            }
            None => None,
        };
        let about = about.map(|(path, _)| capture::about(path, &listed));
        let made = capture::inbox(cx.clock.now(), &Text::new(asked.text.clone())?, about.as_ref(), None);
        if let Some(taken) = made.taken(cx.files) {
            return Err(taken.into());
        }
        let (Capture::Inbox { path, content: text, .. } | Capture::Named { path, content: text }) = made;
        let captured = Whole { path, text };
        let left = written(cx, |store| commit_whole(&[captured.added()], None, store, cx.git))?;
        Ok(Made { said: CAPTURED.to_owned(), left, path: None, back: Back::Captured(captured) })
    });
    match made {
        Outcome::Made { .. } if veil.is_some() => Outcome::Made { said: CAPTURED.to_owned(), path: None, undo: None },
        made => made,
    }
}

pub fn file<'c>(cx: &'c Context<'_>, eyes: &'c Shown, asked: &NoteAsked) -> Outcome<'c> {
    makes(cx, eyes, |cx| {
        let listed = cx.universe.files();
        let path = captures(&listed).into_iter().find(|path| path.as_str() == asked.path);
        let gone = || Ends::Gone(no_note(&asked.path));
        let path = path.ok_or_else(gone)?;
        let content = match cx.files.read_text(path) {
            Err(ReadError::Missing) => return Err(gone()),
            read => read.map_err(|error| unreadable(path, error))?,
        };
        let note = Note::of(path.clone(), content);
        if note.mark() != asked.mark {
            return Err(Halt::Says(another_note(&asked.path)).into());
        }
        let filing = Filing { cx, eyes, listed: &listed, note };
        filing.files(&asked.filed).map_err(|ends| match ends {
            Ends::Halted(Halt::Differs(Differs::InTheFile(at))) if at.as_str() == asked.path => {
                Halt::Says(another_note(&asked.path)).into()
            }
            Ends::Halted(Halt::Differs(Differs::InTheCommit(at))) if at.as_str() == asked.path => {
                Halt::Says(unsaved_words(&asked.path)).into()
            }
            ends => ends,
        })
    })
}

struct Filing<'a> {
    cx: &'a Context<'a>,
    eyes: &'a Shown,
    listed: &'a [RelPath],
    note: Note,
}

impl Filing<'_> {
    fn files(self, filed: &Filed) -> Result<Made, Ends> {
        let pages = store_pages(self.listed, self.cx.files);
        match filed {
            Filed::Off => self.off(),
            Filed::History(page) => {
                let node = named(&pages, page, takes_notes).ok_or_else(|| Ends::Gone(no_place(page)))?;
                self.in_the_history_of(node, &pages)
            }
            Filed::Project(project) => self.starts(project, &pages),
        }
    }

    fn whole(self) -> Whole {
        Whole { path: self.note.path, text: self.note.content }
    }

    fn off(self) -> Result<Made, Ends> {
        let cx = self.cx;
        let filed = self.whole();
        let left = written(cx, |store| commit_whole(&[filed.filed()], None, store, cx.git))?;
        Ok(Made { said: TAKEN_OFF.to_owned(), left, path: None, back: Back::TakenOff(filed) })
    }

    fn in_the_history_of(self, node: &Node, pages: &[Node]) -> Result<Made, Ends> {
        let (cx, eyes, path) = (self.cx, self.eyes, &node.0);
        let says = self.note.in_the_history_of(link_ref(path.as_str(), &shared_stems(self.listed)));
        let entry = entry(cx.clock.today(), &Message::new(&says)?);
        let filed = self.whole();
        let left = written(cx, |store| {
            let logged = LogEdit::Adds(&entry);
            let kept = commit_whole::<Halt>(&[filed.filed()], Some(logged), store, cx.git)?;
            gives_an_entry(cx, eyes, path, logged);
            Ok(kept)
        })?;
        let said = added_to(&named_in_words(node, &RefIndex::of(pages), cx.clock.today()));
        let back = Back::Added { note: filed, page: path.clone(), entry };
        Ok(Made { said, left, path: None, back })
    }

    fn starts(self, asked: &ProjectAsked, pages: &[Node]) -> Result<Made, Ends> {
        let (cx, eyes, listed) = (self.cx, self.eyes, self.listed);
        let shared = shared_stems(listed);
        let under = match &asked.under {
            Some(path) => Some(named(pages, path, holds_projects).ok_or_else(|| Ends::Gone(no_parent(path)))?),
            None => None,
        };
        let request = Request {
            kind: Kind::Project,
            slug: None,
            title: Some(asked.title.clone()),
            status: Some(Status::Active),
            attention: None,
            summary: None,
            next: asked.step.clone(),
            due: None,
            horizon: None,
            parent: under.map(|(path, _)| link_ref(path.as_str(), &shared).to_owned()),
            tags: None,
        };
        let (extra, today) = (cx.extra_fields(), cx.clock.today());
        let store = Store { files: cx.files, listed, extra: &extra };
        let plan = new_named_after_its_title(request, &store, &Links(listed), today).map_err(|error| match error {
            NewError::Refused(refusal) => right_then_again(&refusal),
            NewError::Unreadable(at) => unreadable(&at.path, at.error),
        })?;
        let [write] = plan.set().writes() else {
            return Err(Halt::Already.into());
        };
        let page = Whole { path: write.path.clone(), text: write.text.clone() };
        let mut with_it = listed.to_vec();
        with_it.push(page.path.clone());
        let says = self.note.starts(link_ref(page.path.as_str(), &shared_stems(&with_it)));
        let entry = entry(today, &Message::new(&says)?);
        let filed = self.whole();
        let left = written(cx, |store| {
            let logged = LogEdit::Adds(&entry);
            let kept = commit_whole::<Halt>(&[page.added(), filed.filed()], Some(logged), store, cx.git)?;
            gives_a_page(cx, eyes, &page.path, &page.text, Some(&entry));
            Ok(kept)
        })?;
        let path = Some(page.path.to_string());
        let back = Back::Started { note: filed, page, title: asked.title.clone(), entry };
        Ok(Made { said: started(&asked.title), left, path, back })
    }
}

fn undo<'c>(cx: &'c Context<'_>, eyes: &'c Shown, back: Back) -> Undo<'c> {
    Box::new(move || {
        let shut = |shut: Screen| Undone::Stopped(shut.in_a_line());
        read_unless_unlocking(cx, shut, |now| match shut_store(now) {
            Some(screen) => shut(screen),
            None => undone_or_not(undone(now, eyes, &back)),
        })
    })
}

pub(super) fn is_linked(cx: &Context<'_>, page: &RelPath, entry: Option<&str>) -> bool {
    let listed = cx.universe.files();
    let pages = store_pages(&listed, cx.files);
    let index = RefIndex::of(&pages);
    let entries = entries_for(page, &listed, cx.files);
    let is_about = |note: Note| {
        let about = note.about.as_deref().and_then(|about| index.resolve(about));
        about.is_some_and(|(path, _)| path == page)
    };
    let is_its_own = |line: &String| entry == Some(line.as_str());
    (entry.is_none() || entries.iter().any(is_its_own))
        && (entries.iter().any(|line| !is_its_own(line))
            || !backlinks(page, &listed, cx.files).is_empty()
            || notes(&listed, cx.files).into_iter().flatten().any(is_about))
}

fn undone(cx: &Context<'_>, eyes: &Shown, back: &Back) -> Result<String, Halt> {
    let (files, entry) = match back {
        Back::Captured(note) => (vec![note.removed()], None),
        Back::TakenOff(note) => (vec![note.added()], None),
        Back::Added { note, entry, .. } => (vec![note.added()], Some(entry)),
        Back::Started { note, page, entry, .. } => (vec![note.added(), page.removed()], Some(entry)),
    };
    let left = written(cx, |store| {
        if let Back::Started { page, title, entry, .. } = back
            && cx.files.read_text(&page.path).as_ref() == Ok(&page.text)
            && is_linked(cx, &page.path, Some(entry))
        {
            return Err(Halt::Says(is_linked_to(title)));
        }
        let kept = commit_whole::<Halt>(&files, entry.map(|entry| LogEdit::TakesBack(entry)), store, cx.git)?;
        match back {
            Back::Captured(_) | Back::TakenOff(_) => {}
            Back::Added { page, entry, .. } => gives_an_entry(cx, eyes, page, LogEdit::TakesBack(entry)),
            Back::Started { page, entry, .. } => takes_a_page_back(cx, eyes, &page.path, Some(entry)),
        }
        Ok(kept)
    })?;
    let said = if matches!(back, Back::Captured(_)) { NOT_CAPTURED } else { WAITS_AGAIN };
    Ok(and_what_is_left(said.to_owned(), left))
}
