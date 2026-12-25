use std::cmp::Reverse;

use pinax_kernel::date::Date;
use pinax_meetings::cycles::{Cycle, due_of};
use pinax_meetings::evidence::{Subject, subject_key};
use pinax_meetings::meet::title;
use pinax_meetings::perf::{Window, finished, is_review, window};
use pinax_pages::page::stem;
use pinax_pages::resolve::RefIndex;

use super::{AtRight, Groups, ListRow, Node, PageKind, Presses, Work};
use crate::words::{counted, days_to, near};

pub(crate) const SOON_DAYS: i64 = 7;

const YOURS: &str = "Your review";

pub(crate) fn review_of(person: &str) -> String {
    format!("Review of {person}")
}

pub(crate) fn review_title((_, page): &Node, index: &RefIndex<'_>) -> String {
    match subject_key(page, index) {
        Subject::Me => YOURS.to_owned(),
        Subject::Person(named) => {
            review_of(index.resolve(&named).map_or(stem(&named), |(at, person)| title(at, person)))
        }
    }
}

pub(crate) fn cycle_title(cycle: &Cycle<'_>) -> String {
    cycle.person.map_or_else(|| YOURS.to_owned(), |(path, page)| review_of(title(path, page)))
}

pub(crate) fn covers(window: &Window, said: impl Fn(Date) -> String) -> String {
    let first = if window.exclusive { window.from.add_days(1) } else { None };
    format!("Covers {} to {}", said(first.unwrap_or(window.from)), said(window.to))
}

pub(crate) fn covered(node: &Node, nodes: &[Node], index: &RefIndex<'_>, today: Date) -> Option<String> {
    let window = window(node, nodes, index, &subject_key(&node.1, index), due_of(&node.1)?);
    Some(covers(&window, |date| near(date, today)))
}

pub(crate) fn within_a_week(days: i64) -> Option<AtRight> {
    let presses = if days < 0 { Presses::Late } else { Presses::Soon };
    let said = match days {
        ..0 => days_to(days),
        0 => "Today".to_owned(),
        1 => "Due tomorrow".to_owned(),
        2..=SOON_DAYS => format!("Due in {}", counted(days)),
        _ => return None,
    };
    Some(AtRight { said, presses })
}

pub(super) fn is_open(node: &Node) -> bool {
    is_review(&node.1) && !finished(&node.1)
}

impl Work<'_> {
    fn review(&self, node: &Node, index: &RefIndex<'_>, at: impl Fn(Date) -> AtRight) -> (Option<Date>, ListRow) {
        let due = due_of(&node.1);
        let row = ListRow {
            title: review_title(node, index),
            path: Some(node.0.to_string()),
            kind: PageKind::Review,
            blocked: None,
            line: covered(node, &self.nodes, index, self.today),
            at: due.map(at),
            change: None,
        };
        (due, row)
    }

    pub(super) fn reviews(&self, cycles: &[Cycle<'_>]) -> Groups {
        let index = RefIndex::of(&self.nodes);
        let ahead = |due: Date| {
            within_a_week(due.days_since(self.today))
                .unwrap_or_else(|| AtRight::plain(format!("Due {}", near(due, self.today))))
        };
        let open = self.nodes.iter().filter(|node| is_open(node)).map(|node| self.review(node, &index, ahead));
        let missing = cycles.iter().filter(|cycle| cycle.missing).map(|cycle| {
            let row = ListRow {
                title: cycle_title(cycle),
                path: cycle.person.map(|(path, _)| path.to_string()),
                kind: PageKind::Review,
                blocked: None,
                line: Some("No page yet".to_owned()),
                at: Some(ahead(cycle.date)),
                change: None,
            };
            (Some(cycle.date), row)
        });
        let mut coming: Vec<_> = open.chain(missing).collect();
        coming.sort_by_cached_key(|(due, row)| (due.is_none(), *due, row.title.to_lowercase(), row.path.clone()));
        let past = self.nodes.iter().filter(|(_, page)| is_review(page) && finished(page));
        let mut past: Vec<_> =
            past.map(|node| self.review(node, &index, |due| AtRight::plain(near(due, self.today)))).collect();
        past.sort_by_cached_key(|(due, row)| (Reverse(*due), row.title.to_lowercase(), row.path.clone()));
        let rows = |rows: Vec<(Option<Date>, ListRow)>| rows.into_iter().map(|(_, row)| row).collect();
        vec![("Coming", rows(coming)), ("Past", rows(past))]
    }
}
