//! Where a series stands, computed and never stored (brain.py 5369–5446: `_meeting_date`, `_meetings_of`, `_is_held`,
//! `_is_planned`, `_open_topic_info`, `_series_people`, `_series_state`): its meetings, who it is with, its last and
//! next meeting, whether it is overdue, and the topics still open after its held meetings.
//!
//! A meeting of a series is a page whose `parent` is it and whose file name starts with its date. One whose status is
//! `done` was held; one neither done nor archived is planned. `last` is the latest held meeting, `next` the earliest
//! planned one, else `last` (or the series' `created`) plus its cadence (none without one). An active series is
//! overdue when its next meeting plus its grace days is before today, or a planned page is dated before today. The
//! state but `overdue` depends on the pages alone, so `mocs/meetings.md` never goes stale overnight.

use std::collections::BTreeMap;

use pinax_config::resolved::Resolved;
use pinax_kernel::date::{Cadence, Date};
use pinax_kernel::relpath::RelPath;
use pinax_links::inherit::{PerPage, resolve};
use pinax_pages::page::{Page, ref_values};
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::ShapeTag;

use crate::sensitive::meeting_date;
use crate::topics::{Topic, topics_of};

/// A page as the store holds it: its path and its frontmatter.
pub type Node = (RelPath, Page);

/// One meeting of a series.
#[derive(Clone, Copy, Debug)]
pub struct Meeting<'a> {
    pub date: Date,
    pub path: &'a RelPath,
    pub page: &'a Page,
}

impl Meeting<'_> {
    /// Whether it was held: its status is `done`.
    pub fn held(&self) -> bool {
        self.page.text("status") == Some("done")
    }

    /// Whether it is still planned: neither done nor archived.
    pub fn planned(&self) -> bool {
        !matches!(self.page.text("status"), Some("done" | "archived"))
    }
}

/// Where a series stands.
#[derive(Clone, Debug)]
pub struct SeriesState<'a> {
    pub path: &'a RelPath,
    pub page: &'a Page,
    /// Its meetings, oldest first.
    pub meetings: Vec<Meeting<'a>>,
    /// The person pages its `with` names that resolve, in its order.
    pub people: Vec<&'a Node>,
    pub last: Option<Date>,
    pub next: Option<Date>,
}

/// Whether `page` is a series.
pub fn is_series(page: &Page) -> bool {
    ShapeTag::Series.on(page)
}

/// Whether `page` is an active series.
pub fn is_active(page: &Page) -> bool {
    page.text("status") == Some("active")
}

impl<'a> SeriesState<'a> {
    /// The state of the series `series` among `pages` (the store's pages with frontmatter, `index` resolving their
    /// references).
    pub fn of(series: &'a Node, pages: &'a [Node], index: &RefIndex<'a>) -> SeriesState<'a> {
        let (path, page) = series;
        let mut meetings: Vec<Meeting<'a>> = pages
            .iter()
            .filter(|(p, m)| p != path && index.parent_of(m).is_some_and(|(s, _)| s == path))
            .filter_map(|(p, m)| Some(Meeting { date: meeting_date(p)?, path: p, page: m }))
            .collect();
        meetings.sort_by(|a, b| (a.date, a.path).cmp(&(b.date, b.path)));
        let people = ref_values(page.get("with")).into_iter().filter_map(|r| index.resolve(r)).collect();
        let last = meetings.iter().rev().find(|m| m.held()).map(|m| m.date);
        let planned = meetings.iter().find(|m| m.planned()).map(|m| m.date);
        let next = planned.or_else(|| {
            let cadence: Cadence = page.text("cadence")?.parse().ok()?;
            let base = last.or_else(|| page.text("created")?.parse().ok())?;
            base.add_cadence(cadence)
        });
        SeriesState { path, page, meetings, people, last, next }
    }

    /// Its held meetings, oldest first.
    pub fn held(&self) -> impl Iterator<Item = &Meeting<'a>> {
        self.meetings.iter().filter(|m| m.held())
    }

    /// Its planned meetings, oldest first.
    pub fn planned(&self) -> impl Iterator<Item = &Meeting<'a>> {
        self.meetings.iter().filter(|m| m.planned())
    }

    /// The dates of its planned meetings before `today`.
    pub fn planned_past(&self, today: Date) -> Vec<Date> {
        self.planned().map(|m| m.date).filter(|d| *d < today).collect()
    }

    /// Whether it is overdue on `today`, `grace` its grace days: an active series whose next meeting plus its grace is
    /// past, or with a planned page dated before today.
    pub fn overdue(&self, today: Date, grace: i64) -> bool {
        let late = self.next.and_then(|n| n.add_days(grace)).is_some_and(|d| d < today);
        is_active(self.page) && (late || !self.planned_past(today).is_empty())
    }

    /// The planned meeting on its next date, when there is one.
    pub fn next_planned(&self) -> Option<&Meeting<'a>> {
        self.planned().find(|m| Some(m.date) == self.next)
    }

    /// The person stems it is with, sorted.
    pub fn people_stems(&self) -> Vec<String> {
        let mut stems: Vec<String> =
            self.people.iter().map(|(p, _)| pinax_pages::page::stem(p.as_str()).to_owned()).collect();
        stems.sort();
        stems
    }
}

/// The grace days in force for the series `series` (its own `grace_days`, else `meetings.grace_days`), as `config
/// --page` resolves them.
pub fn grace(series: &Node, config: &Resolved, index: &RefIndex<'_>) -> i64 {
    resolve(series, PerPage::GraceDays, config, index).value().as_int().unwrap_or(0)
}

/// A topic still open after a series' held meetings: its identity, its latest words, and whether the latest held page
/// already carried it from an earlier one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenTopic {
    pub id: String,
    pub text: String,
    pub carried: bool,
}

/// The topics still open after `held` (held meetings, oldest first): unticked and unstruck on a held page, and not
/// ticked or struck on a later one, in the order each was first raised.
pub fn open_topics<'m>(held: impl IntoIterator<Item = &'m Meeting<'m>>) -> Vec<OpenTopic> {
    let mut fold = OpenFold::default();
    for meeting in held {
        fold.add(topics_of(meeting.page.body(), &meeting.date.to_string()));
    }
    fold.open()
}

/// The open topics folded over held meetings one at a time, oldest first: each topic's latest state wins.
#[derive(Clone, Debug, Default)]
pub struct OpenFold {
    order: Vec<String>,
    /// Each topic's id: whether it is open, its latest words, whether it was carried there.
    state: BTreeMap<String, (bool, String, bool)>,
}

impl OpenFold {
    /// Folds in the topics of the next held meeting.
    pub fn add(&mut self, topics: Vec<Topic>) {
        for t in topics {
            if !self.state.contains_key(&t.id) {
                self.order.push(t.id.clone());
            }
            self.state.insert(t.id, (!(t.ticked || t.struck), t.text, t.carried));
        }
    }

    /// The topics still open, in the order each was first raised.
    pub fn open(&self) -> Vec<OpenTopic> {
        self.order
            .iter()
            .filter_map(|id| {
                let (open, text, carried) = self.state.get(id)?;
                open.then(|| OpenTopic { id: id.clone(), text: text.clone(), carried: *carried })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;
    use pinax_pages::resolve::store_pages;

    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn date(text: &str) -> Date {
        text.parse().expect("a date")
    }

    fn store(files: &[(&str, String)]) -> Vec<Node> {
        let listed: Vec<RelPath> = files.iter().map(|(p, _)| path(p)).collect();
        let store = files.iter().fold(MemoryStore::new(), |s, (p, t)| s.with(path(p), t.clone()));
        store_pages(&listed, &store)
    }

    fn series(cadence: &str, created: &str) -> String {
        format!("---\ntitle: S\nstatus: active\ncreated: {created}\ntags: [series]\ncadence: {cadence}\n---\n")
    }

    fn meeting(status: &str) -> String {
        format!("---\nstatus: {status}\nparent: \"[[n-0000a1]]\"\n---\n")
    }

    fn series_of(pages: &[Node]) -> &Node {
        pages.iter().find(|(p, _)| p.as_str() == "resources/n-0000a1.md").expect("the series")
    }

    fn state_of(pages: &[Node]) -> (Option<Date>, Option<Date>) {
        let index = RefIndex::of(pages);
        let st = SeriesState::of(series_of(pages), pages, &index);
        (st.last, st.next)
    }

    // brain's SeriesState.test_last_and_next
    #[test]
    fn last_and_next() {
        let none = store(&[("resources/n-0000a1.md", series("1w", "2026-12-01"))]);
        assert_eq!(state_of(&none), (None, Some(date("2026-12-08"))), "created plus the cadence");
        let held = store(&[
            ("resources/n-0000a1.md", series("1w", "2026-11-01")),
            ("resources/n-0000a1/2026-12-02-n-0000a1.md", meeting("done")),
        ]);
        assert_eq!(state_of(&held), (Some(date("2026-12-02")), Some(date("2026-12-09"))), "last plus the cadence");
        let planned = store(&[
            ("resources/n-0000a1.md", series("1w", "2026-11-01")),
            ("resources/n-0000a1/2026-12-02-n-0000a1.md", meeting("done")),
            ("resources/n-0000a1/2026-12-20-n-0000a1.md", meeting("planned")),
            ("resources/n-0000a1/2026-12-12-n-0000a1.md", meeting("planned")),
        ]);
        assert_eq!(state_of(&planned), (Some(date("2026-12-02")), Some(date("2026-12-12"))), "the earliest planned");
        let month = store(&[
            ("resources/n-0000a1.md", series("1m", "2026-01-01")),
            ("resources/n-0000a1/2024-01-31-n-0000a1.md", meeting("done")),
        ]);
        assert_eq!(state_of(&month).1, Some(date("2024-02-29")), "months clamp, leap years included");
        let no_cadence = store(&[("resources/n-0000a1.md", series("", "2026-12-01"))]);
        assert_eq!(state_of(&no_cadence), (None, None));
    }

    // brain's SeriesState.test_overdue
    #[test]
    fn overdue() {
        let pages = store(&[("resources/n-0000a1.md", series("1w", "2026-12-01"))]);
        let index = RefIndex::of(&pages);
        let st = SeriesState::of(series_of(&pages), &pages, &index);
        assert!(!st.overdue(date("2026-12-10"), 2) && st.overdue(date("2026-12-11"), 2), "next 12-08 plus 2 days");
        let pages = store(&[
            ("resources/n-0000a1.md", series("1w", "2026-12-01")),
            ("resources/n-0000a1/2026-12-10-n-0000a1.md", meeting("planned")),
        ]);
        let index = RefIndex::of(&pages);
        let st = SeriesState::of(series_of(&pages), &pages, &index);
        assert!(st.overdue(date("2026-12-11"), 30), "a planned page past its date whatever the grace");
        assert_eq!(st.planned_past(date("2026-12-11")), [date("2026-12-10")]);
        assert!(!st.overdue(date("2026-12-10"), 30));
        let archived = store(&[(
            "resources/n-0000a1.md",
            series("1w", "2026-12-01").replace("status: active", "status: archived"),
        )]);
        let index = RefIndex::of(&archived);
        assert!(
            !SeriesState::of(series_of(&archived), &archived, &index).overdue(date("2027-06-01"), 0),
            "never archived"
        );
    }
}
