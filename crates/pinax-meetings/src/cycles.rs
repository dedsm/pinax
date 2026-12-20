//! Review cycles (brain.py 6134–6212, `_next_cycle_date` and `_review_cycles`): the cycle you declare (`reviews.cycle`
//! and `reviews.anchor` in pinax.toml) and each person's (`review_cycle` and `review_anchor` on their page), and where
//! each stands: the next review date, whether a review of the subject already covers it, and whether it is missing.
//!
//! The next date is the first of `anchor`, `anchor + 1 cycle`, `anchor + 2 cycles`… not before today, each counted
//! from the anchor and never from the date before, so a month clamped to a short month does not drag the later dates
//! down (anchor 2026-01-31, cycle `1m`, on 2026-03-01: 2026-03-31, never 2026-03-28). A review covers a date when its
//! `due` is within half a cycle of it, whatever its status; the review is missing when no review covers it and the date
//! is within `reviews.lead_days`. A cycle that is not one (a zero count, a unit that is none) is declared nowhere:
//! `check` and `config --check` report it, and a reader skips it, so no reader waits on a date that never moves.

use pinax_config::resolved::Resolved;
use pinax_kernel::date::{Cadence, Date};
use pinax_pages::page::Page;
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::ShapeTag;

use crate::evidence::{Subject, subject_key};
use crate::state::Node;

/// The key of the cycle you declare.
const CYCLE: &str = "reviews.cycle";
/// The key of the date it counts from.
const ANCHOR: &str = "reviews.anchor";
/// The key of the days before a review it is missing.
pub(crate) const LEAD_DAYS: &str = "reviews.lead_days";

/// The smallest `anchor + k·cycle` (k from 0) that is not before `today`. None when a candidate is past the
/// calendar's end, or does not move past the one before it (no cycle does, with a count of at least 1).
pub fn next_date(anchor: Date, cycle: Cadence, today: Date) -> Option<Date> {
    let mut previous = None;
    for k in 0u32.. {
        let candidate = if k == 0 { anchor } else { anchor.add_cadence(cycle.times(k)?)? };
        if candidate >= today {
            return Some(candidate);
        }
        if previous.is_some_and(|p| candidate <= p) {
            return None;
        }
        previous = Some(candidate);
    }
    None
}

/// A page's `due`, when it is a real date.
pub fn due_of(page: &Page) -> Option<Date> {
    page.text("due")?.parse().ok()
}

/// One declared cycle and where it stands.
#[derive(Clone, Debug)]
pub struct Cycle<'a> {
    /// Whose it is: you, or the person page's path.
    pub subject: Subject,
    /// The person page, none for yours.
    pub person: Option<&'a Node>,
    /// The cycle as written.
    pub cycle: String,
    /// The next review date.
    pub date: Date,
    /// The days until it.
    pub days: i64,
    /// Whether a review of the subject has its `due` within half a cycle of it.
    pub covered: bool,
    /// Whether it is inside `reviews.lead_days` and not covered.
    pub missing: bool,
}

/// The review cycles declared among `pages` (the store's pages with frontmatter, `index` resolving their references)
/// and in `config`, and where each stands on `today`: yours first, then each person's in the pages' order.
pub fn cycles<'a>(pages: &'a [Node], index: &RefIndex<'a>, config: &Resolved, today: Date) -> Vec<Cycle<'a>> {
    let mut declared: Vec<(Subject, Option<&Node>, String, Date)> = Vec::new();
    let own = config.value(CYCLE).as_str().unwrap_or_default();
    if let (false, Some(anchor)) = (own.is_empty(), config.value(ANCHOR).as_date()) {
        declared.push((Subject::Me, None, own.to_owned(), anchor));
    }
    for node in pages {
        let (path, page) = node;
        let anchor = page.text("review_anchor").and_then(|a| a.parse::<Date>().ok());
        if let (true, Some(cycle), Some(anchor)) = (ShapeTag::Person.on(page), page.text("review_cycle"), anchor)
            && cycle.parse::<Cadence>().is_ok()
        {
            declared.push((Subject::Person(path.to_string()), Some(node), cycle.to_owned(), anchor));
        }
    }
    let lead = config.value(LEAD_DAYS).as_int().unwrap_or(0);
    let mut out = Vec::new();
    for (subject, person, cycle, anchor) in declared {
        let Ok(every) = cycle.parse::<Cadence>() else { continue };
        let Some(date) = next_date(anchor, every, today) else { continue };
        let Some(span) = date.add_cadence(every).map(|after| after.days_since(date)) else { continue };
        let covered = pages
            .iter()
            .filter(|(_, p)| ShapeTag::PerfReview.on(p) && subject_key(p, index) == subject)
            .filter_map(|(_, p)| due_of(p))
            // within half a cycle: twice the distance within the whole cycle's days
            .any(|due| 2 * due.days_since(date).abs() <= span);
        let days = date.days_since(today);
        out.push(Cycle { subject, person, cycle, date, days, covered, missing: days <= lead && !covered });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(text: &str) -> Date {
        text.parse().expect("a date")
    }

    fn next(anchor: &str, cycle: &str, today: &str) -> Option<Date> {
        next_date(date(anchor), cycle.parse().expect("a cycle"), date(today))
    }

    #[test]
    fn the_next_date_is_the_first_candidate_not_before_today() {
        assert_eq!(next("2026-01-05", "6m", "2026-12-09"), Some(date("2027-01-05")));
        assert_eq!(next("2026-01-05", "6m", "2027-01-05"), Some(date("2027-01-05")), "today counts");
        assert_eq!(next("2026-01-05", "6m", "2026-01-01"), Some(date("2026-01-05")), "before the anchor: the anchor");
        assert_eq!(next("2026-12-07", "2w", "2026-12-09"), Some(date("2026-12-21")));
        assert_eq!(next("2026-01-31", "1m", "2026-03-01"), Some(date("2026-03-31")), "from the anchor, not iterated");
    }

    #[test]
    fn a_candidate_past_the_calendar_is_no_date() {
        assert_eq!(next("9999-01-01", "1m", "9999-12-31"), None);
    }
}
