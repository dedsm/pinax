use pinax_views::page::{Day, Entry, Goes, Group, GroupOf, Part, Review, Stands};
use pinax_views::work::{AtRight, PageKind};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::body::{Piece, text};
use crate::known::{evidence_stands, filled, inline, is_named, sections};
use crate::marks::{Block, Mark, compared, merged, one};
use crate::page::Titled;
use crate::sheet::{Neighbour, Reading, about};
use crate::talks::as_now;

/// A row of evidence: what it says, the page it names, whom it is from or to, and when it was, or how long ago.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct EvidenceRow {
    pub id: Option<String>,
    pub said: Vec<Piece>,
    pub page: Option<Goes>,
    pub whom: Option<String>,
    pub at: Option<AtRight>,
    pub mark: Option<Mark>,
}

/// Rows of evidence of one sort.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EvidenceGroup {
    pub of: GroupOf,
    pub name: String,
    pub rows: Vec<EvidenceRow>,
}

/// When an open review is due, if it has a date, and what of it is still to be written.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct DueShown {
    pub on: Option<Day>,
    pub when: Option<String>,
    pub stands: Stands,
    pub says: String,
    pub mark: Option<Mark>,
}

/// What a review's page shows beside its text: its evidence stands under the heading `at` that place of the body, and
/// `unread` says why the promises are not in it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReviewShown {
    pub finished: bool,
    pub due: Option<DueShown>,
    pub at: Option<usize>,
    pub groups: Vec<EvidenceGroup>,
    pub unread: Option<String>,
    pub others: Vec<Neighbour>,
}

/// The lines of evidence a person's page counts, and the page that holds all that was ever saved.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Lines {
    pub rows: Vec<EvidenceRow>,
    pub all: String,
}

fn links_to(pieces: &[Piece], to: &str) -> bool {
    pieces.iter().any(|piece| match piece {
        Piece::Page { path, .. } => path == to,
        _ => links_to(piece.inner(), to),
    })
}

impl Reading<'_> {
    fn evidence_row(&self, of: GroupOf, entry: Entry) -> EvidenceRow {
        let path = entry.page.as_ref().and_then(|page| page.path.as_deref()).unwrap_or_default();
        let said = match of {
            _ if entry.said.is_empty() => Vec::new(),
            GroupOf::Saved => inline(&entry.said, self),
            GroupOf::History => about(self.linked(&entry.said), path),
            _ => self.linked(&entry.said),
        };
        let is_named = links_to(&said, path);
        let page = entry.page.filter(|_| !is_named);
        EvidenceRow { id: entry.id, said, page, whom: entry.whom, at: entry.at, mark: None }
    }

    pub(crate) fn saved(&self, entries: Vec<Entry>) -> Vec<EvidenceRow> {
        entries.into_iter().map(|entry| self.evidence_row(GroupOf::Saved, entry)).collect()
    }

    fn evidence_group(&self, group: Group) -> EvidenceGroup {
        let rows = group.entries.into_iter().map(|entry| self.evidence_row(group.of, entry)).collect();
        EvidenceGroup { of: group.of, name: group.name, rows }
    }

    pub(crate) fn reviewed(&self, of: Review, body: Vec<Piece>) -> (Vec<Piece>, ReviewShown) {
        let holds_evidence = !of.groups.is_empty() || of.unread.is_some();
        let mut held = Held::of(body);
        let has_come = of.due.as_ref().is_some_and(|due| due.has_come);
        let stands = Stands::of(held.has(Part::Assessment), held.has(Part::Outcome));
        let says = stands.said(has_come).to_owned();
        let body = held.arranged(of.is_finished, holds_evidence, of.due.is_some());
        let (on, when) = of.due.map(|due| (due.on, due.said)).unzip();
        let shown = ReviewShown {
            finished: of.is_finished,
            due: (!of.is_finished).then_some(DueShown { on, when, stands, says, mark: None }),
            at: evidence_stands(&body),
            groups: of.groups.into_iter().map(|group| self.evidence_group(group)).collect(),
            unread: of.unread,
            others: of
                .others
                .into_iter()
                .map(|other| Neighbour {
                    page: Titled::new(&other.path, &other.on),
                    kind: PageKind::Review,
                    said: Some(other.said.to_owned()),
                    mark: None,
                })
                .collect(),
        };
        (body, shown)
    }
}

impl Lines {
    pub fn new(entries: Vec<Entry>, all: String, read: Reading<'_>) -> Lines {
        Lines { rows: read.saved(entries), all }
    }
}

struct Held {
    opening: Vec<Piece>,
    parts: Vec<(Part, Vec<Piece>)>,
    others: Vec<Vec<Piece>>,
}

impl Held {
    fn of(body: Vec<Piece>) -> Held {
        let mut others = sections(body);
        let opening = others.remove(0);
        let mut parts = Vec::new();
        for part in Part::ALL {
            let is_it = |section: &Vec<Piece>| section.first().is_some_and(|head| is_named(head, part.written()));
            let at = others.iter().position(is_it);
            let holds = at.and_then(|at| filled(vec![others.remove(at)]).pop());
            parts.extend(holds.map(|mut section| (part, section.split_off(1))));
        }
        Held { opening, parts, others: filled(others) }
    }

    fn has(&self, part: Part) -> bool {
        self.parts.iter().any(|(held, _)| *held == part)
    }

    fn arranged(&mut self, is_finished: bool, holds_evidence: bool, is_dated: bool) -> Vec<Piece> {
        let mut body = std::mem::take(&mut self.opening);
        for part in Part::in_order(is_finished, self.has(Part::Assessment)) {
            let at = self.parts.iter().position(|(held, _)| *held == part);
            let holds = match at.map(|at| std::mem::take(&mut self.parts[at].1)) {
                Some(holds) => holds,
                None if part == Part::Evidence && holds_evidence => Vec::new(),
                None if is_finished => continue,
                None => vec![Piece::Yet { text: part.still_empty(is_dated).to_owned() }],
            };
            body.push(Piece::Heading { level: 2, part: None, caption: None, holds: vec![text(part.name())] });
            body.extend(holds);
        }
        body.extend(std::mem::take(&mut self.others).concat());
        body
    }
}

fn is_yet(pieces: &[Piece]) -> bool {
    matches!(pieces, [Piece::Yet { .. }])
}

pub(crate) fn rearranged(was: &[Piece], now: &[Piece]) -> Vec<Piece> {
    let mut left = sections(was.to_vec());
    let mut found = left.remove(0);
    for section in sections(now.to_vec()).into_iter().skip(1) {
        if let Some(at) = left.iter().position(|held| held.first() == section.first()) {
            found.extend(left.remove(at));
        }
    }
    found.extend(left.concat());
    let marked = compared(&found, now).into_iter().flat_map(|piece| match piece {
        Piece::Marked { mark: Mark::Gone { was }, .. } if is_yet(&was) => Vec::new(),
        Piece::Marked { holds, .. } if is_yet(&holds) => holds,
        piece => vec![piece],
    });
    marked.collect()
}

impl ReviewShown {
    pub(crate) fn among_what_is_around(self, now: Option<&ReviewShown>) -> ReviewShown {
        match now {
            Some(now) => ReviewShown { finished: self.finished, due: self.due, ..now.clone() },
            None => self,
        }
    }

    pub(crate) fn nothing() -> ReviewShown {
        ReviewShown { finished: false, due: None, at: None, groups: Vec::new(), unread: None, others: Vec::new() }
    }

    pub(crate) fn told(&self, was: &ReviewShown, stood: &ReviewShown) -> ReviewShown {
        let rows = |of: &ReviewShown, group: GroupOf| {
            of.groups.iter().find(|held| held.of == group).map(|held| held.rows.clone()).unwrap_or_default()
        };
        let group = |held: &EvidenceGroup| EvidenceGroup {
            rows: merged(&rows(was, held.of), &rows(stood, held.of), &rows(self, held.of)),
            ..held.clone()
        };
        let left = was.groups.iter().filter(|held| self.groups.iter().all(|kept| kept.of != held.of));
        let groups = self.groups.iter().chain(left).map(group).filter(|held| !held.rows.is_empty());
        ReviewShown {
            due: crate::page::told(was.due.clone(), &stood.due, &self.due),
            groups: groups.collect(),
            unread: crate::page::told(was.unread.clone(), &stood.unread, &self.unread),
            others: merged(&was.others, &stood.others, &self.others),
            ..self.clone()
        }
    }

    pub(crate) fn since(&self, was: Option<&ReviewShown>, body: &[Piece]) -> ReviewShown {
        let nothing = ReviewShown::nothing();
        let was = was.unwrap_or(&nothing);
        ReviewShown {
            finished: self.finished,
            due: self.due.as_ref().and_then(|due| due.since(was.due.as_ref())),
            at: evidence_stands(body),
            groups: groups(&was.groups, &self.groups, was.unread.is_none() && self.unread.is_none()),
            unread: self.unread.clone(),
            others: compared(&was.others, &self.others),
        }
    }
}

fn is_by_age(of: GroupOf) -> bool {
    matches!(of, GroupOf::Late | GroupOf::Theirs | GroupOf::Yours)
}

fn groups(was: &[EvidenceGroup], now: &[EvidenceGroup], both_read: bool) -> Vec<EvidenceGroup> {
    let is_compared = |of: GroupOf| both_read || !of.is_of_promises();
    let rows = |groups: &[EvidenceGroup], of: GroupOf| {
        groups.iter().find(|group| group.of == of).map(|group| group.rows.clone()).unwrap_or_default()
    };
    let left = was.iter().filter(|group| is_compared(group.of) && now.iter().all(|kept| kept.of != group.of));
    let mut shown: Vec<&EvidenceGroup> = now.iter().chain(left).collect();
    shown.sort_by_key(|group| group.of);
    let marked = shown.into_iter().map(|group| {
        if !is_compared(group.of) {
            return group.clone();
        }
        let (mut old, new) = (rows(was, group.of), rows(now, group.of));
        if is_by_age(group.of) {
            as_now(&mut old, &new, |old, new| old.at.clone_from(&new.at));
        }
        EvidenceGroup { rows: compared(&old, &new), ..group.clone() }
    });
    marked.collect()
}

impl DueShown {
    fn date(&self) -> Option<&str> {
        self.on.as_ref().map(|day| day.on.as_str())
    }

    fn since(&self, was: Option<&DueShown>) -> Option<DueShown> {
        let mut was = was.cloned();
        if let Some(was) = was.as_mut().filter(|was| was.date() == self.date()) {
            was.on.clone_from(&self.on);
            was.when.clone_from(&self.when);
            if was.stands == self.stands {
                was.says.clone_from(&self.says);
            }
        }
        one(was.as_ref(), Some(self))
    }

    fn whole(&self) -> Vec<Piece> {
        let said = self.when.iter().chain(std::iter::once(&self.says));
        said.map(|said| Piece::Paragraph { holds: vec![text(said.as_str())] }).collect()
    }
}

impl Block for DueShown {
    fn kin(&self, _: &DueShown) -> bool {
        true
    }

    fn words(&self) -> String {
        self.says.clone()
    }

    fn changed(self, was: &DueShown) -> DueShown {
        DueShown { mark: Some(Mark::Changed { was: was.whole() }), ..self }
    }

    fn added(self) -> DueShown {
        DueShown { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> DueShown {
        DueShown { mark: Some(Mark::Gone { was: self.whole() }), ..self }
    }
}

impl EvidenceRow {
    fn whole(&self) -> Vec<Piece> {
        let page = self.page.as_ref().map(|page| match &page.path {
            Some(path) => Piece::Page { path: path.clone(), text: page.said.clone() },
            None => text(page.said.as_str()),
        });
        let said = Some(self.said.clone()).filter(|said| !said.is_empty());
        let rest = self.whom.iter().chain(self.at.as_ref().map(|at| &at.said));
        let rest = rest.map(|said| Piece::Paragraph { holds: vec![text(said.as_str())] });
        said.into_iter()
            .chain(page.map(|page| vec![page]))
            .map(|holds| Piece::Paragraph { holds })
            .chain(rest)
            .collect()
    }
}

impl Block for EvidenceRow {
    fn kin(&self, other: &EvidenceRow) -> bool {
        self.id.is_some() && self.id == other.id
    }

    fn words(&self) -> String {
        self.id.clone().unwrap_or_default()
    }

    fn changed(self, was: &EvidenceRow) -> EvidenceRow {
        EvidenceRow { mark: Some(Mark::Changed { was: was.whole() }), ..self }
    }

    fn added(self) -> EvidenceRow {
        EvidenceRow { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> EvidenceRow {
        EvidenceRow { mark: Some(Mark::Gone { was: self.whole() }), ..self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn due(on: &str, stands: Stands, has_come: bool) -> DueShown {
        DueShown {
            on: Some(Day { on: on.to_owned(), said: format!("{on}, {has_come}") }),
            when: Some(format!("Due {on}, {has_come}")),
            stands,
            says: stands.said(has_come).to_owned(),
            mark: None,
        }
    }

    #[test]
    fn a_day_going_by_marks_nothing_in_the_band_and_what_is_written_or_another_date_does() {
        let was = due("2026-12-09", Stands::Assessed, false);
        let is_marked = |now: DueShown| now.since(Some(&was)).is_some_and(|due| due.mark.is_some());
        assert!(!is_marked(due("2026-12-09", Stands::Assessed, true)));
        assert!(is_marked(due("2026-12-09", Stands::Written, false)));
        assert!(is_marked(due("2026-12-10", Stands::Assessed, false)));
    }
}
