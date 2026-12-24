use pinax_kernel::refusal::{Refusal, RefusalCode};
use std::collections::BTreeMap;

use pinax_views::day_text::{PageWords, RowWords};
use pinax_views::find::FoundWords;
use pinax_views::work::{ListWords, SideWords};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::changes::Changes;
use crate::page::PageScreen;
use crate::session::{Listed, Started};

/// What `/api/day`, `/api/page` and `/api/list` answer when first asked: the day, a page or a list, or what cannot be read, the store or the page, as the
/// command line says it, the remedy included; or that another command is unlocking the store.
/// `/api/unlocked` answers one too, when its wait for that command passes the bound: the store, locked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Screen {
    Day(Box<PageWords>),
    Page(Box<PageScreen>),
    List(Box<ListWords>),
    Locked(String),
    Unlocking(String),
    Absent(String),
    Unreadable(String),
}

/// What they answer when given the screen as it was shown: the screen now, and the same with what changed marked,
/// if anything did.
#[derive(Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Followed {
    pub now: Screen,
    pub marked: Option<Marked>,
}

/// What changed on a screen: on the day the rows, each by its id, and on a page each block.
#[derive(Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Marked {
    Day(Vec<DayMark>),
    Page(Box<PageScreen>),
}

/// A row of the day that was not on the screen, or read differently there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct DayMark {
    pub id: String,
    pub new: bool,
}

/// What a key is exchanged for.
#[derive(Serialize, JsonSchema)]
pub struct Token<'a> {
    pub token: &'a str,
}

/// The words typed to find a page, in the body of what asks for them.
#[derive(Serialize, Deserialize, JsonSchema)]
pub struct Sought {
    pub words: String,
}

/// Every answer the app reads, and what it sends to find a page.
#[derive(Serialize, JsonSchema)]
pub struct Answers<'a> {
    pub screen: Screen,
    pub side: SideWords,
    pub sought: Sought,
    pub found: FoundWords,
    pub followed: Followed,
    pub changes: Changes,
    pub token: Token<'a>,
    pub listed: Listed,
    pub started: Started,
}

impl Followed {
    pub(crate) fn of(was: &Screen, now: Screen) -> Followed {
        let marked = match (was, &now) {
            (Screen::Day(was), Screen::Day(now)) => {
                let marked = marked_rows(was, now);
                (!marked.is_empty()).then_some(Marked::Day(marked))
            }
            (Screen::Page(was), Screen::Page(now)) => {
                let marked = now.since(was);
                (marked != **now).then(|| Marked::Page(Box::new(marked)))
            }
            _ => None,
        };
        Followed { now, marked }
    }
}

fn rows(words: &PageWords) -> impl Iterator<Item = &RowWords> {
    words.groups.iter().chain(&words.lists).flat_map(|group| &group.rows)
}

fn marked_rows(was: &PageWords, now: &PageWords) -> Vec<DayMark> {
    let shown: BTreeMap<&str, &RowWords> = rows(was).map(|row| (row.id.as_str(), row)).collect();
    rows(now)
        .filter(|row| shown.get(row.id.as_str()) != Some(row))
        .map(|row| DayMark { id: row.id.clone(), new: !shown.contains_key(row.id.as_str()) })
        .collect()
}

impl Screen {
    pub fn day(words: PageWords) -> Screen {
        Screen::Day(Box::new(words))
    }

    pub fn page(page: PageScreen) -> Screen {
        Screen::Page(Box::new(page))
    }

    pub fn list(words: ListWords) -> Screen {
        Screen::List(Box::new(words))
    }

    pub fn unlocking() -> Screen {
        Screen::Unlocking("Another command is unlocking the store. This page opens when it is done.".to_owned())
    }

    pub fn locked(refusal: &Refusal) -> Screen {
        Screen::Locked(refusal.message().to_owned())
    }
}

pub fn port_taken(port: u16) -> Refusal {
    Refusal::new(
        RefusalCode::PortTaken,
        format!("port {port} is taken: give another with --port, or none for a free one"),
    )
}

#[cfg(test)]
mod tests {
    use pinax_views::day_text::{DayKind, GroupWords};

    use super::*;

    #[test]
    fn a_row_is_marked_new_or_changed_by_its_id_wherever_it_stands() {
        let row = |id: &str, line: &str| RowWords {
            id: id.to_owned(),
            kind: DayKind::Project,
            title: id.to_owned(),
            path: None,
            flags: Vec::new(),
            line: Some(line.to_owned()),
            at: None,
        };
        let day = |groups: &[(&str, &str)], lists: &[(&str, &str)]| {
            let under = |rows: &[(&str, &str)]| {
                let rows: Vec<RowWords> = rows.iter().map(|(id, line)| row(id, line)).collect();
                vec![GroupWords { name: String::new(), shown: rows.len(), rows }]
            };
            Screen::day(PageWords {
                date: String::new(),
                said: String::new(),
                nothing: None,
                groups: under(groups),
                lists: under(lists),
                coming: None,
                carry: None,
                about: None,
            })
        };
        let was = day(&[("a", "x"), ("b", "x")], &[("c", "x")]);
        let now = day(&[("c", "x"), ("b", "y")], &[("d", "x")]);
        let mark = |id: &str, new: bool| DayMark { id: id.to_owned(), new };
        assert_eq!(Followed::of(&was, now).marked, Some(Marked::Day(vec![mark("b", false), mark("d", true)])));
        let same = day(&[("b", "x"), ("a", "x")], &[]);
        assert_eq!(Followed::of(&was, same).marked, None);
    }
}
