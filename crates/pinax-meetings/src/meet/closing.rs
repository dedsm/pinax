use pinax_kernel::date::{Cadence, Date};
use pinax_kernel::refusal::Refusal;
use pinax_kernel::relpath::RelPath;

use super::change::Edit;
use super::{World, plan};
use crate::state::{Meeting, Node, OpenTopic, SeriesState, is_active, open_topics};
use crate::topics::topics_of;

#[derive(Clone, Copy, Debug)]
pub enum Next<'s, 'a> {
    Planned(&'s Meeting<'a>),
    Chosen(Option<Date>),
    Over,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotNext {
    Planned(Date),
    Over,
    TooEarly,
    HasAPage(Date),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NextPage {
    New(RelPath, String),
    There(Edit),
}

pub fn first_day(today: Date) -> Date {
    today.add_days(1).unwrap_or(today)
}

fn not_free(on: Date, series: &SeriesState<'_>, today: Date) -> Option<NotNext> {
    if on < first_day(today) {
        return Some(NotNext::TooEarly);
    }
    series.meetings.iter().any(|meeting| meeting.date == on).then_some(NotNext::HasAPage(on))
}

fn first_free(series: &SeriesState<'_>, closed: Date, today: Date) -> Option<Date> {
    let every: Cadence = series.page.text("cadence")?.parse().ok()?;
    let last = series.last.map_or(closed, |last| last.max(closed));
    let mut dates = (1..).map_while(|k| last.add_cadence(every.times(k)?));
    dates.find(|on| not_free(*on, series, today).is_none())
}

impl<'s, 'a> Next<'s, 'a> {
    pub fn after(closed: &Meeting<'_>, series: &'s SeriesState<'a>, today: Date) -> Next<'s, 'a> {
        if !is_active(series.page) {
            return Next::Over;
        }
        let planned = series.planned().find(|other| other.date > closed.date);
        planned.map_or_else(|| Next::Chosen(first_free(series, closed.date, today)), Next::Planned)
    }

    pub fn is_not(&self, asked: Option<Date>, series: &SeriesState<'_>, today: Date) -> Option<NotNext> {
        match (self, asked) {
            (Next::Planned(next), asked) => (asked != Some(next.date)).then_some(NotNext::Planned(next.date)),
            (Next::Over, Some(_)) => Some(NotNext::Over),
            (Next::Chosen(_), Some(on)) => not_free(on, series, today),
            (Next::Chosen(_) | Next::Over, None) => None,
        }
    }

    pub fn comes_along(&self, closed: &Meeting<'_>, series: &SeriesState<'_>) -> Vec<OpenTopic> {
        let there = match self {
            Next::Planned(next) => Some(next),
            Next::Chosen(_) | Next::Over => None,
        };
        let held = series.meetings.iter().filter(|other| other.held() || other.path == closed.path);
        let open = open_topics(held.filter(|other| there.is_none_or(|next| other.date < next.date)));
        let talked = there.map(|next| topics_of(next.page.body(), &next.date.to_string())).unwrap_or_default();
        let is_over = |id: &str| talked.iter().any(|topic| topic.id == id && (topic.ticked || topic.struck));
        open.into_iter().filter(|topic| !is_over(&topic.id)).collect()
    }
}

impl World<'_> {
    pub fn next_page(&self, series: &Node, on: Date) -> Result<Option<NextPage>, Refusal> {
        let state = SeriesState::of(series, self.pages, self.index);
        if state.meetings.iter().all(|meeting| meeting.date != on) {
            let made = plan(self, series, Some(&on.to_string()), None)?.write;
            return Ok(made.map(|(path, text)| NextPage::New(path, text)));
        }
        let topics = open_topics(state.held().filter(|held| held.date < on));
        let region = self.promises_region(&state);
        Ok(Some(NextPage::There(Edit::Carried { topics, region, on, today: self.today })))
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;
    use pinax_pages::resolve::{RefIndex, store_pages};

    use super::*;

    const SERIES: &str = "resources/n-0000a1.md";

    fn day(day: &str) -> Date {
        day.parse().expect("a date")
    }

    fn next(cadence: &str, held: &[(&str, &str)], closed: &str, today: &str) -> Option<Date> {
        let series = format!("---\nstatus: active\ntags: [series]\ncadence: {cadence}\n---\n");
        let of = |(on, status): &(&str, &str)| {
            let text = format!("---\nstatus: {status}\nparent: \"[[n-0000a1]]\"\n---\n");
            (format!("resources/n-0000a1/{on}-n-0000a1.md"), text)
        };
        let all = held.iter().map(of).chain([of(&(closed, "planned")), (SERIES.to_owned(), series)]);
        let all: Vec<(RelPath, String)> =
            all.map(|(path, text)| (RelPath::new(&path).expect("a path"), text)).collect();
        let listed: Vec<RelPath> = all.iter().map(|(path, _)| path.clone()).collect();
        let store = all.into_iter().fold(MemoryStore::new(), |store, (path, text)| store.with(path, text));
        let pages = store_pages(&listed, &store);
        let index = RefIndex::of(&pages);
        let series = pages.iter().find(|(path, _)| path.as_str() == SERIES).expect("the series");
        let state = SeriesState::of(series, &pages, &index);
        let closed = state.meetings.iter().find(|meeting| meeting.date == day(closed)).expect("the meeting");
        match Next::after(closed, &state, day(today)) {
            Next::Chosen(on) => on,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_next_is_counted_from_the_last_one_held_this_one_among_them() {
        assert_eq!(next("1w", &[], "2026-12-01", "2026-12-24"), Some(day("2026-12-29")));
        assert_eq!(next("1w", &[("2026-12-04", "done")], "2026-12-01", "2026-12-09"), Some(day("2026-12-11")));
        assert_eq!(
            next("1m", &[], "2026-10-31", "2026-11-30"),
            Some(day("2026-12-31")),
            "a short month moves no other"
        );
        assert_eq!(next("1w", &[("2026-12-16", "archived")], "2026-12-09", "2026-12-09"), Some(day("2026-12-23")));
        assert_eq!(next("", &[], "2026-12-09", "2026-12-09"), None);
    }
}
