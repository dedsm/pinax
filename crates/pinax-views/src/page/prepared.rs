use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_meetings::meet::title;
use pinax_meetings::meet::work::{By, Done};
use pinax_meetings::state::{SeriesState, is_active};
use pinax_pages::page::{Page, stem};
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::Status;

use super::talks::Owing;
use super::{Dates, Day, status_of, status_said};
use crate::changed::moved::{Moved, PageMoved, SinceMet};
use crate::words::{counted, dated, listed_in_words, on_a_line};
use crate::work::{AtRight, Node, PageKind, Presses};

pub const SINCE: &str = "Since you last met";

pub const NOTHING_NEW: &str = "Nothing new on the work of this meeting.";

pub const OF_THIS_MEETING: &str = "From this meeting and its work";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewsTold {
    pub label: String,
    pub said: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovedTold {
    pub path: RelPath,
    pub title: String,
    pub kind: PageKind,
    pub stands: Option<AtRight>,
    pub news: Vec<NewsTold>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DoneTold {
    pub id: String,
    pub said: String,
    pub day: Day,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SinceTold {
    pub day: Day,
    pub pages: Vec<MovedTold>,
    pub done: Vec<DoneTold>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Others {
    pub label: String,
    pub between: Vec<Owing>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Together {
    pub since: Option<SinceTold>,
    pub between: Vec<Owing>,
    pub caption: Option<&'static str>,
    pub others: Option<Others>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Undated {
    pub label: String,
    pub said: &'static str,
}

pub(super) fn first_name(title: &str) -> &str {
    title.split_whitespace().next().unwrap_or(title)
}

fn stands(page: &Page) -> Option<AtRight> {
    let (_, said) = status_of(page)?;
    let presses = if page.text("status") == Some("blocked") { Presses::Late } else { Presses::Nothing };
    Some(AtRight { said: said.to_owned(), presses })
}

pub(crate) fn stands_now(page: &Page) -> Option<String> {
    status_of(page).map(|(_, words)| format!("Now {}", words.to_lowercase()))
}

fn told(news: &Moved, page: &Page, dates: Dates) -> Option<NewsTold> {
    let with = |label: &str, said: &str| NewsTold { label: format!("{label}: "), said: Some(said.to_owned()) };
    let alone = |label: String| NewsTold { label, said: None };
    let stood = |was: &Option<String>| was.as_deref()?.parse::<Status>().ok();
    Some(match news {
        Moved::New => alone("New".to_owned()),
        Moved::Now { status, was } => match (stood(was), status.parse().ok()) {
            (Some(Status::Idea), Some(Status::Planned)) => alone("Now planned".to_owned()),
            (Some(Status::Planned), Some(Status::Idea)) => alone("Now an idea".to_owned()),
            (Some(was), _) => alone(format!("Was {}", status_said(was).1.to_lowercase())),
            (None, _) => alone(stands_now(page)?),
        },
        Moved::Reached(milestone) => with("Reached", milestone),
        Moved::Decided(on, decision) => with(&format!("Decided {}", dates.day(*on).said), decision),
        Moved::Next(next) => with("Next", next),
    })
}

impl SinceTold {
    pub fn of(since: &SinceMet<'_>, pages: &[Node], index: &RefIndex<'_>, dates: Dates) -> SinceTold {
        let moved = |PageMoved { node, news }: &PageMoved<'_>| MovedTold {
            path: node.0.clone(),
            title: title(&node.0, &node.1).to_owned(),
            kind: PageKind::of(node, index),
            stands: stands(&node.1),
            news: news.iter().filter_map(|news| told(news, &node.1, dates)).collect(),
        };
        let named = |slug: &String| pages.iter().find(|(path, _)| stem(path.as_str()) == slug);
        let done = |done: &Done| {
            let by = match (done.by, done.people.as_slice()) {
                (By::Me, _) => "You",
                (By::Them, [one]) => named(one).map_or("They", |(path, page)| first_name(title(path, page))),
                (By::Them, _) => "They",
            };
            let said = format!("{by}: {}", on_a_line(&done.summary));
            DoneTold { id: done.uuid.clone(), said, day: dates.day(done.on) }
        };
        SinceTold {
            day: dates.day(since.on),
            pages: since.pages.iter().map(moved).collect(),
            done: since.done.iter().map(done).collect(),
        }
    }
}

impl Others {
    pub fn of(series: &SeriesState<'_>, between: Vec<Owing>) -> Option<Others> {
        let count: usize = between.iter().map(|side| side.promises.len()).sum();
        let names: Vec<String> =
            series.people.iter().map(|(path, page)| first_name(title(path, page)).to_owned()).collect();
        let label = format!("Show {count} more with {}", listed_in_words(&names));
        (count > 0).then_some(Others { label, between })
    }
}

impl Undated {
    pub(super) fn of(series: &SeriesState<'_>, today: Date) -> Option<Undated> {
        let last = series.last.filter(|_| is_active(series.page) && series.next.is_none())?;
        let ago = match today.days_since(last) {
            ..=0 => "today".to_owned(),
            days => format!("{} ago", counted(days)),
        };
        let label = format!("Last met {}, {ago}", dated(last, Some(today.year())));
        Some(Undated { label, said: "No next date" })
    }
}
