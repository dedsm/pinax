use std::collections::BTreeSet;

use pinax_kernel::date::Date;
use pinax_views::change::Changeable;
use pinax_views::change::milestone::MilestonesShown;
use pinax_views::page::{
    Day, Detail, Entry, Fact, FactOf, MeetingPage, Met, NextStep, Performance, Reached, Review, Together,
};
use pinax_views::task_text::TasksOfPage;
use pinax_views::work::{ListRow, PageKind, Under};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::screen::{FieldShown, fields_since};
use crate::meetings::{
    MeetingShown, MeetingToCome, MeetingUndated, MeetingUnplanned, Shows, Talking, alone, between_stands, moved,
    talking, to_come,
};
use crate::reviews::{EvidenceRow, ReviewShown};
use crate::shared::body::{Piece, past_its_title, text};
use crate::shared::known::{Know, known, milestones_stand, opens_with, says_checked, words, work_stands};
use crate::shared::marks::{Block, Mark, compared, fresh, one};
use crate::shared::reading::{Reading, about};
use crate::shared::sheet::{FactShown, Neighbour, Titled, paragraphs, rearranged};

/// A page read as designed: what to know of it, then its text, and beside it who and what touches it. `body` holds its
/// sections, a heading and what follows it, and the work under it, or what is `talking`, stands `at` a place among them,
/// its open `tasks` after that work.
/// Its `milestones` can be changed when it says where they stand.
/// A page of evidence has the lines `saved`, before its body. Its facts are what `change` changes, when it has any.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Sheet {
    pub kind: PageKind,
    pub named: String,
    pub above: Crumbs,
    pub facts: Vec<FactShown>,
    pub change: Option<Changeable>,
    pub next: Option<Band>,
    pub to_come: Option<MeetingToCome>,
    pub unplanned: Option<MeetingUnplanned>,
    pub undated: Option<MeetingUndated>,
    pub meeting: Option<MeetingShown>,
    pub summary: Option<Summary>,
    pub body: Vec<Piece>,
    pub work: Option<WorkUnder>,
    pub tasks: Option<TasksOfPage>,
    pub milestones: Option<MilestonesOf>,
    pub talking: Option<Talking>,
    pub review: Option<ReviewShown>,
    pub saved: Option<Vec<EvidenceRow>>,
    pub performance: Option<Performance>,
    pub history: Vec<LogLine>,
    pub details: Vec<FieldShown>,
    pub people: Vec<Neighbour>,
    pub mentions: Vec<Neighbour>,
    #[serde(skip)]
    held: BTreeSet<String>,
}

/// Where the section of a page's milestones stands in its body, and the page they are changed in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MilestonesOf {
    pub path: String,
    pub at: usize,
}

impl MilestonesOf {
    fn of(path: &str, body: &[Piece]) -> Option<MilestonesOf> {
        Some(MilestonesOf { path: path.to_owned(), at: milestones_stand(body)? })
    }
}

/// The pages above a page, the furthest first.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Crumbs {
    pub pages: Vec<Titled>,
    pub mark: Option<Mark>,
}

/// The next step, or that none `is_set`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Band {
    pub said: Vec<Piece>,
    pub is_set: bool,
    pub mark: Option<Mark>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Summary {
    pub said: Vec<Piece>,
    pub mark: Option<Mark>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct WorkUnder {
    pub at: usize,
    pub first: bool,
    pub name: String,
    pub count: usize,
    pub rows: Vec<WorkRow>,
    pub held: Option<String>,
    pub finished: Vec<WorkRow>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct WorkRow {
    pub row: ListRow,
    pub mark: Option<Mark>,
}

/// A line of the log that names the page, and its day when it has one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct LogLine {
    pub at: Option<Day>,
    pub line: Vec<Piece>,
    pub mark: Option<Mark>,
}

#[derive(Default)]
pub struct SheetOf<'a> {
    pub path: &'a str,
    pub kind: Option<PageKind>,
    pub title: &'a str,
    pub above: Vec<Titled>,
    pub facts: Vec<Fact>,
    pub change: Option<Changeable>,
    pub next: Option<NextStep>,
    pub summary: Option<String>,
    pub body: &'a str,
    pub checked: Option<String>,
    pub reached: Option<Reached>,
    pub milestones: Option<MilestonesShown>,
    pub work: Option<Under>,
    pub tasks: Option<TasksOfPage>,
    pub met: Met,
    pub meeting: Option<MeetingPage>,
    pub together: Together,
    pub review: Option<Review>,
    pub saved: Option<Vec<Entry>>,
    pub performance: Option<Performance>,
    pub log: Vec<(Option<Date>, String)>,
    pub details: Vec<Detail>,
    pub people: Vec<Neighbour>,
    pub mentions: Vec<Neighbour>,
}

impl Reading<'_> {
    fn entry(&self, on: Option<Date>, words: &str, path: &str) -> LogLine {
        LogLine { at: on.map(|on| self.dates.day(on)), line: about(self.linked(words), path), mark: None }
    }
}

impl Sheet {
    pub fn new(of: SheetOf<'_>, read: Reading<'_>) -> Sheet {
        let laid = of.meeting.as_ref().map_or(of.body, |meeting| &meeting.rest);
        let laid = past_its_title(laid, of.title, read.files, read.templates);
        let summary = of.summary.map(|summary| Summary { said: read.linked(&summary), mark: None });
        let summary = summary.filter(|summary| !opens_with(&laid.pieces, &words(&summary.said)));
        let body = known(
            laid,
            read.dates,
            Know { checked: of.checked, reached: of.reached.as_ref(), milestones: of.milestones.as_ref() },
        );
        let (body, review) = match of.review {
            Some(review) => {
                let (body, review) = read.reviewed(review, body);
                (body, Some(review))
            }
            None => (body, None),
        };
        let body = match &of.meeting {
            Some(meeting) => read.arranged(meeting, body),
            None => body,
        };
        let stands = |first| match &of.meeting {
            Some(meeting) => between_stands(meeting.stage, &body),
            None => work_stands(&body, first),
        };
        let is_checked = says_checked(&body);
        let mut met = of.met;
        let held = met.held.iter().map(ToString::to_string).collect();
        let to_come = met.next.take().map(|next| read.coming(next));
        let details = of.details.into_iter().filter(|detail| !(is_checked && detail.key == "verified"));
        let rows = |rows: Vec<ListRow>| rows.into_iter().map(|row| WorkRow { row, mark: None }).collect();
        Sheet {
            kind: of.kind.unwrap_or(PageKind::Page),
            named: of.kind.map_or("File", PageKind::name).to_owned(),
            above: Crumbs { pages: of.above, mark: None },
            facts: of
                .facts
                .into_iter()
                .map(|fact| FactShown { of: fact.of, said: vec![text(fact.said)], mark: None })
                .collect(),
            change: of.change,
            next: of.next.map(|next| Band { said: read.linked(&next.said), is_set: next.is_set, mark: None }),
            to_come,
            unplanned: met.unplanned.take().map(|unplanned| read.unplanned(unplanned)),
            undated: met
                .undated
                .take()
                .map(|undated| MeetingUndated { label: undated.label, said: undated.said.to_owned() }),
            meeting: of.meeting.as_ref().map(|meeting| read.meeting(meeting, &body)),
            summary,
            talking: read.talking(met, of.together, stands(true)),
            work: of.work.map(|under| WorkUnder {
                at: stands(under.first),
                first: under.first,
                name: under.name,
                count: under.count,
                rows: rows(under.rows),
                held: under.held,
                finished: rows(under.finished),
            }),
            tasks: of.tasks,
            milestones: of.milestones.and_then(|_| MilestonesOf::of(of.path, &body)),
            body,
            review,
            saved: of.saved.map(|entries| read.saved(entries)),
            performance: of.performance,
            history: of.log.iter().map(|(on, words)| read.entry(*on, words, of.path)).collect(),
            details: details
                .map(|detail| FieldShown::named(&detail.key, detail.name, &detail.values, read.files))
                .collect(),
            people: of.people,
            mentions: of.mentions,
            held,
        }
    }

    pub(crate) fn since(&self, was: &Sheet) -> Sheet {
        let body = match (&self.review, &self.meeting) {
            (Some(_), _) => rearranged(&was.body, &self.body),
            (_, Some(_)) => moved(&was.body, &self.body),
            _ => compared(&was.body, &self.body),
        };
        let stands = |first| match &self.meeting {
            Some(meeting) => between_stands(meeting.stage, &body),
            None => work_stands(&body, first),
        };
        Sheet {
            kind: self.kind,
            named: self.named.clone(),
            above: self.above.since(&was.above),
            facts: facts(&was.facts, &self.facts),
            change: self.change.clone(),
            next: one(was.next.as_ref(), self.next.as_ref()),
            to_come: to_come(was.to_come.as_ref(), self.to_come.as_ref(), &self.held),
            unplanned: self.unplanned.clone(),
            undated: self.undated.clone(),
            meeting: self.meeting.as_ref().map(|meeting| meeting.since(was.meeting.as_ref(), &was.body, &body)),
            talking: talking(was.talking.as_ref(), self.talking.as_ref(), stands(true)),
            summary: one(was.summary.as_ref(), self.summary.as_ref()),
            work: work(was.work.as_ref(), self.work.as_ref(), stands),
            tasks: self.tasks.clone(),
            milestones: self.milestones.as_ref().and_then(|of| MilestonesOf::of(&of.path, &body)),
            review: self.review.as_ref().map(|review| review.since(was.review.as_ref(), &body)),
            saved: self.saved.as_ref().map(|saved| compared(was.saved.as_deref().unwrap_or_default(), saved)),
            performance: self.performance.clone(),
            body,
            history: compared(&was.history, &self.history),
            details: fields_since(&was.details, &self.details),
            people: compared(&was.people, &self.people),
            mentions: compared(&was.mentions, &self.mentions),
            held: self.held.clone(),
        }
    }
}

impl Sheet {
    // D-076
    pub fn alone(self, asked: Shows) -> Option<Sheet> {
        let Sheet {
            kind,
            named,
            above: _,
            facts,
            change: _,
            next: _,
            to_come: _,
            unplanned: _,
            undated: _,
            meeting,
            summary: _,
            body,
            work: _,
            tasks: _,
            milestones: _,
            talking,
            review: _,
            saved: _,
            performance: _,
            history: _,
            details: _,
            people: _,
            mentions: _,
            held: _,
        } = self;
        let (body, talking, meeting) = alone(meeting?, &body, talking.unwrap_or_else(Talking::nothing), asked);
        Some(Sheet {
            kind,
            named,
            above: Crumbs::default(),
            facts,
            change: None,
            next: None,
            to_come: None,
            unplanned: None,
            undated: None,
            meeting: Some(meeting),
            summary: None,
            body,
            work: None,
            tasks: None,
            milestones: None,
            talking: (!talking.is_empty()).then_some(talking),
            review: None,
            saved: None,
            performance: None,
            history: Vec::new(),
            details: Vec::new(),
            people: Vec::new(),
            mentions: Vec::new(),
            held: BTreeSet::new(),
        })
    }

    pub fn among_what_is_around(self, now: &Sheet) -> Sheet {
        Sheet {
            above: self.above,
            facts: self.facts,
            next: self.next,
            summary: self.summary,
            body: self.body,
            milestones: self.milestones,
            review: self.review.map(|review| review.among_what_is_around(now.review.as_ref())),
            meeting: self.meeting.map(|meeting| meeting.among_what_is_around(now.meeting.as_ref())),
            saved: self.saved,
            history: self.history,
            details: self.details,
            ..now.clone()
        }
    }
}

fn facts(was: &[FactShown], now: &[FactShown]) -> Vec<FactShown> {
    let by_the_clock = |of: &FactOf| matches!(of, FactOf::Ahead | FactOf::Today | FactOf::Past);
    let stands_now = now.iter().find(|fact| by_the_clock(&fact.of));
    let as_it_stands = |fact: &FactShown| match stands_now {
        Some(now) if by_the_clock(&fact.of) => now.clone(),
        _ => fact.clone(),
    };
    let was: Vec<FactShown> = was.iter().map(as_it_stands).collect();
    let clocked = |facts: &[FactShown]| -> (Vec<FactShown>, Vec<FactShown>) {
        facts.iter().cloned().partition(|fact| !matches!(fact.of, FactOf::Next | FactOf::Worked))
    };
    let ((was, _), (now, by_the_day)) = (clocked(&was), clocked(now));
    [compared(&was, &now), by_the_day].concat()
}

fn work(was: Option<&WorkUnder>, now: Option<&WorkUnder>, stands: impl Fn(bool) -> usize) -> Option<WorkUnder> {
    let shown = now.or(was)?;
    let rows =
        |of: fn(&WorkUnder) -> &[WorkRow]| compared(was.map(of).unwrap_or_default(), now.map(of).unwrap_or_default());
    Some(WorkUnder {
        at: stands(shown.first),
        first: shown.first,
        name: shown.name.clone(),
        count: now.map_or(0, |now| now.count),
        rows: rows(|under| &under.rows),
        held: now.and_then(|now| now.held.clone()),
        finished: rows(|under| &under.finished),
    })
}

impl Crumbs {
    fn links(&self) -> Vec<Piece> {
        self.pages.iter().map(|page| vec![page.link()]).collect::<Vec<_>>().join(&text(" / "))
    }

    fn since(&self, was: &Crumbs) -> Crumbs {
        let mark = match (was.pages.is_empty(), self.pages.is_empty()) {
            _ if was.pages == self.pages => None,
            (true, _) => Some(Mark::New),
            (_, true) => Some(Mark::Gone { was: was.links() }),
            _ => Some(Mark::Changed { was: was.links() }),
        };
        Crumbs { pages: self.pages.clone(), mark }
    }
}

impl Block for Band {
    fn kin(&self, _: &Band) -> bool {
        true
    }

    fn words(&self) -> String {
        words(&self.said)
    }

    fn changed(self, was: &Band) -> Band {
        let mark = Some(Mark::Changed { was: was.said.clone() });
        Band { said: fresh(&was.said, &self.said), mark, ..self }
    }

    fn added(self) -> Band {
        Band { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> Band {
        Band { said: Vec::new(), is_set: self.is_set, mark: Some(Mark::Gone { was: self.said }) }
    }
}

impl Block for Summary {
    fn kin(&self, _: &Summary) -> bool {
        true
    }

    fn words(&self) -> String {
        words(&self.said)
    }

    fn changed(self, was: &Summary) -> Summary {
        let mark = Some(Mark::Changed { was: was.said.clone() });
        Summary { said: fresh(&was.said, &self.said), mark }
    }

    fn added(self) -> Summary {
        Summary { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> Summary {
        Summary { said: Vec::new(), mark: Some(Mark::Gone { was: self.said }) }
    }
}

impl WorkRow {
    fn whole(&self) -> Vec<Piece> {
        let ListRow { title, path, blocked, line, at, .. } = &self.row;
        let link = match path {
            Some(path) => Piece::Page { path: path.clone(), text: title.clone() },
            None => text(title.as_str()),
        };
        paragraphs(link, blocked.iter().chain(line).chain(at.as_ref().map(|at| &at.said)))
    }
}

impl Block for WorkRow {
    fn kin(&self, other: &WorkRow) -> bool {
        self.row.path == other.row.path
    }

    fn words(&self) -> String {
        self.row.path.clone().unwrap_or_default()
    }

    fn changed(self, was: &WorkRow) -> WorkRow {
        WorkRow { mark: Some(Mark::Changed { was: was.whole() }), ..self }
    }

    fn added(self) -> WorkRow {
        WorkRow { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> WorkRow {
        WorkRow { mark: Some(Mark::Gone { was: self.whole() }), ..self }
    }
}

impl Block for LogLine {
    fn kin(&self, _: &LogLine) -> bool {
        false
    }

    fn words(&self) -> String {
        String::new()
    }

    fn changed(self, _: &LogLine) -> LogLine {
        self
    }

    fn added(self) -> LogLine {
        LogLine { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> LogLine {
        let day = self.at.into_iter().map(|day| text(day.said + " "));
        LogLine { mark: Some(Mark::Gone { was: day.chain(self.line).collect() }), at: None, line: Vec::new() }
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::relpath::RelPath;
    use pinax_links::resolved::Files;
    use pinax_views::page::Dates;
    use pinax_views::work::{AtRight, Presses};

    use super::*;
    use crate::shared::body::Templates;

    fn sheet(body: &str) -> Sheet {
        let (files, templates) = (Files::of(&[]), Templates::default());
        let reached = Some(Reached { done: 0, of: 2, next: None });
        let of = SheetOf { kind: Some(PageKind::Goal), title: "A", body, reached, ..SheetOf::default() };
        Sheet::new(of, Reading { files: &files, templates: &templates, dates: dates(), unsaid: &BTreeSet::new() })
    }

    fn dates() -> Dates {
        Dates::new("2026-12-09".parse().expect("a date"))
    }

    fn how(mark: Option<&Mark>) -> &'static str {
        match mark {
            None => "same",
            Some(Mark::New) => "new",
            Some(Mark::Changed { .. }) => "changed",
            Some(Mark::Gone { .. }) => "gone",
        }
    }

    #[test]
    fn a_day_going_by_marks_nothing_and_what_a_page_says_of_itself_is_marked_by_what_it_is() {
        let fact = |of, said: &str| FactShown { of, said: vec![text(said)], mark: None };
        let facts = |facts: &[FactShown]| Sheet { facts: facts.to_vec(), ..sheet("") };
        let was =
            facts(&[fact(FactOf::Active, "Active"), fact(FactOf::Focus, "In focus"), fact(FactOf::Worked, "today")]);
        let later = facts(&[
            fact(FactOf::Active, "Active"),
            fact(FactOf::Focus, "In focus"),
            fact(FactOf::Next, "Next today"),
            fact(FactOf::Worked, "yesterday"),
        ]);
        assert_eq!(later.since(&was), later);
        let now =
            facts(&[fact(FactOf::Blocked, "Blocked"), fact(FactOf::Due, "Due 20 December"), fact(FactOf::Worked, "x")]);
        let marked = now.since(&was);
        let read: Vec<_> = marked.facts.iter().map(|fact| (fact.of, how(fact.mark.as_ref()))).collect();
        assert_eq!(
            read,
            [(FactOf::Blocked, "changed"), (FactOf::Focus, "gone"), (FactOf::Due, "new"), (FactOf::Worked, "same")]
        );
    }

    #[test]
    fn a_line_of_history_does_not_open_with_the_page_it_stands_on() {
        let path = RelPath::new("projects/p.md").expect("a path");
        let files = Files::of(&[path.clone(), RelPath::new("projects/q.md").expect("a path")]);
        let read =
            Reading { files: &files, templates: &Templates::default(), dates: dates(), unsaid: &BTreeSet::new() };
        for (line, left) in [
            ("[[p]]: moved [[q]]", "moved q"),
            ("[[p]] — moved", "moved"),
            ("[[p]]: [[q]]", "q"),
            ("[[p]]:", "p:"),
            ("[[p]] moved", "p moved"),
            ("[[q]]: moved", "q: moved"),
            ("moved [[p]]: far", "moved p: far"),
        ] {
            let entry = read.entry(None, line, path.as_str());
            assert_eq!(words(&entry.line), left, "{line}");
        }
    }

    #[test]
    fn the_work_under_a_page_keeps_its_place_when_a_section_above_it_is_marked() {
        let row = |path: &str, said: &str| WorkRow {
            row: ListRow {
                title: path.to_owned(),
                path: Some(path.to_owned()),
                kind: PageKind::Project,
                blocked: None,
                line: Some(said.to_owned()),
                at: Some(AtRight { said: "Due".to_owned(), presses: Presses::Nothing }),
                change: None,
            },
            mark: None,
        };
        let with = |body: &str, first: bool, rows: &[WorkRow]| {
            let sheet = sheet(body);
            let at = work_stands(&sheet.body, first);
            let (name, count) = ("W".to_owned(), rows.len());
            let work = WorkUnder { at, first, name, count, rows: rows.to_vec(), held: None, finished: Vec::new() };
            Sheet { work: Some(work), ..sheet }
        };
        let was = with("a\n\n## Milestones\n\n- [ ] m\n\n## B\n\nb\n", false, &[row("p", "x"), row("q", "y")]);
        let now = with("a\n\nnew\n\n## Milestones\n\n- [ ] m\n\n## B\n\nb\n", false, &[row("q", "z"), row("r", "y")]);
        let marked = now.since(&was).work.expect("work");
        let read: Vec<_> =
            marked.rows.iter().map(|at| (at.row.path.as_deref().unwrap_or_default(), how(at.mark.as_ref()))).collect();
        assert_eq!((marked.at, read), (4, vec![("p", "gone"), ("q", "changed"), ("r", "new")]));
        assert_eq!(with("a\n\n## Milestones\n\n- [ ] m\n", true, &[]).work.expect("work").at, 1);
        assert_eq!(with("a\n\nb\n", false, &[]).work.expect("work").at, 2);
        let left = sheet("a\n").since(&was).work.expect("the rows that left");
        assert!(left.rows.iter().all(|row| how(row.mark.as_ref()) == "gone"));
        assert_eq!(left.count, 0, "work that left is not counted");
    }

    #[test]
    fn a_step_and_a_decision_are_marked_whole_and_a_count_never() {
        let was = sheet(
            "## Milestones\n\n- [ ] 2026-12-20 — a\n- [ ] 2026-12-30 — b\n\n## Decisions\n\n### c — 2026-12-02\n\nIt is. So.\n",
        );
        let ticked = sheet(
            "## Milestones\n\n- [x] 2026-12-20 — a\n- [ ] 2026-12-30 — b\n\n## Decisions\n\n### c — 2026-12-02\n\nIt is. So.\n\n- d\n",
        );
        let marked = ticked.since(&was);
        assert!(matches!(marked.body[0], Piece::Heading { .. }), "{:?}", marked.body[0]);
        let Piece::Steps { holds } = &marked.body[1] else { panic!("steps, not {:?}", marked.body[1]) };
        let is_marked = |step: &Piece| matches!(step.inner(), [Piece::Marked { .. }]);
        assert_eq!(holds.iter().map(is_marked).collect::<Vec<_>>(), [true, false]);
        let Piece::Marked { holds, .. } = &marked.body[3] else { panic!("a mark, not {:?}", marked.body[3]) };
        let fresh = |piece: &Piece| format!("{piece:?}").matches("Fresh").count();
        assert_eq!(holds[0].inner().iter().map(fresh).collect::<Vec<_>>(), [0, 0, 1]);
    }

    #[test]
    fn a_line_of_the_log_is_told_with_its_day_and_marked_only_when_new() {
        let files = Files::of(&[]);
        let read =
            Reading { files: &files, templates: &Templates::default(), dates: dates(), unsaid: &BTreeSet::new() };
        let entry = |on: Option<&str>, words: &str| read.entry(on.map(|on| on.parse().expect("a date")), words, "");
        let old = entry(Some("2025-03-01"), "a");
        assert_eq!(old.at.map(|day| day.said).as_deref(), Some("1 March 2025"));
        assert_eq!(entry(None, "a").at, None);
        let with = |history: Vec<LogLine>| Sheet { history, ..sheet("") };
        let last = entry(Some("2026-12-01"), "a");
        let marked = with(vec![entry(Some("2026-12-08"), "b"), last.clone()]).since(&with(vec![last]));
        assert_eq!(marked.history.iter().map(|line| how(line.mark.as_ref())).collect::<Vec<_>>(), ["new", "same"]);
    }

    #[test]
    fn a_page_moved_under_another_is_marked_above_its_title() {
        let under = |titles: &[&str]| {
            let pages = titles.iter().map(|title| Titled { path: (*title).to_owned(), title: (*title).to_owned() });
            Sheet { above: Crumbs { pages: pages.collect(), mark: None }, ..sheet("") }
        };
        for (was, now, mark) in
            [(&[][..], &["a"][..], "new"), (&["a"], &["b"], "changed"), (&["a"], &[], "gone"), (&["a"], &["a"], "same")]
        {
            assert_eq!(how(under(now).since(&under(was)).above.mark.as_ref()), mark, "{was:?} to {now:?}");
        }
    }
}
