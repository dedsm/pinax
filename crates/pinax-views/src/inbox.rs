use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_meetings::evidence::is_review_or_evidence;
use pinax_pages::page::Page;
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::Kind;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::page::{kind_of, named_in_words};
use crate::words::ago;

type Node = (RelPath, Page);

/// The side bar's entry for the Inbox: how many captures wait there, unsaid while the store cannot be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct InboxEntry {
    pub name: String,
    pub count: Option<usize>,
}

/// The Inbox: what stands under its title, or what is said with none, then the captures, the latest first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct InboxWords {
    pub title: String,
    pub says: Option<String>,
    pub none: Option<String>,
    pub notes: Vec<NoteWords>,
}

/// A capture: its words, when it was captured, the page it is about, and the name a project started from it is offered.
/// `mark` stands for the file as it was read, and there is none when it could not be: then nothing is done with it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct NoteWords {
    pub path: String,
    pub mark: Option<String>,
    pub text: String,
    pub when: String,
    pub about: Option<PageNamed>,
    pub name: String,
}

/// A page a capture can be about, a project stand under, or a task name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct PageNamed {
    pub path: String,
    pub title: String,
}

pub struct Read<'a> {
    pub path: &'a RelPath,
    pub mark: String,
    pub text: &'a str,
    pub captured: Option<&'a (Date, String)>,
    pub about: Option<&'a str>,
    pub name: String,
}

const INBOX: &str = "Inbox";

pub fn takes_notes(page: &Page) -> bool {
    !is_review_or_evidence(page)
}

pub fn holds_projects(page: &Page) -> bool {
    matches!(kind_of(page), Some(Kind::Goal | Kind::Initiative | Kind::Area)) && !is_review_or_evidence(page)
}

impl PageNamed {
    pub fn of(node: &Node, index: &RefIndex<'_>, today: Date) -> PageNamed {
        PageNamed { path: node.0.to_string(), title: named_in_words(node, index, today) }
    }
}

impl InboxEntry {
    pub fn of(count: Option<usize>) -> InboxEntry {
        InboxEntry { name: INBOX.to_owned(), count }
    }
}

impl NoteWords {
    pub fn of(read: Read<'_>, index: &RefIndex<'_>, today: Date) -> NoteWords {
        let about = read.about.and_then(|about| index.resolve(about)).filter(|(_, page)| takes_notes(page));
        let when = match read.captured {
            Some((on, at)) => match today.days_since(*on) {
                days @ ..=1 => format!("Captured {}, {at}", ago(days)),
                days => format!("Captured {}", ago(days)),
            },
            None => "It does not say when".to_owned(),
        };
        NoteWords {
            path: read.path.to_string(),
            mark: Some(read.mark),
            text: read.text.to_owned(),
            when,
            about: about.map(|page| PageNamed::of(page, index, today)),
            name: read.name,
        }
    }

    pub fn unread(path: &RelPath, why: &str) -> NoteWords {
        NoteWords {
            path: path.to_string(),
            mark: None,
            text: path.to_string(),
            when: format!("It cannot be read ({why})"),
            about: None,
            name: String::new(),
        }
    }
}

impl InboxWords {
    pub fn of(notes: Vec<NoteWords>) -> InboxWords {
        let said = |is_said: bool, words: &str| is_said.then(|| words.to_owned());
        InboxWords {
            title: INBOX.to_owned(),
            says: said(!notes.is_empty(), "What you captured, waiting for a place."),
            none: said(notes.is_empty(), "Nothing is waiting"),
            notes,
        }
    }
}

pub const THIS_NOTE: &str = "This note";

pub const CAPTURED: &str = "Captured";

pub const NOT_CAPTURED: &str = "Undone: it is no longer captured";

pub const TAKEN_OFF: &str = "Taken off the Inbox";

pub const WAITS_AGAIN: &str = "Undone: it waits in the Inbox again";

pub fn added_to(title: &str) -> String {
    format!("Added to the history of “{title}”")
}

pub fn started(title: &str) -> String {
    format!("“{title}” is started")
}

pub fn no_place(path: &str) -> String {
    format!("`{path}` is gone, or takes no note. Pick another page.")
}

pub fn no_parent(path: &str) -> String {
    format!("`{path}` is gone, or is no goal, initiative or area. Pick another page.")
}

pub fn no_note(path: &str) -> String {
    format!("`{path}` is no longer in the Inbox.")
}

pub fn another_note(path: &str) -> String {
    format!("`{path}` was changed since it was shown. Read it again, then try again.")
}

pub fn unsaved_words(path: &str) -> String {
    format!(
        "`{path}` was changed after it was saved, so its words now are in no commit. Capture them anew, take the change \
         back with `git restore {path}`, then try again."
    )
}

pub fn in_the_way(path: &str) -> String {
    format!(
        "`{path}` is in the way: it was made just now, or the last commit holds it and the file is gone. Put that \
         right, then try again."
    )
}

pub fn is_linked_to(title: &str) -> String {
    format!("“{title}” is linked to by now. Take the links to it out first, then undo again.")
}

#[cfg(test)]
mod tests {
    use pinax_pages::frontmatter::parse;

    use super::*;

    #[test]
    fn a_note_says_when_it_was_captured_and_the_page_it_can_go_to() {
        let page = |path: &str, tags: &str| {
            let text = format!("---\ntitle: The {path}\nkind: resource\nstatus: active\ntags: [{tags}]\n---\n");
            (RelPath::new(path).expect("a path"), parse(&text).expect("a page"))
        };
        let pages = [page("resources/a.md", ""), page("resources/b.md", "evidence")];
        let index = RefIndex::of(&pages);
        let path = RelPath::new("raw/inbox/x.md").expect("a path");
        let today = "2026-12-09".parse().expect("a date");
        let note = |on: Option<&str>, about: Option<&str>| {
            let captured = on.map(|on| (on.parse().expect("a date"), "08:40".to_owned()));
            let (mark, name) = (String::new(), String::new());
            let read = Read { path: &path, mark, text: "x", captured: captured.as_ref(), about, name };
            let note = NoteWords::of(read, &index, today);
            (note.when, note.about.map(|about| about.title))
        };
        for (on, about, says, title) in [
            (Some("2026-12-09"), Some("[[a]]"), "Captured today, 08:40", Some("The resources/a.md")),
            (Some("2026-12-08"), Some("[[b]]"), "Captured yesterday, 08:40", None),
            (Some("2026-12-07"), Some("[[none]]"), "Captured 2 days ago", None),
            (None, None, "It does not say when", None),
        ] {
            assert_eq!(note(on, about), (says.to_owned(), title.map(str::to_owned)));
        }
    }
}
