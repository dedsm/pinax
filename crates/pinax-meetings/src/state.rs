use std::collections::{BTreeMap, BTreeSet};

use pinax_config::resolved::Resolved;
use pinax_kernel::date::{Cadence, Date};
use pinax_kernel::relpath::RelPath;
use pinax_links::inherit::{PerPage, resolve};
use pinax_pages::page::{Page, ref_values};
use pinax_pages::resolve::{RefIndex, ref_target};
use pinax_pages::schema::ShapeTag;

use crate::sensitive::meeting_date;
use crate::topics::{Topic, Written, decided, topics_of};

pub type Node = (RelPath, Page);

#[derive(Clone, Copy, Debug)]
pub struct Meeting<'a> {
    pub date: Date,
    pub path: &'a RelPath,
    pub page: &'a Page,
}

impl Meeting<'_> {
    pub fn held(&self) -> bool {
        self.page.text("status") == Some("done")
    }

    pub fn planned(&self) -> bool {
        !matches!(self.page.text("status"), Some("done" | "archived"))
    }

    pub fn talked_about(&self) -> Vec<String> {
        let topics = topics_of(self.page.body(), &self.date.to_string());
        topics.into_iter().filter(|topic| !topic.struck).map(|topic| topic.text).collect()
    }

    pub fn decided(&self) -> String {
        decided(self.page.body())
    }

    pub fn written(&self) -> Written {
        Written::of(self.page.body(), &self.date.to_string())
    }
}

pub fn is_under_a_series(page: &Page, index: &RefIndex<'_>) -> bool {
    index.parent_of(page).is_some_and(|(_, parent)| is_series(parent))
}

pub fn meeting_of<'a>((path, page): &'a Node, index: &RefIndex<'a>) -> Option<(Meeting<'a>, &'a Node)> {
    let series = index.parent_of(page).filter(|(at, parent)| at != path && is_series(parent))?;
    Some((Meeting { date: meeting_date(path)?, path, page }, series))
}

pub fn people_of<'a>(series: &Page, index: &RefIndex<'a>) -> Vec<&'a Node> {
    ref_values(series.get("with")).into_iter().filter_map(|named| index.resolve(named)).collect()
}

pub fn with_how_many(series: &Page) -> usize {
    ref_values(series.get("with")).into_iter().map(ref_target).collect::<BTreeSet<_>>().len()
}

#[derive(Clone, Debug)]
pub struct SeriesState<'a> {
    pub path: &'a RelPath,
    pub page: &'a Page,
    pub meetings: Vec<Meeting<'a>>,
    pub people: Vec<&'a Node>,
    pub last: Option<Date>,
    pub next: Option<Date>,
}

pub fn meeting_id(series: &RelPath, date: Date) -> String {
    format!("{series}@{date}")
}

pub fn is_series(page: &Page) -> bool {
    ShapeTag::Series.on(page)
}

pub fn is_active(page: &Page) -> bool {
    page.text("status") == Some("active")
}

impl<'a> SeriesState<'a> {
    pub fn of(series: &'a Node, pages: &'a [Node], index: &RefIndex<'a>) -> SeriesState<'a> {
        let (path, page) = series;
        let mut meetings: Vec<Meeting<'a>> = pages
            .iter()
            .filter_map(|node| meeting_of(node, index))
            .filter(|(_, (of, _))| of == path)
            .map(|(meeting, _)| meeting)
            .collect();
        meetings.sort_by(|a, b| (a.date, a.path).cmp(&(b.date, b.path)));
        let people = people_of(page, index);
        let last = meetings.iter().rev().find(|m| m.held()).map(|m| m.date);
        let planned = meetings.iter().find(|m| m.planned()).map(|m| m.date);
        let next = planned.or_else(|| {
            let cadence: Cadence = page.text("cadence")?.parse().ok()?;
            let base = last.or_else(|| page.text("created")?.parse().ok())?;
            base.add_cadence(cadence)
        });
        SeriesState { path, page, meetings, people, last, next }
    }

    pub fn is_with(&self, person: &RelPath) -> bool {
        self.people.iter().any(|(path, _)| path == person)
    }

    pub fn is_with_only(&self, person: &RelPath) -> bool {
        with_how_many(self.page) == 1 && self.is_with(person)
    }

    pub fn held(&self) -> impl Iterator<Item = &Meeting<'a>> {
        self.meetings.iter().filter(|m| m.held())
    }

    pub fn planned(&self) -> impl Iterator<Item = &Meeting<'a>> {
        self.meetings.iter().filter(|m| m.planned())
    }

    pub fn planned_past(&self, today: Date) -> Vec<Date> {
        self.planned().map(|m| m.date).filter(|d| *d < today).collect()
    }

    pub fn overdue(&self, today: Date, grace: i64) -> bool {
        let late = self.next.and_then(|n| n.add_days(grace)).is_some_and(|d| d < today);
        is_active(self.page) && (late || !self.planned_past(today).is_empty())
    }

    pub fn next_planned(&self) -> Option<&Meeting<'a>> {
        self.planned().find(|m| Some(m.date) == self.next)
    }

    pub fn next_without_a_page(&self, today: Date) -> Option<Date> {
        if !is_active(self.page) || self.planned().next().is_some() {
            return None;
        }
        let on = self.next?.max(today);
        self.meetings.iter().all(|meeting| meeting.date != on).then_some(on)
    }

    pub fn people_stems(&self) -> Vec<String> {
        let mut stems: Vec<String> =
            self.people.iter().map(|(p, _)| pinax_pages::page::stem(p.as_str()).to_owned()).collect();
        stems.sort();
        stems
    }
}

pub fn grace(series: &Node, config: &Resolved, index: &RefIndex<'_>) -> i64 {
    resolve(series, PerPage::GraceDays, config, index).value().as_int().unwrap_or(0)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenTopic {
    pub id: String,
    pub text: String,
    pub carried: bool,
}

pub fn open_topics<'m>(held: impl IntoIterator<Item = &'m Meeting<'m>>) -> Vec<OpenTopic> {
    let mut fold = OpenFold::default();
    for meeting in held {
        fold.add(topics_of(meeting.page.body(), &meeting.date.to_string()));
    }
    fold.open()
}

#[derive(Clone, Debug, Default)]
pub struct OpenFold {
    order: Vec<String>,
    state: BTreeMap<String, (bool, String, bool)>,
}

impl OpenFold {
    pub fn add(&mut self, topics: Vec<Topic>) {
        for t in topics {
            if !self.state.contains_key(&t.id) {
                self.order.push(t.id.clone());
            }
            self.state.insert(t.id, (!(t.ticked || t.struck), t.text, t.carried));
        }
    }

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
