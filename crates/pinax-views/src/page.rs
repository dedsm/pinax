mod meetings;
mod prepared;
mod reviews;
mod talks;

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_links::lint::Backlink;
use pinax_links::resolved::{Files, Link, To};
use pinax_meetings::evidence::is_review_or_evidence;
use pinax_meetings::meet::title;
use pinax_meetings::state::{is_series, is_under_a_series, meeting_of};
use pinax_pages::fields::{FIELDS, is_builtin};
use pinax_pages::milestones::{self, Milestone};
pub use pinax_pages::new::{DECISIONS, STATE};
use pinax_pages::page::{Page, Value, stem};
use pinax_pages::query::is_finished;
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::{Attention, Kind, ShapeTag, Status};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use self::meetings::{
    ALL_MEETINGS, Again, BECAUSE, DECISION_ADDED, MEETING_CLOSED, MeetingPage, MeetingPart, MeetsNext, NOTES_SAVED,
    NOTHING_DECIDED, NOTHING_OWED, Stage, TopicWritten, UNDONE, carried_over, ends_the_notes, held_there, is_open,
    is_prepared, named_in_words, no_meeting, no_topic, not_the_next, notes_changed, takes_a_topic, ticked, topic_added,
    unsaved_topic,
};
pub(crate) use self::prepared::stands_now;
pub use self::prepared::{
    DoneTold, MovedTold, NOTHING_NEW, NewsTold, OF_THIS_MEETING, Others, SINCE, SinceTold, Together, Undated,
};
pub use self::reviews::{
    Counted, Due, Entry, Goes, Group, GroupOf, OtherReview, Part, Performance, Review, ReviewToCome, Saved, Stands,
    asked_for, heading, person_of,
};
pub use self::talks::{
    AddsTopic, Coming, Met, Owing, Past, Promise, Regular, Talks, Unplanned, between, between_those_of,
};
use crate::words::{ago, capital, dated, due};
use crate::work::others::{how_often, next_on};
use crate::work::{PageKind, Under, said_of};

pub const MILESTONES: &str = milestones::SECTION;

/// What a page says of itself under its title, which its icon says too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum FactOf {
    Active,
    Blocked,
    Waiting,
    Done,
    Aside,
    Due,
    Late,
    Focus,
    Reference,
    Often,
    Next,
    Worked,
    Open,
    Finished,
    Frozen,
    Covers,
    About,
    Ahead,
    Today,
    Past,
    Held,
    On,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Fact {
    pub of: FactOf,
    pub said: String,
}

/// A day, as a page writes it and in words.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Day {
    pub on: String,
    pub said: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reached {
    pub done: usize,
    pub of: usize,
    pub next: Option<(Date, String)>,
}

#[derive(Clone, Copy, Debug)]
pub struct Dates {
    today: Date,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextStep {
    pub said: String,
    pub is_set: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detail {
    pub key: String,
    pub name: String,
    pub values: Vec<String>,
}

// D-101
pub fn shown_of(text: &str) -> Cow<'_, str> {
    milestones::uncoded(text)
}

pub(crate) fn kind_of(page: &Page) -> Option<Kind> {
    page.text("kind")?.parse().ok()
}

fn is_work(page: &Page) -> bool {
    matches!(kind_of(page), Some(Kind::Goal | Kind::Initiative | Kind::Project))
}

pub fn is_kept_with_a_meeting(page: &Page, index: &RefIndex<'_>) -> bool {
    !is_review_or_evidence(page) && is_under_a_series(page, index)
}

pub fn is_plain(node: &(RelPath, Page), index: &RefIndex<'_>) -> bool {
    is_kept_with_a_meeting(&node.1, index) && meeting_of(node, index).is_none()
}

pub fn is_owed(page: &Page) -> bool {
    ShapeTag::Person.on(page)
}

fn is_talked_with(page: &Page) -> bool {
    ShapeTag::Person.on(page) || is_series(page)
}

pub fn unsaid(page: &Page, pages: &[(RelPath, Page)], index: &RefIndex<'_>) -> BTreeSet<RelPath> {
    if !(is_talked_with(page) || is_under_a_series(page, index)) {
        return BTreeSet::new();
    }
    private_pages(pages)
}

pub fn private_pages(pages: &[(RelPath, Page)]) -> BTreeSet<RelPath> {
    pages.iter().filter(|(_, page)| is_review_or_evidence(page)).map(|(path, _)| path.clone()).collect()
}

pub fn names_one_of(pages: &BTreeSet<RelPath>, words: &str, files: &Files) -> bool {
    files.in_text(words).iter().any(|link| leads_to_one_of(pages, link, words))
}

pub fn leads_to_one_of(pages: &BTreeSet<RelPath>, link: &Link, words: &str) -> bool {
    match &link.to {
        To::File(path) => pages.contains(path),
        To::None | To::Several => {
            let written = words[link.at.clone()].trim_matches(['[', ']']);
            let to = written.split('|').next().unwrap_or(written);
            has_the_name_of_one_of(pages, to.trim_end_matches('\\'))
        }
    }
}

pub fn has_the_name_of_one_of(pages: &BTreeSet<RelPath>, to: &str) -> bool {
    let file = to.split(['#', '?']).next().unwrap_or(to).trim();
    let name = stem(file).to_lowercase();
    pages.iter().any(|path| stem(path.as_str()).to_lowercase() == name)
}

pub fn named<'a>(path: &'a RelPath, page: &'a Page) -> &'a str {
    if is_review_or_evidence(page) { stem(path.as_str()) } else { title(path, page) }
}

pub(crate) fn closed_by(words: &str) -> Option<(&str, Date)> {
    let (title, date) = words.trim_end().rsplit_once(" — ")?;
    (!title.trim().is_empty()).then_some((title, date.parse().ok()?))
}

pub fn titles(pages: &[(RelPath, Page)]) -> BTreeMap<RelPath, String> {
    let told = pages.iter().filter(|(_, page)| !is_review_or_evidence(page));
    told.map(|(path, page)| (path.clone(), title(path, page).to_owned())).collect()
}

fn persons<'a>(linked: &BTreeSet<RelPath>, pages: &'a [(RelPath, Page)]) -> Vec<&'a (RelPath, Page)> {
    let mut persons: Vec<_> =
        pages.iter().filter(|(path, page)| linked.contains(path) && ShapeTag::Person.on(page)).collect();
    persons.sort_by_key(|(path, page)| title(path, page).to_lowercase());
    persons
}

pub fn beside<'a>(
    kind: PageKind,
    linked: &BTreeSet<RelPath>,
    above: &[&RelPath],
    pages: &'a [(RelPath, Page)],
) -> Vec<&'a (RelPath, Page)> {
    match kind {
        PageKind::Person => Vec::new(),
        PageKind::Meeting => persons(linked, pages).into_iter().filter(|(path, _)| !above.contains(&path)).collect(),
        _ => persons(linked, pages),
    }
}

pub struct Mention {
    pub from: Backlink,
    pub said: Option<String>,
}

pub fn mentions(
    linking: Vec<Backlink>,
    shown: &BTreeSet<RelPath>,
    work: Option<&Under>,
    sentence: impl Fn(&Page) -> Option<String>,
) -> Vec<Mention> {
    let is_told = |from: &Backlink| {
        let is_shown = from.lines.is_empty() && shown.contains(&from.path);
        let is_listed = work.is_some_and(|work| work.lists(&from.path));
        !(is_shown || is_listed || from.page.as_ref().is_some_and(is_review_or_evidence))
    };
    let told = linking.into_iter().filter(is_told);
    told.map(|from| {
        let is_under = from.fields.iter().any(|field| field == "parent");
        let said = is_under.then(|| "Sits under this page".to_owned());
        Mention { said: said.or_else(|| sentence(from.page.as_ref()?)), from }
    })
    .collect()
}

impl Reached {
    pub fn of(milestones: &[Milestone]) -> Option<Reached> {
        let ahead = milestones.iter().filter(|milestone| !milestone.ticked);
        let dated = ahead.filter_map(|milestone| Some((milestone.dated?, milestone.text.clone())));
        let next = dated.min_by_key(|(date, _)| *date);
        let done = milestones.iter().filter(|milestone| milestone.ticked).count();
        (!milestones.is_empty()).then_some(Reached { done, of: milestones.len(), next })
    }

    pub fn is_next(&self, day: &Day) -> bool {
        self.next.as_ref().is_some_and(|(date, _)| date.to_string() == day.on)
    }
}

pub(crate) fn is_left_out(field: &str, page: &Page) -> bool {
    match field {
        "updated" => true,
        "created" => page.get("started").is_some_and(|started| !started.is_falsy()),
        "owner" => page.text("owner") == Some("me"),
        _ => false,
    }
}

pub(crate) fn in_details(field: &str) -> String {
    match field {
        "horizon" => "Time frame".to_owned(),
        "verified" => "Last checked".to_owned(),
        _ => capital(&field.replace('_', " ")),
    }
}

pub(crate) fn status_of(page: &Page) -> Option<(FactOf, &'static str)> {
    page.text("status")?.parse().ok().map(status_said)
}

pub(crate) fn status_said(status: Status) -> (FactOf, &'static str) {
    match status {
        Status::Active => (FactOf::Active, "Active"),
        Status::Blocked => (FactOf::Blocked, "Blocked"),
        Status::Idea | Status::Planned => (FactOf::Waiting, "Not started"),
        Status::Done => (FactOf::Done, "Done"),
        Status::Archived => (FactOf::Aside, "Set aside"),
    }
}

pub(crate) fn is_in_focus(page: &Page) -> bool {
    page.text("attention") == Some(Attention::Focus.name())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dated {
    pub on: Date,
    pub is_logged: bool,
}

impl Dates {
    pub fn new(today: Date) -> Dates {
        Dates { today }
    }

    pub fn day(self, date: Date) -> Day {
        Day { on: date.to_string(), said: dated(date, Some(self.today.year())) }
    }

    pub fn opening(self, words: &str) -> Option<(Day, usize)> {
        let (date, text) = milestones::dated(words)?;
        Some((self.day(date), words.len() - text.len()))
    }

    pub fn closing(self, words: &str) -> Option<(Day, usize)> {
        let (title, date) = closed_by(words)?;
        Some((self.day(date), title.len()))
    }

    pub fn verified(self, page: &Page) -> Option<String> {
        let date = page.text("verified")?.parse().ok()?;
        Some(format!("Checked {}", self.day(date).said))
    }

    pub fn changed(self, page: &Page, last: Dated, log: usize, told: &[Option<Date>]) -> Option<Date> {
        if !last.is_logged || told.len() == log {
            return Some(last.on);
        }
        let updated = page.text("updated").and_then(|updated| updated.parse().ok());
        let told = told.iter().copied().flatten().chain(updated);
        told.filter(|date| *date <= last.on).max()
    }

    pub fn facts(self, page: &Page, kind: PageKind, next: Option<Date>, worked: Option<Date>) -> Vec<Fact> {
        let fact = |of, said: &str| Fact { of, said: said.to_owned() };
        let mut facts = Vec::new();
        if is_work(page) {
            facts.extend(status_of(page).map(|(of, said)| fact(of, said)));
            let on = due_of(page).filter(|_| !is_finished(page));
            facts.extend(on.map(|on| {
                let of = if on < self.today { FactOf::Late } else { FactOf::Due };
                fact(of, &due(on, self.today))
            }));
            facts.extend((is_in_focus(page) && !is_finished(page)).then(|| fact(FactOf::Focus, "In focus")));
        }
        if is_talked_with(page) {
            let aside = status_of(page).filter(|(of, _)| *of != FactOf::Active);
            facts.extend(aside.map(|(of, said)| fact(of, said)));
        }
        if is_series(page) {
            facts.extend(how_often(page).map(|said| fact(FactOf::Often, &said)));
            let ahead = next.filter(|on| *on >= self.today);
            facts.extend(ahead.map(|on| fact(FactOf::Next, &next_on(on, self.today))));
        }
        facts.extend((kind == PageKind::Page).then(|| fact(FactOf::Reference, kind.name())));
        let how = if is_work(page) { "Worked on" } else { "Changed" };
        facts.extend(worked.map(|date| fact(FactOf::Worked, &format!("{how} {}", ago(self.today.days_since(date))))));
        facts
    }

    pub fn details(self, page: &Page, now: &Page, added: &BTreeSet<String>, is_parent_above: bool) -> Vec<Detail> {
        if is_talked_with(page) {
            return Vec::new();
        }
        let is_shown = |name: &str| match name {
            _ if is_left_out(name, now) => false,
            "next" | "summary" => false,
            "kind" => kind_of(page).is_none(),
            "status" => !is_work(page) || status_of(page).is_none(),
            "due" => due_of(page).is_none() || !is_work(page) && !is_finished(page),
            "attention" => !(is_work(page) && is_in_focus(page)),
            "parent" => !is_parent_above,
            _ => true,
        };
        let held = fields(page, added).into_iter().filter(|field| is_shown(&field.name));
        held.map(|Held { name, values }| Detail {
            values: values.iter().map(|value| self.worded(&name, value, page)).collect(),
            name: in_details(&name),
            key: name,
        })
        .collect()
    }

    fn worded(self, name: &str, value: &str, page: &Page) -> String {
        match (name, status_of(page)) {
            ("status", Some((_, said))) => said.to_owned(),
            ("attention" | "horizon", _) => capital(value),
            _ => value.parse().map_or_else(|_| value.to_owned(), |date| self.day(date).said),
        }
    }
}

fn due_of(page: &Page) -> Option<Date> {
    page.text("due")?.parse().ok()
}

pub fn summary(page: &Page) -> Option<String> {
    said_of(page, "summary")
}

pub fn next_step(page: &Page) -> Option<NextStep> {
    match said_of(page, "next") {
        Some(said) => Some(NextStep { said, is_set: true }),
        None if is_work(page) && !is_finished(page) => {
            Some(NextStep { said: "No next step is set".to_owned(), is_set: false })
        }
        None => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub name: String,
    pub values: Vec<String>,
}

pub fn fields(page: &Page, added: &BTreeSet<String>) -> Vec<Held> {
    let own = FIELDS.iter().filter(|field| field.name != "title" && field.allowed_on(page)).map(|field| field.name);
    let mut named: Vec<&str> = own.collect();
    for key in page.order().iter().filter(|key| added.contains(*key) && !is_builtin(key)) {
        if !named.contains(&key.as_str()) {
            named.push(key);
        }
    }
    named.into_iter().filter_map(|name| Some(Held { name: name.to_owned(), values: said(page.get(name)?)? })).collect()
}

fn said(value: &Value) -> Option<Vec<String>> {
    let values = match value {
        Value::Text(text) => vec![text.clone()],
        Value::List(items) => items.clone(),
    };
    (!value.is_falsy()).then_some(values)
}

#[cfg(test)]
mod tests {
    use pinax_pages::frontmatter::parse;

    use super::*;

    fn page(fields: &str) -> Page {
        parse(&format!("---\ntitle: A\n{fields}\n---\n")).expect("a page")
    }

    fn dates() -> Dates {
        Dates::new("2026-12-09".parse().expect("a date"))
    }

    #[test]
    fn what_a_page_says_under_its_title_follows_its_kind_and_status() {
        let said = |fields: &str, worked: Option<&str>| -> Vec<String> {
            let worked = worked.map(|date| date.parse().expect("a date"));
            let node = (RelPath::new("projects/a.md").expect("a path"), page(fields));
            let kind = PageKind::of(&node, &RefIndex::of(&[]));
            dates().facts(&page(fields), kind, None, worked).into_iter().map(|fact| fact.said).collect()
        };
        for (fields, worked, facts) in [
            (
                "kind: project\nstatus: active\ndue: 2026-12-08",
                Some("2026-12-08"),
                &["Active", "1 day late", "Worked on yesterday"][..],
            ),
            (
                "kind: goal\nstatus: idea\ndue: 2026-12-09\nattention: focus",
                Some("2026-12-10"),
                &["Not started", "Due 9 December", "In focus", "Worked on today"],
            ),
            ("kind: goal\nstatus: done\ndue: 2026-12-01", None, &["Done"]),
            ("kind: project\nstatus: strange\ndue: soon", None, &[]),
            (
                "kind: area\nstatus: active\ndue: 2026-12-20\nattention: focus",
                Some("2026-11-01"),
                &["Changed 38 days ago"],
            ),
            ("kind: resource\nstatus: active\ntags: [org]", None, &[]),
            ("kind: resource\nstatus: active", None, &["Reference"]),
            ("kind: resource\nstatus: active\ntags: [person]\ncadence: 2w", None, &[]),
            ("kind: resource\nstatus: archived\ntags: [series]\ncadence: 2w", None, &["Set aside", "Every two weeks"]),
        ] {
            assert_eq!(said(fields, worked), facts, "{fields}");
        }
    }

    #[test]
    fn the_day_a_page_changed_is_the_last_one_told_when_a_line_of_its_log_is_not() {
        let on = |date: &str| date.parse::<Date>().expect("a date");
        let told = |log: &[&str]| log.iter().map(|date| Some(on(date))).chain([None]).collect::<Vec<Option<Date>>>();
        let last = |is_logged| Dated { on: on("2026-12-07"), is_logged };
        let changed = |fields: &str, log: &[&str]| dates().changed(&page(fields), last(true), 9, &told(log));
        let updated = "kind: resource\nstatus: active\nupdated: 2026-12-02";
        assert_eq!(changed(updated, &["2026-12-05", "2026-11-01"]), Some(on("2026-12-05")));
        assert_eq!(changed(updated, &["2026-11-01"]), Some(on("2026-12-02")));
        assert_eq!(changed(updated, &["2026-12-08"]), Some(on("2026-12-02")), "none after the clock's own");
        assert_eq!(changed("kind: resource\nstatus: active", &[]), None);
        let whole = |is_logged, log| dates().changed(&page(updated), last(is_logged), log, &told(&[]));
        assert_eq!(whole(true, 1), Some(on("2026-12-07")), "every line is told");
        assert_eq!(whole(false, 9), Some(on("2026-12-07")), "the page itself changed");
    }

    #[test]
    fn the_persons_beside_a_page_are_those_it_links_to_and_its_kind_shows() {
        let person = |name: &str| {
            let path = RelPath::new(&format!("resources/{name}.md")).expect("a path");
            (path, page("kind: resource\nstatus: active\ntags: [person]"))
        };
        let pages = [person("pat"), person("sam"), person("ann")];
        let linked = pages[..2].iter().map(|(path, _)| path.clone()).collect();
        let shown = |kind| {
            let persons = beside(kind, &linked, &[&pages[0].0], &pages);
            persons.into_iter().map(|(path, _)| path.as_str()).collect::<Vec<_>>()
        };
        assert_eq!(shown(PageKind::Person), Vec::<&str>::new());
        assert_eq!(shown(PageKind::Meeting), ["resources/sam.md"]);
        assert_eq!(shown(PageKind::Page), ["resources/pat.md", "resources/sam.md"]);
    }

    #[test]
    fn a_day_is_read_at_the_start_of_a_milestone_and_at_the_end_of_a_decision() {
        let read = |found: Option<(Day, usize)>| found.map(|(day, at)| (day.said, at));
        assert_eq!(read(dates().opening("2027-01-05 — a")), Some(("5 January 2027".to_owned(), 15)));
        assert_eq!(read(dates().opening("2026-13-05 — a")), None);
        assert_eq!(read(dates().closing("a — b — 2026-12-01")), Some(("1 December".to_owned(), 7)));
        for none in ["2026-12-01", " — 2026-12-01", "a - 2026-12-01", "a — 2026-12-01 or so"] {
            assert_eq!(read(dates().closing(none)), None, "{none:?}");
        }
    }

    #[test]
    fn what_is_said_elsewhere_is_not_a_detail() {
        let told = |fields: &str, is_parent_above: bool| -> Vec<(String, String)> {
            let details = dates().details(&page(fields), &page(fields), &BTreeSet::new(), is_parent_above);
            details.into_iter().map(|detail| (detail.name, detail.values.join("+"))).collect()
        };
        let pair = |name: &str, value: &str| (name.to_owned(), value.to_owned());
        let held = "status: active\nattention: focus\nnext: a\ndue: 2026-12-20\nparent: \"[[b]]\"\nupdated: 2025-12-01";
        assert_eq!(told(&format!("kind: project\n{held}"), true), []);
        assert_eq!(
            told(&format!("kind: area\n{held}"), false),
            [pair("Status", "Active"), pair("Attention", "Focus"), pair("Due", "20 December"), pair("Parent", "[[b]]"),]
        );
        assert_eq!(
            told("kind: project\nstatus: strange\ndue: soon", false),
            [pair("Status", "strange"), pair("Due", "soon")],
            "what Pinax cannot read is said nowhere else"
        );
        assert_eq!(told("kind: odd\nstatus: done\ndue: 2026-12-01", false)[0], pair("Kind", "odd"));
        assert_eq!(told("kind: project\nstatus: done\ndue: 2026-12-01", false), []);
    }

    fn at(path: &str, fields: &str) -> (RelPath, Page) {
        (RelPath::new(path).expect("a path"), page(fields))
    }

    #[test]
    fn a_review_or_evidence_is_named_by_its_stem_and_mentions_no_page() {
        let review = at("resources/n-1.md", "kind: resource\ntags: [perf-review]");
        let evidence = at("resources/n-2.md", "kind: resource\ntags: [evidence]");
        let plain = at("projects/p.md", "kind: project");
        for ((path, page), name, is_told) in [(&review, "n-1", false), (&evidence, "n-2", false), (&plain, "A", true)] {
            assert_eq!(named(path, page), name);
            assert_eq!(titles(&[(path.clone(), page.clone())]).contains_key(path), is_told);
        }
        let from = |(path, page): &(RelPath, Page), fields: &[&str]| Backlink {
            path: path.clone(),
            page: Some(page.clone()),
            fields: fields.iter().map(|&field| field.to_owned()).collect(),
            lines: Vec::new(),
        };
        let linking =
            vec![from(&review, &[]), from(&plain, &["parent"]), from(&evidence, &["parent"]), from(&plain, &["org"])];
        let told = mentions(linking, &BTreeSet::new(), None, |_| Some("Said.".to_owned()));
        let said: Vec<_> = told.iter().map(|mention| mention.said.as_deref()).collect();
        assert_eq!(said, [Some("Sits under this page"), Some("Said.")]);
    }

    #[test]
    fn the_persons_linked_stand_by_title() {
        let person = |path: &str, title: &str| {
            let text = format!("---\ntitle: {title}\nkind: resource\ntags: [person]\n---\n");
            (RelPath::new(path).expect("a path"), parse(&text).expect("a page"))
        };
        let pages = [
            person("resources/a.md", "Zed"),
            person("resources/b.md", "ann"),
            person("resources/c.md", "Bob"),
            at("projects/p.md", "kind: project"),
        ];
        let linked =
            pages.iter().map(|(path, _)| path.clone()).filter(|path| path.as_str() != "resources/c.md").collect();
        let found: Vec<&str> = persons(&linked, &pages).iter().map(|(path, _)| path.as_str()).collect();
        assert_eq!(found, ["resources/b.md", "resources/a.md"]);
    }
}
