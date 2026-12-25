use std::cmp::Reverse;

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_meetings::cycles::{Cycle, due_of};
use pinax_meetings::evidence::{Line, Subject, about, is_evidence, pages_of, saved, subject_key, unsaved};
use pinax_meetings::meet::title;
use pinax_meetings::perf::{
    Collected, Kept, KeptPromise, TaskLine, Window, finished, is_review, kept, window, without_region,
};
use pinax_pages::new::{ASSESSMENT, EVIDENCE, JUDGED, OUTCOME};
use pinax_pages::page::Page;
use pinax_pages::resolve::RefIndex;
use pinax_promises::task::ReadState;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Dates, Day, Fact, FactOf, named};
use crate::words::{away, counted, dated, listed_in_words, near};
use crate::work::AtRight;
use crate::work::reviews::{covered, review_title};

type Node = (RelPath, Page);

const NO_DATE: &str = "No date yet";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Judged,
    Evidence,
    Assessment,
    Outcome,
}

/// What a group of evidence holds, which says how its rows stand and how many show at first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum GroupOf {
    Saved,
    Talks,
    Work,
    History,
    Kept,
    Late,
    Theirs,
    Yours,
}

/// A page a row names, and its words alone when there is no such page.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Goes {
    pub path: Option<String>,
    pub said: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub id: Option<String>,
    pub said: String,
    pub page: Option<Goes>,
    pub whom: Option<String>,
    pub at: Option<AtRight>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub of: GroupOf,
    pub name: String,
    pub entries: Vec<Entry>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Due {
    pub on: Day,
    pub said: String,
    pub has_come: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OtherReview {
    pub path: RelPath,
    pub on: String,
    pub said: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Review {
    pub is_finished: bool,
    pub facts: Vec<Fact>,
    pub due: Option<Due>,
    pub groups: Vec<Group>,
    pub unread: Option<String>,
    pub others: Vec<OtherReview>,
    pub body: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    pub facts: Vec<Fact>,
    pub entries: Vec<Entry>,
    pub body: String,
}

/// The review to come: its page, when it has one, its date, and how far off it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReviewToCome {
    pub on: Goes,
    pub said: Option<String>,
}

/// How many lines of evidence were saved, since when, and the date of the latest. `of` is the person's page, which the
/// lines are asked for by.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Counted {
    pub of: String,
    pub said: String,
    pub last: String,
}

/// What is known of a person's performance, as dates and counts: no word of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Performance {
    pub next: Option<ReviewToCome>,
    pub earlier: Vec<Goes>,
    pub evidence: Option<Counted>,
}

impl GroupOf {
    pub fn is_of_promises(self) -> bool {
        matches!(self, GroupOf::Kept | GroupOf::Late | GroupOf::Theirs | GroupOf::Yours)
    }
}

impl Part {
    pub const ALL: [Part; 4] = [Part::Judged, Part::Evidence, Part::Assessment, Part::Outcome];

    pub fn written(self) -> &'static str {
        match self {
            Part::Judged => JUDGED,
            Part::Evidence => EVIDENCE,
            Part::Assessment => ASSESSMENT,
            Part::Outcome => OUTCOME,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Part::Assessment => "Your assessment",
            part => part.written(),
        }
    }

    pub fn in_order(is_finished: bool, is_assessed: bool) -> [Part; 4] {
        match (is_finished, is_assessed) {
            (true, _) => [Part::Outcome, Part::Assessment, Part::Judged, Part::Evidence],
            (false, true) => [Part::Judged, Part::Assessment, Part::Evidence, Part::Outcome],
            (false, false) => Part::ALL,
        }
    }

    pub fn still_empty(self, is_dated: bool) -> &'static str {
        match self {
            Part::Judged | Part::Assessment => "Not written yet.",
            Part::Evidence if is_dated => "Nothing gathered yet.",
            Part::Evidence => "Nothing is gathered without a due date.",
            Part::Outcome => "It comes after the talk.",
        }
    }
}

/// What of an open review is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Stands {
    Unwritten,
    Assessed,
    Written,
}

impl Stands {
    pub fn of(is_assessed: bool, has_outcome: bool) -> Stands {
        match (is_assessed, has_outcome) {
            (false, _) => Stands::Unwritten,
            (true, false) => Stands::Assessed,
            (true, true) => Stands::Written,
        }
    }

    pub fn said(self, has_come: bool) -> &'static str {
        match self {
            Stands::Unwritten => "Your assessment is still to be written.",
            Stands::Assessed if has_come => "Only the outcome is missing.",
            Stands::Assessed => "Your assessment has begun. The outcome comes after the talk.",
            Stands::Written => "The assessment and the outcome are written.",
        }
    }
}

pub fn heading(node: &Node, index: &RefIndex<'_>) -> String {
    if is_review(&node.1) { review_title(node, index) } else { title(&node.0, &node.1).to_owned() }
}

pub fn person_of<'a>(page: &Page, index: &RefIndex<'a>) -> Option<&'a Node> {
    match about(page, index)? {
        Subject::Me => None,
        Subject::Person(named) => index.resolve(&named),
    }
}

fn of_subject<'a>(key: &Subject, pages: &'a [Node], index: &RefIndex<'_>) -> Vec<(Option<Date>, &'a Node)> {
    let theirs = pages.iter().filter(|(_, page)| is_review(page) && subject_key(page, index) == *key);
    let mut theirs: Vec<_> = theirs.map(|node| (due_of(&node.1), node)).collect();
    theirs.sort_by_key(|(due, (path, _))| (Reverse(*due), path));
    theirs
}

#[derive(Clone, Copy)]
struct Teller<'a, 'i> {
    index: &'i RefIndex<'a>,
    today: Date,
}

fn newest<T>(mut of: Vec<T>, on: impl Fn(&T) -> Option<Date>) -> Vec<T> {
    of.sort_by_key(|one| Reverse(on(one)));
    of
}

impl Teller<'_, '_> {
    fn dated(self, date: Date) -> String {
        dated(date, Some(self.today.year()))
    }

    fn at(self, date: Option<Date>) -> Option<AtRight> {
        date.map(|date| AtRight::plain(self.dated(date)))
    }

    fn review_on(self, due: Option<Date>) -> String {
        due.map_or_else(|| NO_DATE.to_owned(), |due| near(due, self.today))
    }

    fn page(self, named_by: &str) -> Goes {
        match self.index.resolve(named_by) {
            Some((path, page)) => Goes { path: Some(path.to_string()), said: named(path, page).to_owned() },
            None => Goes { path: None, said: named_by.to_owned() },
        }
    }

    fn person(self, named_by: &str) -> String {
        self.page(named_by).said
    }

    fn line(self, line: &Line) -> Entry {
        Entry {
            said: line.text.clone(),
            page: line.page.as_deref().map(|page| self.page(page)),
            whom: line.from.as_deref().map(|from| format!("From {}", self.person(from))),
            at: self.at(Some(line.date)),
            ..Entry::default()
        }
    }

    fn lines(self, lines: Vec<Line>) -> Vec<Entry> {
        newest(lines, |line| Some(line.date)).iter().map(|line| self.line(line)).collect()
    }

    fn talks(self, held: Vec<(Date, String)>) -> Vec<Entry> {
        let entry = |(date, path): (Date, String)| Entry {
            page: Some(Goes { said: self.dated(date), ..self.page(&path) }),
            ..Entry::default()
        };
        newest(held, |(date, _)| Some(*date)).into_iter().map(entry).collect()
    }

    fn work(self, pages: Vec<(String, Option<Date>, Option<Date>)>, window: Option<&Window>) -> Vec<Entry> {
        let in_time = |date: Option<Date>| date.filter(|&date| window.is_none_or(|window| window.holds(Some(date))));
        let told = pages.into_iter().map(|(page, started, finished)| {
            let how = match (in_time(finished), in_time(started)) {
                (Some(on), _) => Some(("Finished", on)),
                (None, Some(on)) => Some(("Started", on)),
                (None, None) => finished.map(|on| ("Finished", on)).or(started.map(|on| ("Started", on))),
            };
            (page, how)
        });
        let told = newest(told.collect(), |(_, how)| how.map(|(_, on)| on));
        let entry = |(page, how): (String, Option<(&str, Date)>)| Entry {
            id: Some(page.clone()),
            page: Some(self.page(&page)),
            at: how.map(|(how, on)| AtRight::plain(format!("{how} {}", self.dated(on)))),
            ..Entry::default()
        };
        told.into_iter().map(entry).collect()
    }

    fn history(self, log: Vec<(Date, String, String)>) -> Vec<Entry> {
        let entry = |(date, page, said): (Date, String, String)| Entry {
            said,
            page: Some(self.page(&page)),
            at: self.at(Some(date)),
            ..Entry::default()
        };
        newest(log, |(date, ..)| Some(*date)).into_iter().map(entry).collect()
    }

    fn promises(self, lines: &[TaskLine], says_whom: bool, at: impl Fn(&TaskLine) -> Option<AtRight>) -> Vec<Entry> {
        let whom = |line: &TaskLine| {
            let names: Vec<String> = line.people.iter().map(|person| self.person(person)).collect();
            (says_whom && !names.is_empty()).then(|| format!("To {}", listed_in_words(&names)))
        };
        let entry = |line: &TaskLine| Entry {
            id: Some(line.uuid.clone()),
            said: line.summary.clone(),
            page: None,
            whom: whom(line),
            at: at(line),
        };
        let latest = newest(lines.iter().rev().collect(), |line| line.resolved.or(line.since));
        latest.into_iter().map(entry).collect()
    }

    fn kept_promises(self, lines: &[KeptPromise]) -> Vec<Entry> {
        let at = |line: &KeptPromise| {
            let since = line.since.map(|since| AtRight::plain(format!("Since {}", self.dated(since))));
            self.at(line.resolved).or(since)
        };
        let entry = |line: &KeptPromise| Entry { said: line.summary.clone(), at: at(line), ..Entry::default() };
        let latest = newest(lines.iter().rev().collect(), |line| line.resolved.or(line.since));
        latest.into_iter().map(entry).collect()
    }

    fn gathered(self, of: &Collected<'_>, first: Option<&str>) -> Vec<Group> {
        let is_yours = first.is_none();
        let resolved = |line: &TaskLine| self.at(line.resolved);
        let age = |line: &TaskLine| {
            line.since.map(|since| match self.today.days_since(since) {
                ..=0 => AtRight::plain("Today".to_owned()),
                days => AtRight::plain(counted(days)),
            })
        };
        let work = of.pages.iter().map(|page| {
            let date = |date: &Option<String>| date.as_ref().and_then(|date| date.parse().ok());
            (page.path.to_string(), date(&page.started), date(&page.finished))
        });
        let tasks = &of.tasks;
        groups(
            first,
            [
                (GroupOf::Saved, self.lines(of.evidence.clone())),
                (GroupOf::Talks, self.talks(of.meetings.iter().map(|held| (held.date, held.path.clone())).collect())),
                (GroupOf::Work, self.work(work.collect(), Some(&of.window))),
                (
                    GroupOf::History,
                    self.history(of.log.iter().map(|on| (on.date, on.path.clone(), on.text.clone())).collect()),
                ),
                (GroupOf::Kept, self.promises(&tasks.kept, is_yours, resolved)),
                (GroupOf::Late, self.promises(&tasks.late, is_yours, age)),
                (GroupOf::Theirs, self.promises(&tasks.waiting, false, age)),
                (GroupOf::Yours, self.promises(&tasks.owed, false, age)),
            ],
        )
    }

    fn kept(self, of: Kept, window: Option<&Window>, first: Option<&str>) -> Vec<Group> {
        groups(
            first,
            [
                (GroupOf::Saved, self.lines(of.evidence)),
                (GroupOf::Talks, self.talks(of.meetings)),
                (
                    GroupOf::Work,
                    self.work(of.pages.into_iter().map(|at| (at.page, at.started, at.finished)).collect(), window),
                ),
                (GroupOf::History, self.history(of.log.into_iter().map(|(on, at)| (on, at, String::new())).collect())),
                (GroupOf::Kept, self.kept_promises(&of.kept)),
                (GroupOf::Late, self.kept_promises(&of.late)),
                (GroupOf::Theirs, self.kept_promises(&of.waiting)),
                (GroupOf::Yours, self.kept_promises(&of.owed)),
            ],
        )
    }
}

fn groups(first: Option<&str>, of: [(GroupOf, Vec<Entry>); 8]) -> Vec<Group> {
    let them = first.unwrap_or("They");
    let name = |of| match of {
        GroupOf::Saved => "What you saved".to_owned(),
        GroupOf::Talks => "1:1s held".to_owned(),
        GroupOf::Work => "Work started or finished".to_owned(),
        GroupOf::History => "From the history of that work".to_owned(),
        GroupOf::Kept => "Promises you kept".to_owned(),
        GroupOf::Late => "Promises that are late".to_owned(),
        GroupOf::Theirs => format!("{them} owes you"),
        GroupOf::Yours => format!("You owe {them}"),
    };
    let held = of.into_iter().filter(|(_, entries)| !entries.is_empty());
    held.map(|(of, entries)| Group { of, name: name(of), entries }).collect()
}

fn unread(state: ReadState, why: Option<&str>) -> String {
    if state == ReadState::Off {
        return "Promises could not be read: tasks are turned off in local.toml".to_owned();
    }
    match why.filter(|why| !why.is_empty()) {
        Some(why) => format!("Promises could not be read: {why}"),
        None => "Promises could not be read".to_owned(),
    }
}

impl Review {
    pub fn of(
        node: &Node,
        pages: &[Node],
        index: &RefIndex<'_>,
        dates: Dates,
        gathered: Option<&Collected<'_>>,
    ) -> Review {
        let (page, today) = (&node.1, dates.today);
        let tell = Teller { index, today };
        let is_finished = finished(page);
        let key = subject_key(page, index);
        let due = due_of(page);
        let called = match &key {
            Subject::Me => None,
            Subject::Person(named) => Some(tell.person(named)),
        };
        let first = called.as_deref().map(|name| name.split_whitespace().next().unwrap_or(name));
        let (groups, unread, body) = if is_finished {
            let (kept, body) = kept(page.body());
            let why = kept.uncollected.as_ref().map(|of| unread(of.state, Some(&of.why)));
            let window = due.map(|due| window(node, pages, index, &key, due));
            (tell.kept(kept, window.as_ref(), first), why, body)
        } else {
            let failed = gathered.map(|of| &of.tasks).filter(|tasks| tasks.state != ReadState::Ok);
            let why = failed.map(|tasks| unread(tasks.state, tasks.detail.as_deref()));
            let groups = gathered.map(|of| tell.gathered(of, first)).unwrap_or_default();
            (groups, why, without_region(page.body()))
        };
        let others = of_subject(&key, pages, index).into_iter().filter(|(_, (path, _))| *path != node.0);
        Review {
            is_finished,
            facts: tell.facts(is_finished, due, covered(node, pages, index, today)),
            due: due.filter(|_| !is_finished).map(|due| {
                let days = due.days_since(today);
                Due {
                    on: dates.day(due),
                    said: format!("Due {}, {}", near(due, today), away(days)),
                    has_come: days <= 0,
                }
            }),
            groups,
            unread,
            others: others
                .map(|(due, (path, page))| OtherReview {
                    path: path.clone(),
                    on: tell.review_on(due),
                    said: if finished(page) { "Finished" } else { "To come" },
                })
                .collect(),
            body,
        }
    }
}

impl Teller<'_, '_> {
    fn facts(self, is_finished: bool, due: Option<Date>, covers: Option<String>) -> Vec<Fact> {
        let mut facts = if is_finished {
            let ends = due.map(|due| format!("{}. ", near(due, self.today))).unwrap_or_default();
            vec![
                Fact { of: FactOf::Finished, said: "Finished".to_owned() },
                Fact { of: FactOf::Frozen, said: format!("{ends}It no longer changes") },
            ]
        } else {
            vec![Fact { of: FactOf::Open, said: "Open".to_owned() }]
        };
        facts.extend(covers.map(|said| Fact { of: FactOf::Covers, said }));
        facts
    }
}

impl Saved {
    pub fn of(page: &Page, index: &RefIndex<'_>, dates: Dates) -> Option<Saved> {
        let tell = Teller { index, today: dates.today };
        let whom = match subject_key(page, index) {
            _ if !is_evidence(page) => return None,
            Subject::Me => "you".to_owned(),
            Subject::Person(named) => tell.person(&named),
        };
        Some(Saved {
            facts: vec![Fact { of: FactOf::About, said: format!("About {whom}. The newest first") }],
            entries: tell.lines(saved(page)),
            body: unsaved(page.body()),
        })
    }
}

struct Known<'a> {
    reviews: Vec<(Option<Date>, &'a Node)>,
    since: Option<Date>,
    page: Option<&'a Node>,
    lines: Vec<Line>,
}

impl<'a> Known<'a> {
    fn of(person: &RelPath, pages: &'a [Node], index: &RefIndex<'_>) -> Known<'a> {
        let key = Subject::Person(person.to_string());
        let reviews = of_subject(&key, pages, index);
        let since = reviews.iter().filter(|(_, (_, page))| finished(page)).filter_map(|(due, _)| *due).max();
        let page = pages_of(pages, index, &key).first().copied();
        let lines = page.map(|(_, page)| saved(page)).unwrap_or_default();
        Known { reviews, since, page, lines }
    }

    fn counted(&self) -> Vec<Line> {
        self.lines.iter().filter(|line| self.since.is_none_or(|since| line.date > since)).cloned().collect()
    }
}

pub fn asked_for(
    person: &RelPath,
    pages: &[Node],
    index: &RefIndex<'_>,
    dates: Dates,
) -> Option<(Vec<Entry>, RelPath)> {
    let known = Known::of(person, pages, index);
    let tell = Teller { index, today: dates.today };
    Some((tell.lines(known.counted()), known.page?.0.clone()))
}

impl Performance {
    pub fn of(
        person: &RelPath,
        pages: &[Node],
        index: &RefIndex<'_>,
        cycles: &[Cycle<'_>],
        dates: Dates,
    ) -> Option<Performance> {
        let known = Known::of(person, pages, index);
        let tell = Teller { index, today: dates.today };
        let goes = |(due, (path, _)): &(Option<Date>, &Node)| Goes {
            path: Some(path.to_string()),
            said: tell.review_on(*due),
        };
        let (done, open): (Vec<_>, Vec<_>) = known.reviews.iter().partition(|(_, (_, page))| finished(page));
        let planned = open.iter().min_by_key(|(due, (path, _))| (due.is_none(), *due, path));
        let key = Subject::Person(person.to_string());
        let cycle = cycles.iter().find(|cycle| cycle.subject == key && !cycle.covered);
        let is_first = |on: Date| planned.is_none_or(|(due, _)| due.is_none_or(|due| on < due));
        let next = match cycle.filter(|cycle| is_first(cycle.date)) {
            Some(cycle) => Some(ReviewToCome {
                on: Goes { path: None, said: tell.review_on(Some(cycle.date)) },
                said: Some(format!("{}, no page yet", from_today(cycle.days))),
            }),
            None => planned.map(|review| ReviewToCome {
                on: goes(review),
                said: review.0.map(|due| from_today(due.days_since(dates.today))),
            }),
        };
        let evidence = known.lines.iter().map(|line| line.date).max().map(|last| {
            let count = known.counted().len();
            Counted {
                of: person.to_string(),
                said: match known.since {
                    None => format!("{count} saved"),
                    Some(since) if count == 0 => format!("None since {}", tell.review_on(Some(since))),
                    Some(since) => format!("{count} since {}", tell.review_on(Some(since))),
                },
                last: format!("last on {}", tell.dated(last)),
            }
        });
        let earlier: Vec<Goes> = done.iter().map(goes).collect();
        (next.is_some() || !earlier.is_empty() || evidence.is_some()).then_some(Performance { next, earlier, evidence })
    }
}

fn from_today(days: i64) -> String {
    if days == 0 { "Today".to_owned() } else { away(days) }
}
