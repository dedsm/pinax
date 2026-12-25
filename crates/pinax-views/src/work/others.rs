use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::date::{Cadence, Date};
use pinax_kernel::relpath::RelPath;
use pinax_meetings::meet::title;
use pinax_meetings::state::{Meeting, is_series, meeting_of, open_topics, people_of};
use pinax_pages::page::Page;
use pinax_pages::query::is_finished;
use pinax_pages::resolve::RefIndex;

use super::{AtRight, ListName, ListRow, Node, PageKind, Presses, Work, placed, row, said_of};
use crate::words::{capital, dated, days_to};

type Groups = Vec<(&'static str, Vec<ListRow>)>;

fn by_name(rows: &mut [ListRow]) {
    rows.sort_by_cached_key(|row| (row.title.to_lowercase(), row.path.clone()));
}

pub(crate) fn topics(meeting: &Meeting<'_>) -> String {
    let open = open_topics([meeting]);
    let carried = open.iter().filter(|topic| topic.carried).count();
    let said = match open.len() {
        0 => return "Nothing to talk about yet".to_owned(),
        1 => "1 topic".to_owned(),
        n => format!("{n} topics"),
    };
    if carried == 0 { said } else { format!("{said}, {carried} carried over from last time") }
}

pub(crate) fn pressing(date: Date, today: Date) -> Option<AtRight> {
    match date.days_since(today) {
        0 => Some(AtRight { said: "Today".to_owned(), presses: Presses::Soon }),
        days if days < 0 => Some(AtRight { said: days_to(days), presses: Presses::Late }),
        _ => None,
    }
}

pub(crate) fn how_often(series: &Page) -> Option<String> {
    let cadence: Cadence = series.text("cadence")?.parse().ok()?;
    Some(capital(&cadence.worded()))
}

pub(crate) fn next_on(date: Date, today: Date) -> String {
    if date == today { "Next today".to_owned() } else { format!("Next {}", dated(date, Some(today.year()))) }
}

impl Work<'_> {
    fn row_of(&self, node: &Node, kind: PageKind, line: Option<String>, at: Option<AtRight>) -> ListRow {
        row(&node.0, &placed(self.today, &node.0, &node.1), kind, line, at)
    }

    fn coming<'a>(&'a self, index: &RefIndex<'a>) -> Vec<(Meeting<'a>, &'a Node)> {
        let meetings = self.nodes.iter().filter(|node| ListName::of(node, index) == Some(ListName::Meetings));
        meetings.filter_map(|node| meeting_of(node, index)).filter(|(meeting, _)| meeting.planned()).collect()
    }

    fn regular<'a>(&'a self, index: &'a RefIndex<'a>) -> impl Iterator<Item = &'a Node> {
        let meetings = self.nodes.iter().filter(|node| ListName::of(node, index) == Some(ListName::Meetings));
        meetings.filter(|(_, page)| is_series(page) && !is_finished(page))
    }

    fn split(
        &self,
        list: ListName,
        first: impl Fn(&Node) -> bool,
        said: impl Fn(&Node) -> ListRow,
    ) -> [Vec<ListRow>; 2] {
        let index = RefIndex::of(&self.nodes);
        let open = self.nodes.iter().filter(|node| !is_finished(&node.1) && ListName::of(node, &index) == Some(list));
        let (first, rest): (Vec<&Node>, Vec<&Node>) = open.partition(|node| first(node));
        [first, rest].map(|nodes| {
            let mut rows: Vec<ListRow> = nodes.into_iter().map(&said).collect();
            by_name(&mut rows);
            rows
        })
    }

    pub(super) fn people(&self) -> Groups {
        let index = RefIndex::of(&self.nodes);
        let mut next: BTreeMap<&RelPath, Date> = BTreeMap::new();
        for (meeting, (_, series)) in self.coming(&index).into_iter().filter(|(meeting, _)| meeting.date >= self.today)
        {
            for (person, _) in people_of(series, &index) {
                next.entry(person).and_modify(|date| *date = meeting.date.min(*date)).or_insert(meeting.date);
            }
        }
        let met: BTreeSet<&RelPath> =
            self.regular(&index).flat_map(|(_, page)| people_of(page, &index)).map(|(person, _)| person).collect();
        let [regularly, others] = self.split(
            ListName::People,
            |(path, _)| met.contains(path),
            |node| {
                let at = next.get(&node.0).map(|&date| {
                    let said = next_on(date, self.today);
                    if date == self.today { AtRight { said, presses: Presses::Soon } } else { AtRight::plain(said) }
                });
                self.row_of(node, PageKind::Person, said_of(&node.1, "summary"), at)
            },
        );
        vec![("You meet regularly", regularly), ("Everyone else", others)]
    }

    pub(super) fn meetings(&self) -> Groups {
        let index = RefIndex::of(&self.nodes);
        let mut coming = self.coming(&index);
        coming.sort_by_cached_key(|(meeting, (path, series))| {
            (meeting.date, title(path, series).to_lowercase(), meeting.path.clone())
        });
        let coming = coming.iter().map(|(meeting, (path, series))| ListRow {
            title: title(path, series).to_owned(),
            path: meeting.path.to_string(),
            kind: PageKind::Meeting,
            blocked: None,
            line: Some(topics(meeting)),
            at: Some(self.on(meeting.date)),
            change: None,
        });
        let mut regular: Vec<ListRow> =
            self.regular(&index).map(|node| self.row_of(node, PageKind::Meeting, how_often(&node.1), None)).collect();
        by_name(&mut regular);
        vec![("Coming", coming.collect()), ("Regular meetings", regular)]
    }

    fn on(&self, date: Date) -> AtRight {
        pressing(date, self.today).unwrap_or_else(|| AtRight::plain(dated(date, Some(self.today.year()))))
    }

    pub(super) fn other(&self) -> Groups {
        let index = RefIndex::of(&self.nodes);
        let is_organisation = |node: &Node| PageKind::of(node, &index) == PageKind::Organisation;
        let [organisations, reference] = self.split(ListName::Other, is_organisation, |node| {
            self.row_of(node, PageKind::of(node, &index), said_of(&node.1, "summary"), None)
        });
        vec![("Organisations", organisations), ("Reference", reference)]
    }
}
