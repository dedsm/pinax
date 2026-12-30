use std::collections::BTreeSet;

use pinax_attention::briefing::{Briefing, SourceState};
use pinax_attention::item::{Flag, Item};
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_meetings::meet::title;
use pinax_meetings::state::{Meeting, SeriesState, is_series, open_topics, with_how_many};
use pinax_pages::page::{Page, stem};
use pinax_pages::query::is_finished;
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::ShapeTag;

use super::meetings::takes_a_topic;
use super::prepared::{Undated, first_name};
use crate::change::{Settles, settled_as};
use crate::task_text::task_path;
use crate::words::{counted, dated, listed_in_words};
use crate::work::others::{how_often, pressing};
use crate::work::{AtRight, Presses};

const LAST: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Coming {
    pub label: String,
    pub at: Option<AtRight>,
    pub on: Date,
    pub path: RelPath,
    pub of: Option<String>,
    pub topics: Vec<String>,
    pub adds: Option<AddsTopic>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddsTopic {
    pub path: RelPath,
    pub on: Date,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unplanned {
    pub label: String,
    pub of: Option<Regular>,
    pub adds: AddsTopic,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Past {
    pub path: RelPath,
    pub on: Date,
    pub decided: String,
    pub topics: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Regular {
    pub path: RelPath,
    pub title: String,
    pub held: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Talks {
    pub name: &'static str,
    pub often: Option<String>,
    pub last: Vec<Past>,
    pub held: usize,
    pub regular: Vec<Regular>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Met {
    pub next: Option<Coming>,
    pub unplanned: Option<Unplanned>,
    pub undated: Option<Undated>,
    pub talks: Option<Talks>,
    pub groups: Vec<Regular>,
    pub held: BTreeSet<RelPath>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Promise {
    pub id: String,
    pub who: Option<String>,
    pub said: String,
    pub path: Option<String>,
    pub since: Option<AtRight>,
    pub settles: Option<Settles>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owing {
    pub name: String,
    pub promises: Vec<Promise>,
}

fn unplanned_of(series: &SeriesState<'_>, on: Date, today: Date, is_named: bool) -> Unplanned {
    let day = if on == today { "today".to_owned() } else { format!("on {}", dated(on, Some(today.year()))) };
    Unplanned {
        label: format!("You meet {day}"),
        of: is_named.then(|| regular(series, None)),
        adds: AddsTopic { path: series.path.clone(), on },
    }
}

fn coming(meeting: &Meeting<'_>, today: Date, of: Option<String>, adds: Option<AddsTopic>) -> Coming {
    let days = meeting.date.days_since(today);
    let label = if days > 0 { format!("Next meeting, in {}", counted(days)) } else { "Next meeting".to_owned() };
    Coming {
        label,
        at: pressing(meeting.date, today),
        on: meeting.date,
        path: meeting.path.clone(),
        of,
        topics: open_topics([meeting]).into_iter().map(|topic| topic.text).collect(),
        adds,
    }
}

pub(super) fn past<'m>(held: impl Iterator<Item = &'m Meeting<'m>>) -> Vec<Past> {
    let mut held: Vec<&Meeting<'_>> = held.collect();
    held.sort_by(|a, b| (b.date, b.path).cmp(&(a.date, a.path)));
    let past = |meeting: &Meeting<'_>| Past {
        path: meeting.path.clone(),
        on: meeting.date,
        decided: meeting.decided(),
        topics: meeting.talked_about(),
    };
    held.into_iter().map(past).collect()
}

fn regular(series: &SeriesState<'_>, held: Option<String>) -> Regular {
    Regular { path: series.path.clone(), title: title(series.path, series.page).to_owned(), held }
}

fn all_held(held: usize) -> String {
    if held == 0 { "None held yet".to_owned() } else { format!("All {held} held") }
}

impl Met {
    pub fn of(node: &(RelPath, Page), pages: &[(RelPath, Page)], index: &RefIndex<'_>, today: Date) -> Met {
        if is_series(&node.1) {
            Met::at(node, pages, index, today)
        } else if ShapeTag::Person.on(&node.1) {
            Met::with(&node.0, pages, index, today)
        } else {
            Met::default()
        }
    }

    fn at(node: &(RelPath, Page), pages: &[(RelPath, Page)], index: &RefIndex<'_>, today: Date) -> Met {
        let series = SeriesState::of(node, pages, index);
        let last = past(series.held());
        let held = last.iter().map(|past| past.path.clone()).collect();
        let talks = Talks { name: "Held", often: None, held: last.len(), last, regular: Vec::new() };
        Met {
            next: series.next_planned().map(|meeting| coming(meeting, today, None, None)),
            unplanned: series.next_without_a_page(today).map(|on| unplanned_of(&series, on, today, false)),
            undated: Undated::of(&series, today),
            talks: (talks.held > 0).then_some(talks),
            groups: Vec::new(),
            held,
        }
    }

    fn with(person: &RelPath, pages: &[(RelPath, Page)], index: &RefIndex<'_>, today: Date) -> Met {
        let every = pages.iter().filter(|(_, page)| is_series(page)).map(|node| SeriesState::of(node, pages, index));
        let mut theirs: Vec<SeriesState<'_>> = every.filter(|series| series.is_with(person)).collect();
        theirs.sort_by_cached_key(|series| (title(series.path, series.page).to_lowercase(), series.path.clone()));
        let is_kept = |series: &SeriesState<'_>| !is_finished(series.page);
        let is_one_of_two = theirs.iter().filter(|series| is_kept(series) && series.is_with_only(person)).count() > 1;
        let is_named = |series: &SeriesState<'_>| is_one_of_two || !series.is_with_only(person);
        let ahead = theirs.iter().filter(|series| is_kept(series)).filter_map(|series| {
            let planned = series.next_planned();
            let on = planned.map(|meeting| meeting.date).or_else(|| series.next_without_a_page(today))?;
            Some((on, planned.map_or(series.path, |meeting| meeting.path), planned, series))
        });
        let first = ahead.min_by_key(|(on, path, ..)| (*on, *path));
        let next = first.as_ref().and_then(|(_, _, planned, series)| {
            let of = is_named(series).then(|| title(series.path, series.page).to_owned());
            let meeting = (*planned)?;
            let adds =
                takes_a_topic(meeting, series.page).then(|| AddsTopic { path: meeting.path.clone(), on: meeting.date });
            Some(coming(meeting, today, of, adds))
        });
        let is_there = |meeting: &&Meeting<'_>| meeting.held() || next.is_none() && meeting.planned();
        let every = theirs.iter().flat_map(|series| &series.meetings).filter(is_there);
        let no_longer_next = every.map(|meeting| meeting.path.clone()).collect();
        let unplanned = first.filter(|(_, _, planned, _)| planned.is_none());
        let unplanned = unplanned.map(|(on, _, _, series)| unplanned_of(series, on, today, is_named(series)));
        let (alone, groups): (Vec<_>, Vec<_>) = theirs.iter().partition(|series| series.is_with_only(person));
        let alone: Vec<_> =
            alone.into_iter().filter(|series| is_kept(series) || series.held().next().is_some()).collect();
        let mut last = past(alone.iter().flat_map(|series| series.held()));
        let held = last.len();
        last.truncate(LAST);
        let often = match alone.as_slice() {
            [one] if is_kept(one) => how_often(one.page),
            _ => None,
        };
        let regulars = alone.iter().map(|series| regular(series, Some(all_held(series.held().count())))).collect();
        Met {
            next,
            unplanned,
            undated: None,
            talks: (!alone.is_empty()).then_some(Talks { name: "1:1s", often, last, held, regular: regulars }),
            groups: groups.into_iter().filter(|series| is_kept(series)).map(|series| regular(series, None)).collect(),
            held: no_longer_next,
        }
    }

    pub fn shown(&self) -> BTreeSet<RelPath> {
        let talks = self.talks.iter();
        let held = talks.clone().flat_map(|talks| talks.last.iter().map(|past| &past.path));
        let regular = talks.flat_map(|talks| &talks.regular).chain(&self.groups).map(|regular| &regular.path);
        held.chain(regular).chain(self.next.iter().map(|next| &next.path)).cloned().collect()
    }
}

pub fn between(node: &(RelPath, Page), day: &Briefing, owes: bool, waits: bool) -> Vec<Owing> {
    if !ShapeTag::Person.on(&node.1) {
        return Vec::new();
    }
    let slug = stem(node.0.as_str());
    let is_theirs = |item: &Item| item.people.iter().any(|person| person == slug);
    owing(Some(node), day, (owes, waits), &is_theirs, &|_| None)
}

pub fn between_those_of(
    series: &SeriesState<'_>,
    tasks: &BTreeSet<&str>,
    day: &Briefing,
    owes: bool,
    waits: bool,
) -> Vec<Owing> {
    let (only, group) = match series.people.as_slice() {
        [person] if with_how_many(series.page) == 1 => (Some(*person), &[][..]),
        people => (None, people),
    };
    let is_theirs = |item: &Item| item.task.as_ref().is_some_and(|task| tasks.contains(task.uuid.as_str()));
    let who = |item: &Item| {
        let with = group.iter().filter(|(path, _)| item.people.iter().any(|person| person == stem(path.as_str())));
        let names: Vec<String> = with.map(|(path, page)| first_name(title(path, page)).to_owned()).collect();
        (!names.is_empty()).then(|| listed_in_words(&names))
    };
    owing(only, day, (owes, waits), &is_theirs, &who)
}

fn owing(
    with: Option<&(RelPath, Page)>,
    day: &Briefing,
    (owes, waits): (bool, bool),
    is_theirs: &dyn Fn(&Item) -> bool,
    who: &dyn Fn(&Item) -> Option<String>,
) -> Vec<Owing> {
    if day.sources.tasks.state != SourceState::Ok {
        return Vec::new();
    }
    let first = with.map(|(path, page)| first_name(title(path, page)));
    let (mine, theirs) = match first {
        Some(first) => (format!("You owe {first}"), format!("{first} owes you")),
        None => ("You owe them".to_owned(), "They owe you".to_owned()),
    };
    let promise = |item: &Item| {
        let since = item.age_days.map(|days| match counted(days) {
            since if item.has(Flag::OwedAlert) => {
                AtRight { said: format!("{since}, too long"), presses: Presses::Late }
            }
            _ if days <= 0 => AtRight::plain("Today".to_owned()),
            since => AtRight::plain(since),
        });
        let settles = item.task.as_ref().map(|task| Settles {
            task: task.uuid.clone(),
            name: settled_as(day.sections.owed.iter().any(|owed| owed.id == item.id), true).to_owned(),
        });
        let path = item.task.as_ref().map(|task| task_path(&task.uuid));
        Promise { id: item.id.clone(), who: who(item), said: item.title.clone(), path, since, settles }
    };
    let side = |name: String, items: &[Item]| Owing {
        name,
        promises: items.iter().filter(|item| is_theirs(item)).map(promise).collect(),
    };
    let mine = owes.then(|| side(mine, &day.sections.owed));
    let owed = waits.then(|| side(theirs, &day.sections.waiting));
    mine.into_iter().chain(owed).collect()
}
