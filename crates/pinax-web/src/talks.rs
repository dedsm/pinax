use std::collections::BTreeSet;

use pinax_views::change::Settles;
use pinax_views::page::{Coming, Day, FactOf, Met, Owing, Past, Regular, Unplanned};
use pinax_views::work::AtRight;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::body::{Piece, text};
use crate::known::{decisions, inline};
use crate::marks::{Block, Mark, compared, merged, one};
use crate::meetings::{MeetingUnplanned, TopicBox};
use crate::page::{Titled, told};
use crate::sheet::{FactShown, Reading, each, paragraphs};

const TOPICS: usize = 4;

/// The meeting to come: when, whose when that is not plain, the first of what is to be talked about, and where another
/// topic goes when one is added here.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct MeetingToCome {
    pub label: String,
    pub at: Option<AtRight>,
    pub day: Day,
    pub path: String,
    pub of: Option<String>,
    pub topics: Vec<Vec<Piece>>,
    pub more: usize,
    pub adds: Option<TopicBox>,
    pub mark: Option<Mark>,
}

/// What stands on the page of a person or of a regular meeting, `at` a place among its sections.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Talking {
    pub at: usize,
    pub between: Vec<Side>,
    pub talks: Option<TalksShown>,
    pub groups: Vec<RegularShown>,
}

/// What one of two people owes the other.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Side {
    pub name: String,
    pub promises: Vec<PromiseShown>,
}

/// An open task one owes the other, and how long it has been.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct PromiseShown {
    pub id: String,
    pub said: String,
    pub since: Option<AtRight>,
    pub settles: Option<Settles>,
    pub mark: Option<Mark>,
}

/// The meetings held that are shown, of all that were, and the regular meetings they are of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TalksShown {
    pub name: String,
    pub often: Option<FactShown>,
    pub rows: Vec<HeldRow>,
    pub held: usize,
    pub regular: Vec<RegularShown>,
}

/// A meeting held: its day, what was decided and what was talked about.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct HeldRow {
    pub day: Day,
    pub path: String,
    pub decisions: Vec<Vec<Piece>>,
    pub topics: Vec<Vec<Piece>>,
    pub mark: Option<Mark>,
}

/// A regular meeting, and what is said of how many were held.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct RegularShown {
    pub page: Titled,
    pub held: Option<String>,
    pub mark: Option<Mark>,
}

impl TalksShown {
    fn nothing() -> TalksShown {
        TalksShown { name: String::new(), often: None, rows: Vec::new(), held: 0, regular: Vec::new() }
    }
}

impl Talking {
    pub(crate) fn told(&self, was: &Talking, stood: &Talking) -> Talking {
        let side = |side: &Side| {
            let promises = |of: &Talking| owed(&of.between, &side.name);
            Side { name: side.name.clone(), promises: merged(&promises(was), &promises(stood), &promises(self)) }
        };
        let left = was.between.iter().filter(|side| self.between.iter().all(|kept| kept.name != side.name));
        let between = self.between.iter().chain(left).map(side);
        let of_the_talks = |now: &TalksShown, was: &TalksShown, stood: &TalksShown| TalksShown {
            often: told(was.often.clone(), &stood.often, &now.often),
            rows: merged(&was.rows, &stood.rows, &now.rows),
            regular: merged(&was.regular, &stood.regular, &now.regular),
            ..now.clone()
        };
        let nothing = TalksShown::nothing();
        let talks = each(was.talks.clone(), stood.talks.as_ref(), self.talks.as_ref(), &nothing, of_the_talks);
        Talking {
            at: self.at,
            between: between.filter(|side| self.between.contains(side) || !side.promises.is_empty()).collect(),
            talks,
            groups: merged(&was.groups, &stood.groups, &self.groups),
        }
    }
}

impl Reading<'_> {
    pub(crate) fn unplanned(&self, of: Unplanned) -> MeetingUnplanned {
        let page = of.of.map(|of| Titled::new(&of.path, &of.title));
        MeetingUnplanned { label: of.label, of: page, adds: of.adds.into() }
    }

    pub(crate) fn topics(&self, words: &[String]) -> Vec<Vec<Piece>> {
        words.iter().map(|words| inline(words, self)).filter(|words| !self.names_unsaid(words)).collect()
    }

    pub(crate) fn coming(&self, of: Coming) -> MeetingToCome {
        let mut topics = self.topics(&of.topics);
        let more = topics.len().saturating_sub(TOPICS);
        topics.truncate(TOPICS);
        MeetingToCome {
            label: of.label,
            at: of.at,
            day: self.dates.day(of.on),
            path: of.path.to_string(),
            of: of.of,
            topics,
            more,
            adds: of.adds.map(TopicBox::from),
            mark: None,
        }
    }

    fn held(&self, past: Past) -> HeldRow {
        HeldRow {
            day: self.dates.day(past.on),
            path: past.path.to_string(),
            decisions: decisions(&past.decided, self),
            topics: self.topics(&past.topics),
            mark: None,
        }
    }

    pub(crate) fn talking(&self, met: Met, between: Vec<Owing>, at: usize) -> Option<Talking> {
        let regular = |of: Vec<Regular>| {
            let shown =
                |of: Regular| RegularShown { page: Titled::new(&of.path, &of.title), held: of.held, mark: None };
            of.into_iter().map(shown).collect::<Vec<_>>()
        };
        let talks = met.talks.map(|talks| TalksShown {
            name: talks.name.to_owned(),
            often: talks.often.map(|said| FactShown { of: FactOf::Often, said: vec![text(said)], mark: None }),
            rows: talks.last.into_iter().map(|past| self.held(past)).collect(),
            held: talks.held,
            regular: regular(talks.regular),
        });
        let sides: Vec<Side> = between
            .into_iter()
            .map(|side| Side {
                name: side.name,
                promises: side
                    .promises
                    .into_iter()
                    .filter(|promise| !self.names_unsaid(&self.linked(&promise.said)))
                    .map(|promise| PromiseShown {
                        id: promise.id,
                        said: promise.said,
                        since: promise.since,
                        settles: promise.settles,
                        mark: None,
                    })
                    .collect(),
            })
            .collect();
        let is_owed = sides.iter().any(|side| !side.promises.is_empty());
        let between = if is_owed { sides } else { Vec::new() };
        let talking = Talking { at, between, talks, groups: regular(met.groups) };
        (!talking.is_empty()).then_some(talking)
    }
}

impl Talking {
    fn is_empty(&self) -> bool {
        self.between.is_empty() && self.talks.is_none() && self.groups.is_empty()
    }

    pub(crate) fn nothing() -> Talking {
        Talking { at: 0, between: Vec::new(), talks: None, groups: Vec::new() }
    }
}

pub(crate) fn talking(was: Option<&Talking>, now: Option<&Talking>, at: usize) -> Option<Talking> {
    if was.is_none() && now.is_none() {
        return None;
    }
    let nothing = Talking::nothing();
    let (was, now) = (was.unwrap_or(&nothing), now.unwrap_or(&nothing));
    Some(Talking {
        at,
        between: sides(&was.between, &now.between),
        talks: talks(was.talks.as_ref(), now.talks.as_ref()),
        groups: compared(&was.groups, &now.groups),
    })
}

fn owed(sides: &[Side], name: &str) -> Vec<PromiseShown> {
    sides.iter().find(|side| side.name == name).map(|side| side.promises.clone()).unwrap_or_default()
}

fn sides(was: &[Side], now: &[Side]) -> Vec<Side> {
    let left = was.iter().filter(|side| now.iter().all(|kept| kept.name != side.name));
    let marked = |side: &Side| {
        let (mut old, new) = (owed(was, &side.name), owed(now, &side.name));
        as_now(&mut old, &new, |old, new| {
            old.since.clone_from(&new.since);
            old.settles.clone_from(&new.settles);
        });
        Side { name: side.name.clone(), promises: compared(&old, &new) }
    };
    now.iter().chain(left).map(marked).filter(|side| now.contains(side) || !side.promises.is_empty()).collect()
}

pub(crate) fn as_now<B: Block>(was: &mut [B], now: &[B], keep: impl Fn(&mut B, &B)) {
    for old in was {
        if let Some(new) = now.iter().find(|new| new.kin(old)) {
            keep(old, new);
        }
    }
}

pub(crate) fn to_come(
    was: Option<&MeetingToCome>,
    now: Option<&MeetingToCome>,
    held: &BTreeSet<String>,
) -> Option<MeetingToCome> {
    let mut was = was.filter(|was| !held.contains(&was.path)).cloned();
    if let (Some(was), Some(now)) = (&mut was, now)
        && was.path == now.path
    {
        (was.label, was.at, was.adds) = (now.label.clone(), now.at.clone(), now.adds.clone());
    }
    one(was.as_ref(), now)
}

fn talks(was: Option<&TalksShown>, now: Option<&TalksShown>) -> Option<TalksShown> {
    let shown = now.or(was)?;
    let nothing = TalksShown::nothing();
    let (was, now) = (was.unwrap_or(&nothing), now.unwrap_or(&nothing));
    let mut regular = was.regular.clone();
    as_now(&mut regular, &now.regular, |old, new| old.held.clone_from(&new.held));
    Some(TalksShown {
        name: shown.name.clone(),
        often: one(was.often.as_ref(), now.often.as_ref()),
        rows: compared(&known(was, now), &now.rows),
        held: now.held,
        regular: compared(&regular, &now.regular),
    })
}

fn known(was: &TalksShown, now: &TalksShown) -> Vec<HeldRow> {
    let is_past = |row: &HeldRow, of: &TalksShown| {
        of.rows.len() < of.held && of.rows.last().is_some_and(|last| row.when() < last.when())
    };
    let kept = was.rows.iter().filter(|row| !is_past(row, now));
    let mut known: Vec<HeldRow> = kept.chain(now.rows.iter().filter(|row| is_past(row, was))).cloned().collect();
    known.sort_by(|a, b| b.when().cmp(&a.when()));
    known
}

fn as_one(said: &[Vec<Piece>]) -> Vec<Piece> {
    said.join(&text(" · "))
}

impl MeetingToCome {
    fn whole(&self) -> Vec<Piece> {
        let link = Piece::Page { path: self.path.clone(), text: self.day.said.clone() };
        let topics = self.topics.iter().map(|topic| Piece::Paragraph { holds: topic.clone() });
        let more = (self.more > 0).then(|| Piece::Paragraph { holds: vec![text(format!("{} more", self.more))] });
        paragraphs(link, &self.of).into_iter().chain(topics).chain(more).collect()
    }
}

impl Block for MeetingToCome {
    fn kin(&self, other: &MeetingToCome) -> bool {
        self.path == other.path
    }

    fn words(&self) -> String {
        self.path.clone()
    }

    fn changed(self, was: &MeetingToCome) -> MeetingToCome {
        MeetingToCome { mark: Some(Mark::Changed { was: was.whole() }), ..self }
    }

    fn added(self) -> MeetingToCome {
        MeetingToCome { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> MeetingToCome {
        MeetingToCome { mark: Some(Mark::Gone { was: self.whole() }), ..self }
    }
}

impl Block for PromiseShown {
    fn kin(&self, other: &PromiseShown) -> bool {
        self.id == other.id
    }

    fn words(&self) -> String {
        self.id.clone()
    }

    fn changed(self, was: &PromiseShown) -> PromiseShown {
        PromiseShown { mark: Some(Mark::Changed { was: vec![text(&was.said)] }), ..self }
    }

    fn added(self) -> PromiseShown {
        PromiseShown { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> PromiseShown {
        PromiseShown { mark: Some(Mark::Gone { was: vec![text(&self.said)] }), ..self }
    }
}

impl HeldRow {
    fn when(&self) -> (&str, &str) {
        (&self.day.on, &self.path)
    }

    fn whole(&self) -> Vec<Piece> {
        let link = Piece::Page { path: self.path.clone(), text: self.day.said.clone() };
        let topics = (!self.topics.is_empty()).then(|| as_one(&self.topics));
        let said = std::iter::once(vec![link]).chain(self.decisions.iter().cloned()).chain(topics);
        said.map(|holds| Piece::Paragraph { holds }).collect()
    }
}

impl Block for HeldRow {
    fn kin(&self, other: &HeldRow) -> bool {
        self.path == other.path
    }

    fn words(&self) -> String {
        self.path.clone()
    }

    fn changed(self, was: &HeldRow) -> HeldRow {
        HeldRow { mark: Some(Mark::Changed { was: was.whole() }), ..self }
    }

    fn added(self) -> HeldRow {
        HeldRow { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> HeldRow {
        HeldRow { mark: Some(Mark::Gone { was: self.whole() }), ..self }
    }
}

impl Block for RegularShown {
    fn kin(&self, other: &RegularShown) -> bool {
        self.page.path == other.page.path
    }

    fn words(&self) -> String {
        self.page.path.clone()
    }

    fn changed(self, was: &RegularShown) -> RegularShown {
        RegularShown { mark: Some(Mark::Changed { was: vec![was.page.link()] }), ..self }
    }

    fn added(self) -> RegularShown {
        RegularShown { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> RegularShown {
        RegularShown { mark: Some(Mark::Gone { was: vec![self.page.link()] }), ..self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(on: &str, topic: &str) -> HeldRow {
        let day = Day { on: on.to_owned(), said: on.to_owned() };
        HeldRow { day, path: format!("{on}.md"), decisions: Vec::new(), topics: vec![vec![text(topic)]], mark: None }
    }

    fn shown(rows: &[HeldRow], held: usize) -> TalksShown {
        let page = Titled { path: "s.md".to_owned(), title: "S".to_owned() };
        let regular = vec![RegularShown { page, held: Some(format!("All {held} held")), mark: None }];
        TalksShown { name: "1:1s".to_owned(), often: None, rows: rows.to_vec(), held, regular }
    }

    fn marks(was: &TalksShown, now: &TalksShown) -> Vec<(String, &'static str)> {
        let marked = talks(Some(was), Some(now)).expect("the talks");
        assert!(marked.regular.iter().all(|regular| regular.mark.is_none()), "a count is never marked");
        let how = |mark: &Option<Mark>| match mark {
            None => "same",
            Some(Mark::New) => "new",
            Some(Mark::Changed { .. }) => "changed",
            Some(Mark::Gone { .. }) => "gone",
        };
        marked.rows.iter().map(|row| (row.day.on.clone(), how(&row.mark))).collect()
    }

    #[test]
    fn a_meeting_that_leaves_the_last_ones_or_comes_back_into_them_is_not_marked() {
        let [a, b, c] = ["2026-12-01", "2026-12-02", "2026-12-03"].map(|on| row(on, "t"));
        let (first, second) = (shown(&[b.clone(), a.clone()], 3), shown(&[c.clone(), b.clone()], 4));
        let told = |marks: &[(&str, &'static str)]| -> Vec<(String, &'static str)> {
            marks.iter().map(|(on, how)| ((*on).to_owned(), *how)).collect()
        };
        assert_eq!(marks(&first, &second), told(&[("2026-12-03", "new"), ("2026-12-02", "same")]));
        assert_eq!(
            marks(&second, &first),
            told(&[("2026-12-03", "gone"), ("2026-12-02", "same"), ("2026-12-01", "same")])
        );
        let every = shown(&[c, b], 2);
        assert_eq!(marks(&shown(&[row("2026-12-03", "u")], 1), &every)[0], ("2026-12-03".to_owned(), "changed"));
        assert_eq!(marks(&every, &shown(&[row("2026-12-03", "t")], 1))[1], ("2026-12-02".to_owned(), "gone"));
        assert_eq!(marks(&shown(&[], 0), &shown(&[a], 1)), told(&[("2026-12-01", "new")]));
    }

    #[test]
    fn a_day_going_by_marks_neither_the_meeting_to_come_nor_a_promise() {
        let coming = |label: &str, topic: &str| MeetingToCome {
            label: label.to_owned(),
            at: None,
            day: Day { on: "2026-12-16".to_owned(), said: "16 December".to_owned() },
            path: "m.md".to_owned(),
            of: None,
            topics: vec![vec![text(topic)]],
            more: 0,
            adds: None,
            mark: None,
        };
        let none = BTreeSet::new();
        let (was, later) = (coming("in 7 days", "t"), coming("in 6 days", "t"));
        assert_eq!(to_come(Some(&was), Some(&later), &none), Some(later));
        let changed = to_come(Some(&was), Some(&coming("in 6 days", "u")), &none).and_then(|now| now.mark);
        assert!(matches!(changed, Some(Mark::Changed { .. })), "{changed:?}");
        let other = MeetingToCome { path: "n.md".to_owned(), ..was.clone() };
        let next = to_come(Some(&was), Some(&other), &none).and_then(|now| now.mark);
        assert_eq!(next, Some(Mark::New), "another meeting is not the first one changed");
        let left = to_come(Some(&was), None, &none).and_then(|now| now.mark);
        assert!(matches!(left, Some(Mark::Gone { .. })), "{left:?}");
        let held = BTreeSet::from([was.path.clone()]);
        assert_eq!(to_come(Some(&was), None, &held), None, "one that was held was not called off");
        let side = |days: &str, ids: &[&str]| {
            let since = Some(AtRight { said: days.to_owned(), presses: pinax_views::work::Presses::Nothing });
            let promise = |id: &&str| PromiseShown {
                id: (*id).to_owned(),
                said: (*id).to_owned(),
                since: since.clone(),
                settles: None,
                mark: None,
            };
            Side { name: "You owe Pat".to_owned(), promises: ids.iter().map(promise).collect() }
        };
        let now = side("2 days", &["a"]);
        assert_eq!(sides(&[side("1 day", &["a"])], std::slice::from_ref(&now)), [now]);
        let left = sides(&[side("1 day", &["a"])], &[]);
        assert!(matches!(left[0].promises[0].mark, Some(Mark::Gone { .. })), "what was kept is told as removed");
        assert_eq!(sides(&[side("1 day", &[])], &[]), []);
    }
}
