use std::collections::BTreeSet;

use pinax_attention::briefing::{Briefing, SourceState};
use pinax_attention::item::{Flag, Item};
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_meetings::meet::title;
use pinax_meetings::state::{Meeting, SeriesState, is_series, open_topics};
use pinax_pages::page::{Page, stem};
use pinax_pages::query::is_finished;
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::ShapeTag;

use crate::change::{Settles, settled_as};
use crate::words::counted;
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
    pub talks: Option<Talks>,
    pub groups: Vec<Regular>,
    pub held: BTreeSet<RelPath>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Promise {
    pub id: String,
    pub said: String,
    pub since: Option<AtRight>,
    pub settles: Option<Settles>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owing {
    pub name: String,
    pub promises: Vec<Promise>,
}

fn coming(meeting: &Meeting<'_>, today: Date, of: Option<String>) -> Coming {
    let days = meeting.date.days_since(today);
    let label = if days > 0 { format!("Next meeting, in {}", counted(days)) } else { "Next meeting".to_owned() };
    Coming {
        label,
        at: pressing(meeting.date, today),
        on: meeting.date,
        path: meeting.path.clone(),
        of,
        topics: open_topics([meeting]).into_iter().map(|topic| topic.text).collect(),
    }
}

fn past<'m>(held: impl Iterator<Item = &'m Meeting<'m>>) -> Vec<Past> {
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
            next: series.next_planned().map(|meeting| coming(meeting, today, None)),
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
        let planned = theirs.iter().filter(|series| is_kept(series)).filter_map(|series| {
            let meeting = series.next_planned()?;
            let of = (!series.is_with_only(person)).then(|| title(series.path, series.page).to_owned());
            Some((meeting, of))
        });
        let every_held = theirs.iter().flat_map(|series| series.held()).map(|meeting| meeting.path.clone()).collect();
        let next = planned.min_by_key(|(meeting, _)| (meeting.date, meeting.path));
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
            next: next.map(|(meeting, of)| coming(meeting, today, of)),
            talks: (!alone.is_empty()).then_some(Talks { name: "1:1s", often, last, held, regular: regulars }),
            groups: groups.into_iter().filter(|series| is_kept(series)).map(|series| regular(series, None)).collect(),
            held: every_held,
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
    if !ShapeTag::Person.on(&node.1) || day.sources.dstask.state != SourceState::Ok {
        return Vec::new();
    }
    let slug = stem(node.0.as_str());
    let called = title(&node.0, &node.1);
    let first = called.split_whitespace().next().unwrap_or(called);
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
        Promise { id: item.id.clone(), said: item.title.clone(), since, settles }
    };
    let side = |name: String, items: &[Item]| {
        let theirs = items.iter().filter(|item| item.people.iter().any(|person| person == slug));
        Owing { name, promises: theirs.map(promise).collect() }
    };
    let mine = owes.then(|| side(format!("You owe {first}"), &day.sections.owed));
    let owed = waits.then(|| side(format!("{first} owes you"), &day.sections.waiting));
    mine.into_iter().chain(owed).collect()
}
