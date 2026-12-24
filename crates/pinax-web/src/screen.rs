use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_views::day_text::PageWords;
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

/// What changed on a screen: on the day the picks, by their places in its list, and on a page each block.
#[derive(Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Marked {
    Day(Vec<usize>),
    Page(Box<PageScreen>),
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
                let mut shown = was.picks.clone();
                let same = |pick| shown.iter().position(|was| was == pick).map(|at| shown.swap_remove(at)).is_some();
                let kept: Vec<bool> = now.picks.iter().map(same).collect();
                let differ: Vec<usize> = (0..kept.len()).filter(|&at| !kept[at]).collect();
                (!differ.is_empty()).then_some(Marked::Day(differ))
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
    use pinax_views::day_text::RowWords;

    use super::*;

    #[test]
    fn a_pick_is_marked_when_no_row_read_so_before_wherever_it_stands() {
        let row = |title: &str| RowWords {
            why: "Focus".to_owned(),
            overdue: false,
            days: None,
            title: title.to_owned(),
            path: None,
            line: None,
        };
        let day = |titles: &[&str]| {
            Screen::day(PageWords {
                date: String::new(),
                counts: String::new(),
                limits: Vec::new(),
                balance: None,
                picks: titles.iter().map(|title| row(title)).collect(),
                nothing: String::new(),
                left_out: String::new(),
                groups: Vec::new(),
                sources: Vec::new(),
            })
        };
        for (was, now, marked) in [
            (&["a", "b"][..], &["b", "a"][..], None),
            (&["a", "b"], &["b"], None),
            (&["a", "b"], &["c", "a", "a"], Some(Marked::Day(vec![0, 2]))),
        ] {
            assert_eq!(Followed::of(&day(was), day(now)).marked, marked, "{was:?} to {now:?}");
        }
    }
}
