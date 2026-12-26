use std::cmp::Reverse;
use std::collections::BTreeMap;

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_meetings::evidence::{Subject, about};
use pinax_meetings::meet::title;
use pinax_meetings::state::meeting_of;
use pinax_pages::page::{Page, stem};
use pinax_pages::query::is_finished;
use pinax_pages::resolve::RefIndex;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::inbox::{holds_projects, takes_notes};
use crate::page::named_in_words;
use crate::work::holds_tasks;
use crate::work::{PageKind, above, said_of};

type Node = (RelPath, Page);

const SHOWN: usize = 20;

const LATELY: usize = 6;

/// Which pages are sought: any, those a capture can be about, those a project can stand under, or those a task can.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Among {
    All,
    Notes,
    Projects,
    Work,
}

impl Among {
    pub fn holds(self, page: &Page) -> bool {
        match self {
            Among::All => true,
            Among::Notes => takes_notes(page),
            Among::Projects => holds_projects(page),
            Among::Work => holds_tasks(page),
        }
    }

    pub fn is_listed_whole(self) -> bool {
        matches!(self, Among::Projects | Among::Work)
    }
}

/// The pages found, at most twenty: what stands over them, and what is said under them, that there are more, that
/// none was found, or that the store cannot be read. `none` is when no page has the words typed, though it could be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FoundWords {
    pub heading: Option<String>,
    pub rows: Vec<FoundRow>,
    pub note: Option<String>,
    pub none: bool,
}

/// A page found: the page above it or its summary, or whom a review or evidence is about.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FoundRow {
    pub title: String,
    pub path: String,
    pub kind: PageKind,
    pub line: Option<String>,
}

fn folded(text: &str) -> String {
    text.to_lowercase().nfd().filter(|&letter| !is_combining_mark(letter)).collect()
}

fn whom(page: &Page, index: &RefIndex<'_>) -> Option<Whom> {
    Some(match about(page, index)? {
        Subject::Me => Whom::You,
        Subject::Person(named) => Whom::Person(
            index.resolve(&named).map_or_else(|| named.clone(), |(path, page)| title(path, page).to_owned()),
        ),
    })
}

enum Whom {
    You,
    Person(String),
}

fn says(text: &str, words: &str) -> bool {
    let spaced = |text: &str| {
        let folded = folded(text);
        let words = folded.split(|letter: char| !letter.is_alphanumeric()).filter(|word| !word.is_empty());
        format!(" {} ", words.collect::<Vec<_>>().join(" "))
    };
    spaced(text).contains(&spaced(words))
}

fn row(node: &Node, index: &RefIndex<'_>, today: Date) -> FoundRow {
    let (path, page) = node;
    let line = match whom(page, index) {
        Some(Whom::You) => Some("About you".to_owned()),
        Some(Whom::Person(name)) => Some(format!("About {name}")),
        None => match above(page, index) {
            Some(above) => {
                let is_said = meeting_of(node, index).is_some() && says(title(path, page), above);
                (!is_said).then(|| above.to_owned())
            }
            None => said_of(page, "summary"),
        },
    };
    FoundRow {
        title: named_in_words(node, index, today),
        path: path.to_string(),
        kind: PageKind::of(node, index),
        line,
    }
}

pub fn is_blank(words: &str) -> bool {
    words.trim().is_empty()
}

pub fn find(nodes: &[Node], words: &str, among: Among, today: Date) -> FoundWords {
    let index = RefIndex::of(nodes);
    let typed = folded(words);
    let typed: Vec<&str> = typed.split_whitespace().collect();
    let start = typed.join(" ");
    let mut found: Vec<(bool, bool, String, &Node)> = nodes
        .iter()
        .filter(|(_, page)| among.holds(page))
        .filter_map(|node| {
            let (path, page) = node;
            let name = folded(title(path, page));
            let person = match whom(page, &index) {
                Some(Whom::Person(name)) => folded(&name),
                _ => String::new(),
            };
            let held = [&name, &folded(stem(path.as_str())), &person];
            let holds = typed.iter().all(|word| held.iter().any(|text| text.contains(word)));
            holds.then(|| (is_finished(page), !name.starts_with(&start), name, node))
        })
        .collect();
    found.sort_by(|a, b| (a.0, a.1, &a.2, &a.3.0).cmp(&(b.0, b.1, &b.2, &b.3.0)));
    let more = found.len().saturating_sub(SHOWN);
    FoundWords {
        none: found.is_empty(),
        heading: None,
        rows: found.iter().take(SHOWN).map(|(.., node)| row(node, &index, today)).collect(),
        note: match more {
            _ if found.is_empty() => Some("No page has these words in its title or name.".to_owned()),
            0 => None,
            more => Some(format!("And {more} more")),
        },
    }
}

pub fn lately(nodes: &[Node], worked_on: &BTreeMap<RelPath, Date>, today: Date) -> FoundWords {
    let index = RefIndex::of(nodes);
    let mut dated: Vec<(Date, &Node)> = nodes
        .iter()
        .filter(|(_, page)| about(page, &index).is_none())
        .filter_map(|node| Some((*worked_on.get(&node.0)?, node)))
        .collect();
    dated.sort_by_cached_key(|(date, (path, page))| (Reverse(*date), folded(title(path, page)), path.clone()));
    let rows: Vec<FoundRow> = dated.into_iter().take(LATELY).map(|(_, node)| row(node, &index, today)).collect();
    FoundWords { heading: (!rows.is_empty()).then(|| "Worked on lately".to_owned()), rows, note: None, none: false }
}

impl FoundWords {
    pub fn shut() -> FoundWords {
        let note = Some("Nothing is found: the store cannot be read now.".to_owned());
        FoundWords { heading: None, rows: Vec::new(), note, none: false }
    }
}
