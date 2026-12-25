use std::collections::{BTreeMap, BTreeSet};

use data_encoding::BASE64URL_NOPAD;
use pinax_kernel::date::{Date, LocalDateTime};
use pinax_kernel::difflib::changes;
use pinax_kernel::relpath::RelPath;
use pinax_links::region;
use pinax_links::resolved::{Files, Link, To};
use pinax_meetings::evidence::{Subject, is_evidence, is_review_or_evidence, subject_key};
use pinax_meetings::meet::title;
use pinax_pages::frontmatter::parse;
use pinax_pages::page::{Page, Value, stem};
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::ShapeTag;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::page::{is_in_focus, status_of};
use crate::words::{capital, dated};
use crate::work::PageKind;

pub const TITLE: &str = "What changed";

pub const NOT_COMPARED: &str = "It cannot be compared with what you saw";

const NEVER_NEWS: [&str; 8] =
    ["updated", "created", "started", "finished", "verified", "review_cycle", "review_anchor", "owed_alert_days"];

pub fn is_never_news(field: &str) -> bool {
    NEVER_NEWS.contains(&field)
}

const FIRST: usize = 3;

const FORTNIGHT: i64 = 14;

const TARGET: &str = "\0";

/// What changed since it was seen: the pages with news, and, folded, those worked on lately that have none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ChangedWords {
    pub title: String,
    pub says: Option<String>,
    pub unseen: Unseen,
    pub seen: AlreadySeen,
}

/// The pages with news: `all` marks them all as seen, and `none` is said when there is none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Unseen {
    pub name: String,
    pub all: String,
    pub none: String,
    pub rows: Vec<UnseenRow>,
}

/// A page with news: its words, how many `more` there are, when it changed, and the version that the row tells of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct UnseenRow {
    pub title: String,
    pub path: String,
    pub kind: PageKind,
    pub words: Vec<String>,
    pub more: Option<String>,
    pub when: String,
    pub version: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AlreadySeen {
    pub name: String,
    pub says: String,
    pub rows: Vec<SeenRow>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SeenRow {
    pub title: String,
    pub path: String,
    pub kind: PageKind,
    pub when: String,
}

/// What the side bar says of what changed: how many pages have news, unless the store cannot be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ChangedEntry {
    pub name: String,
    pub count: Option<usize>,
}

impl ChangedEntry {
    pub fn of(count: Option<usize>) -> ChangedEntry {
        ChangedEntry { name: TITLE.to_owned(), count }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Field(String),
    Introduction,
    Section(String, usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct News {
    pub part: Part,
    pub said: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    New,
    Changed,
    NotCompared,
    News { of: Vec<News>, lines: Vec<String> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    NotCommitted,
    At(LocalDateTime),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub title: String,
    pub kind: PageKind,
}

pub struct AsSeen {
    path: RelPath,
    pub page: Page,
    pub body: String,
}

pub struct Heading {
    pub at: usize,
    pub name: String,
}

pub struct Parts {
    pub from: usize,
    pub headings: Vec<Heading>,
}

pub struct Reads<'a> {
    pub files: &'a Files,
    pub parts: &'a dyn Fn(&str, &str) -> Parts,
    pub today: Date,
}

pub struct Current<'a> {
    pub path: &'a RelPath,
    pub bytes: &'a [u8],
    pub page: Option<&'a Page>,
    pub lines: &'a [String],
    pub keys: &'a [String],
}

pub struct Before<'a> {
    pub is_same: bool,
    pub text: Option<&'a [u8]>,
    pub lines: &'a [String],
    pub is_apart: bool,
}

pub struct Compared {
    pub told: Told,
    pub was: Option<AsSeen>,
}

pub struct Apart(BTreeSet<String>);

impl Apart {
    pub fn of<'p>(pages: impl IntoIterator<Item = (&'p RelPath, Option<bool>, Option<&'p Page>)>) -> Apart {
        let is_apart = |was: Option<bool>, now: Option<&Page>| {
            was == Some(true) || now.is_some_and(is_review_or_evidence) || (was, now) == (None, None)
        };
        let apart = pages.into_iter().filter(|(_, was, now)| is_apart(*was, *now));
        Apart(apart.map(|(path, _, _)| stem(path.as_str()).to_owned()).collect())
    }

    fn is_named(&self, line: &str, files: &Files) -> bool {
        targets(line, files).iter().any(|(target, link)| match &link.to {
            To::File(to) => self.0.contains(stem(to.as_str())),
            To::None | To::Several => self.0.contains(stem(target.split('#').next().unwrap_or_default().trim())),
        })
    }
}

impl Compared {
    pub fn is_compared(&self) -> bool {
        match self.told {
            Told::NotCompared => false,
            Told::Changed => self.was.is_some(),
            Told::New | Told::News { .. } => true,
        }
    }

    pub fn of(
        now: &Current<'_>,
        before: Option<Before<'_>>,
        apart: &Apart,
        listed: &[RelPath],
        reads: &Reads<'_>,
    ) -> Compared {
        let Some(before) = before else { return Compared { told: Told::New, was: None } };
        let unseen = unseen_lines(before.lines, now.keys, listed).into_iter().map(|at| now.lines[at].clone());
        let lines: Vec<String> = unseen.filter(|line| !apart.is_named(line, reads.files)).collect();
        if before.is_same && lines.is_empty() {
            return Compared { told: Told::News { of: Vec::new(), lines }, was: None };
        }
        let is_apart = before.is_apart || is_told_apart(now.page);
        let Some(text) = before.text else {
            return Compared { told: if is_apart { Told::Changed } else { Told::NotCompared }, was: None };
        };
        let was = as_seen(text, now, reads);
        let of = match (&was, now.page) {
            _ if before.is_same => Vec::new(),
            (Some(was), Some(page)) => was.news(page, reads),
            _ => return Compared { told: Told::Changed, was: None },
        };
        let told = Told::News { of, lines };
        let is_news = told.is_news();
        Compared { told: if is_apart && is_news { Told::Changed } else { told }, was: was.filter(|_| is_news) }
    }
}

fn as_seen(was: &[u8], now: &Current<'_>, reads: &Reads<'_>) -> Option<AsSeen> {
    AsSeen::of(now.path, std::str::from_utf8(was).ok()?, std::str::from_utf8(now.bytes).ok()?, reads)
}

pub enum Committed<'a> {
    AsItIs,
    Never,
    Other(&'a [u8]),
}

pub fn is_uncommitted(
    told: &Told,
    now: &Current<'_>,
    page: &Committed<'_>,
    log: &BTreeSet<String>,
    reads: &Reads<'_>,
) -> bool {
    if let Told::News { lines, .. } = told
        && lines.iter().any(|line| !log.contains(line))
    {
        return true;
    }
    let old = match page {
        Committed::AsItIs => return false,
        Committed::Never => return true,
        Committed::Other(old) => as_seen(old, now, reads),
    };
    let Some((was, page)) = old.zip(now.page) else { return true };
    let since: BTreeSet<Part> = was.news(page, reads).into_iter().map(|news| news.part).collect();
    match told {
        Told::New => true,
        Told::Changed | Told::NotCompared => !since.is_empty(),
        Told::News { of, .. } => of.iter().any(|news| since.contains(&news.part)),
    }
}

fn short(text: &str) -> String {
    BASE64URL_NOPAD.encode(&Sha256::digest(text)[..6])
}

fn targets<'t>(text: &'t str, files: &Files) -> Vec<(&'t str, Link)> {
    let inner = |link: &Link| {
        let inner = text[link.at.clone()].trim_start_matches('[').trim_end_matches(']');
        inner.split_once('|').map_or(inner, |(target, _)| target)
    };
    files.in_text(text).into_iter().map(|link| (inner(&link), link)).collect()
}

fn with_targets(text: &str, links: &[(&str, Link)], named: impl Fn(usize, &str) -> String) -> String {
    let mut said = String::with_capacity(text.len());
    let mut from = 0;
    for (nth, (target, link)) in links.iter().enumerate() {
        let at = link.at.start + text[link.at.clone()].find(target).unwrap_or_default();
        said.push_str(&text[from..at]);
        said.push_str(&named(nth, target));
        from = at + target.len();
    }
    said.push_str(&text[from..]);
    said
}

pub fn line_key(line: &str, files: &Files) -> String {
    let links = targets(line, files);
    let words = short(&folded(&with_targets(line, &links, |_, _| TARGET.to_owned())));
    std::iter::once(words).chain(links.iter().map(|(target, _)| short(target.trim()))).collect::<Vec<_>>().join(":")
}

fn followed(was: &str, now: &str, stands: &BTreeSet<String>) -> bool {
    let (mut was, mut now) = (was.split(':'), now.split(':'));
    if was.next() != now.next() || was.clone().count() != now.clone().count() {
        return false;
    }
    was.zip(now).all(|(was, now)| was == now || !stands.contains(was) && stands.contains(now))
}

fn unseen_lines(seen: &[String], now: &[String], listed: &[RelPath]) -> Vec<usize> {
    let mut left: Vec<&String> = seen.iter().collect();
    let mut take = |is: &dyn Fn(&String) -> bool| left.iter().position(|key| is(key)).map(|at| left.swap_remove(at));
    let unmatched: Vec<usize> = (0..now.len()).filter(|&at| take(&|key| *key == now[at]).is_none()).collect();
    if unmatched.is_empty() || seen.is_empty() {
        return unmatched;
    }
    let named = |path: &RelPath| {
        let whole = path.as_str().strip_suffix(".md").unwrap_or(path.as_str()).to_owned();
        [short(stem(path.as_str())), short(&whole), short(path.as_str())]
    };
    let stands: BTreeSet<String> = listed.iter().flat_map(named).collect();
    unmatched.into_iter().filter(|&at| take(&|key| followed(key, &now[at], &stands)).is_none()).collect()
}

fn folded(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_a_move(was: &Link, now: &Link) -> bool {
    was.to == To::None && now.to != To::None
}

fn settled(was: &str, now: &str, files: &Files) -> String {
    let lines = |text: &str| text.split_inclusive('\n').map(str::to_owned).collect::<Vec<_>>();
    let (old, new) = (lines(was), lines(now));
    let blank = |lines: &[String]| -> Vec<String> {
        let blank = |line: &String| with_targets(line, &targets(line, files), |_, _| TARGET.to_owned());
        lines.iter().map(blank).collect()
    };
    let mut beside: BTreeMap<usize, usize> = BTreeMap::new();
    let (mut from, mut to) = (0, 0);
    let ends = std::iter::once((old.len()..old.len(), new.len()..new.len()));
    for (gone, added) in changes(&blank(&old), &blank(&new)).into_iter().chain(ends) {
        beside.extend((from..gone.start).zip(to..added.start));
        (from, to) = (gone.end, added.end);
    }
    let mut moved: BTreeMap<String, String> = BTreeMap::new();
    for (at, on) in &beside {
        for ((was, link), (now, other)) in targets(&old[*at], files).iter().zip(targets(&new[*on], files)) {
            if is_a_move(link, &other) {
                moved.entry((*was).to_owned()).or_insert_with(|| now.to_owned());
            }
        }
    }
    let line = |(at, line): (usize, &String)| {
        let links = targets(line, files);
        let same = beside.get(&at).map(|on| targets(&new[*on], files)).unwrap_or_default();
        with_targets(line, &links, |nth, target| match (same.get(nth), moved.get(target)) {
            (Some((now, link)), _) if is_a_move(&links[nth].1, link) => (*now).to_owned(),
            (None, Some(now)) => now.clone(),
            _ => target.to_owned(),
        })
    };
    old.iter().enumerate().map(line).collect()
}

struct Section<'t> {
    name: String,
    nth: usize,
    text: &'t str,
}

fn sections<'t>(body: &'t str, title: &str, reads: &Reads<'_>) -> (&'t str, &'t str, Vec<Section<'t>>) {
    let Parts { from: past, headings } = (reads.parts)(body, title);
    let starts: Vec<(usize, String)> = headings.into_iter().map(|heading| (heading.at, heading.name)).collect();
    let ends = starts.iter().skip(1).map(|(at, _)| *at).chain([body.len()]).collect::<Vec<_>>();
    let introduction = &body[past..starts.first().map_or(body.len(), |(at, _)| *at)];
    let mut told: BTreeMap<String, usize> = BTreeMap::new();
    let section = |((at, name), end): ((usize, String), usize)| {
        let nth = told.entry(name.clone()).or_default();
        *nth += 1;
        Section { name, nth: *nth, text: &body[at..end] }
    };
    (&body[..past], introduction, starts.into_iter().zip(ends).map(section).collect())
}

fn as_read(text: &str) -> String {
    folded(&region::blank(text))
}

fn paragraphs(text: &str) -> Vec<&str> {
    text.split_inclusive("\n\n").collect()
}

fn as_it_reads_now(was: &str, now: &str) -> String {
    if as_read(was) == as_read(now) {
        return now.to_owned();
    }
    let was = regions_of(was, now);
    let known: BTreeMap<String, &str> = paragraphs(now).into_iter().rev().map(|text| (folded(text), text)).collect();
    paragraphs(&was).into_iter().map(|text| known.get(&folded(text)).copied().unwrap_or(text)).collect()
}

fn regions_of(was: &str, now: &str) -> String {
    let mut fresh = region::spans(now).into_iter().map(|at| &now[at]);
    let mut said = String::with_capacity(was.len());
    let mut from = 0;
    for at in region::spans(was) {
        said.push_str(&was[from..at.start]);
        said.push_str(fresh.next().unwrap_or(&was[at.clone()]));
        from = at.end;
    }
    said.push_str(&was[from..]);
    said
}

fn values(value: Option<&Value>) -> Vec<String> {
    match value {
        None => Vec::new(),
        Some(Value::Text(text)) => {
            let text = folded(text);
            let listed = text.strip_prefix('[').and_then(|rest| rest.strip_suffix(']'));
            match listed.filter(|listed| !listed.starts_with('[')) {
                Some(listed) => listed.split(',').map(folded).filter(|item| !item.is_empty()).collect(),
                None if text.is_empty() => Vec::new(),
                None => vec![text],
            }
        }
        Some(Value::List(items)) => items.iter().map(|item| folded(item)).collect(),
    }
}

impl AsSeen {
    pub fn of(path: &RelPath, was: &str, now: &str, reads: &Reads<'_>) -> Option<AsSeen> {
        let files = reads.files;
        let mut page = parse(&settled(was, now, files))?;
        let now = parse(now)?;
        let body = page.body().to_owned();
        let link = |key: &str, page: &Page| files.in_field(key, page.text(key)?).pop();
        let is_moved = |key: &str, page: &Page| {
            link(key, page).zip(link(key, &now)).is_some_and(|(was, now)| is_a_move(&was, &now))
        };
        let keys: Vec<String> = page.order().iter().chain(now.order()).cloned().collect();
        for key in keys {
            let is_same =
                is_never_news(&key) || values(page.get(&key)) == values(now.get(&key)) || is_moved(&key, &page);
            match now.get(&key) {
                Some(value) if is_same => page.set(&key, value.clone()),
                None if is_same => {
                    page.remove(&key);
                }
                _ => {}
            }
        }
        let (titled, opening, was) = sections(&body, title(path, &page), reads);
        let (_, fresh, held) = sections(now.body(), title(path, &now), reads);
        let text = |section: &Section<'_>| {
            let same = held.iter().find(|now| (&now.name, now.nth) == (&section.name, section.nth));
            same.map_or_else(|| section.text.to_owned(), |now| as_it_reads_now(section.text, now.text))
        };
        let body = titled.to_owned() + &as_it_reads_now(opening, fresh) + &was.iter().map(text).collect::<String>();
        Some(AsSeen { path: path.clone(), page, body })
    }

    fn news(&self, now: &Page, reads: &Reads<'_>) -> Vec<News> {
        let field = |name: &str| (values(self.page.get(name)) != values(now.get(name))).then(|| name.to_owned());
        let said = |name: String, said: String| News { part: Part::Field(name), said };
        let changed = |name: &str| format!("{} changed", capital(&name.replace('_', " ")));
        let first = [
            field("status").map(|name| {
                let words = status_of(now).map(|(_, words)| format!("Now {}", words.to_lowercase()));
                let words = words.unwrap_or_else(|| changed(&name));
                said(name, words)
            }),
            field("due").map(|name| {
                let on = |page: &Page| page.text("due").filter(|due| !due.trim().is_empty()).map(str::parse::<Date>);
                let day = |on| dated(on, Some(reads.today.year()));
                let words = match (on(&self.page), on(now)) {
                    (None, Some(Ok(on))) => format!("Due {}", day(on)),
                    (Some(_), Some(Ok(on))) => format!("The date moved to {}", day(on)),
                    (Some(_), None) => "The date was taken away".to_owned(),
                    _ => changed(&name),
                };
                said(name, words)
            }),
            field("next").map(|name| said(name, "The next step changed".to_owned())),
            field("attention").map(|name| {
                let words = match (is_in_focus(&self.page), is_in_focus(now)) {
                    (false, true) => "Put in focus".to_owned(),
                    (true, false) => "Taken out of focus".to_owned(),
                    _ => changed(&name),
                };
                said(name, words)
            }),
        ];
        let is_said = |key: &&String| !["status", "due", "next", "attention"].contains(&key.as_str());
        let mut others: Vec<&String> = Vec::new();
        for key in now.order().iter().chain(self.page.order()).filter(is_said) {
            if !others.contains(&key) {
                others.push(key);
            }
        }
        let others = others.into_iter().filter_map(|key| field(key)).map(|name| {
            let words = changed(&name);
            said(name, words)
        });
        let mut news: Vec<News> = first.into_iter().flatten().collect();
        news.extend(self.of_the_text(now, reads));
        news.extend(others);
        news
    }

    fn of_the_text(&self, page: &Page, reads: &Reads<'_>) -> Vec<News> {
        let (_, introduction, was) = sections(&self.body, title(&self.path, &self.page), reads);
        let (_, fresh, now) = sections(page.body(), title(&self.path, page), reads);
        let mut news = Vec::new();
        if as_read(introduction) != as_read(fresh) {
            news.push(News { part: Part::Introduction, said: "The introduction changed".to_owned() });
        }
        let key = |section: &Section<'_>| (section.name.clone(), section.nth);
        let told = |section: &Section<'_>, how: &str| News {
            part: Part::Section(section.name.clone(), section.nth),
            said: format!("{} {how}", plainly(&section.name, reads.files)),
        };
        let stays = |section: &&Section<'_>| now.iter().any(|now| key(now) == key(section));
        let mut removed: BTreeMap<Option<(String, usize)>, Vec<News>> = BTreeMap::new();
        let mut after = None;
        for section in &was {
            if stays(&section) {
                after = Some(key(section));
            } else {
                removed.entry(after.clone()).or_default().push(told(section, "was removed"));
            }
        }
        news.extend(removed.remove(&None).unwrap_or_default());
        for section in &now {
            match was.iter().find(|was| key(was) == key(section)) {
                None => news.push(told(section, "was added")),
                Some(was) if as_read(was.text) != as_read(section.text) => news.push(told(section, "changed")),
                Some(_) => {}
            }
            news.extend(removed.remove(&Some(key(section))).unwrap_or_default());
        }
        news
    }
}

fn plainly(name: &str, files: &Files) -> String {
    let mut said = String::new();
    let mut from = 0;
    for link in files.in_text(name) {
        said.push_str(&name[from..link.at.start]);
        said.push_str(&link.shown);
        from = link.at.end;
    }
    said.push_str(&name[from..]);
    said.replace(['`', '*'], "")
}

pub fn is_told_apart(page: Option<&Page>) -> bool {
    page.is_none_or(is_review_or_evidence)
}

pub fn has_history_told(page: &Page) -> bool {
    !ShapeTag::Person.on(page)
}

impl Named {
    pub fn of(node: Option<&(RelPath, Page)>, was: Option<&Page>, was_apart: bool, index: &RefIndex<'_>) -> Named {
        let apart = |page: &Page| {
            let title = match subject_key(page, index) {
                _ if is_evidence(page) => "Evidence",
                Subject::Me => "Your review",
                Subject::Person(_) => "A review",
            };
            Named { title: title.to_owned(), kind: PageKind::Review }
        };
        let unread = || Named { title: "A page that cannot be read".to_owned(), kind: PageKind::Page };
        let Some((path, page)) = node else { return unread() };
        match was.filter(|page| is_review_or_evidence(page)) {
            _ if is_review_or_evidence(page) => apart(page),
            Some(was) => apart(was),
            None if was_apart => unread(),
            None => {
                Named { title: title(path, page).to_owned(), kind: PageKind::of(&(path.clone(), page.clone()), index) }
            }
        }
    }
}

impl Told {
    pub fn is_news(&self) -> bool {
        !matches!(self, Told::News { of, lines } if of.is_empty() && lines.is_empty())
    }

    fn words(&self, tells_lines: bool) -> Vec<String> {
        match self {
            Told::New => vec!["A new page".to_owned()],
            Told::Changed => vec!["It changed".to_owned()],
            Told::NotCompared => vec![NOT_COMPARED.to_owned()],
            Told::News { of, lines } => {
                let history = match lines.as_slice() {
                    [] => None,
                    [line] if tells_lines => Some(format!("History has a new line: {line}")),
                    [_] => Some("History has a new line".to_owned()),
                    lines => Some(format!("History has {} new lines", lines.len())),
                };
                let is_first = |news: &&News| match &news.part {
                    Part::Field(name) => ["status", "due", "next", "attention"].contains(&name.as_str()),
                    Part::Introduction | Part::Section(..) => true,
                };
                let (first, others): (Vec<&News>, Vec<&News>) = of.iter().partition(is_first);
                let said = |news: Vec<&News>| news.into_iter().map(|news| news.said.clone()).collect::<Vec<_>>();
                said(first).into_iter().chain(history).chain(said(others)).collect()
            }
        }
    }
}

fn day(on: Date, today: Date) -> String {
    match today.days_since(on) {
        0 => "today".to_owned(),
        1 => "yesterday".to_owned(),
        _ => dated(on, Some(today.year())),
    }
}

impl When {
    fn said(self, today: Date) -> String {
        match self {
            When::NotCommitted => "not committed yet".to_owned(),
            When::At(at) if (0..=1).contains(&today.days_since(at.date())) => {
                format!("{}, {:02}:{:02}", day(at.date(), today), at.hour(), at.minute())
            }
            When::At(at) => day(at.date(), today),
        }
    }

    fn order(self) -> (bool, std::cmp::Reverse<Option<LocalDateTime>>) {
        match self {
            When::NotCommitted => (false, std::cmp::Reverse(None)),
            When::At(at) => (true, std::cmp::Reverse(Some(at))),
        }
    }
}

pub struct Row {
    pub path: RelPath,
    pub named: Named,
    pub told: Told,
    pub tells_lines: bool,
    pub when: When,
    pub version: String,
}

impl ChangedWords {
    pub fn of(mut rows: Vec<Row>, lately: Vec<(RelPath, Named, Date)>, today: Date) -> ChangedWords {
        rows.sort_by_cached_key(|row| (row.when.order(), row.named.title.to_lowercase(), row.path.clone()));
        let row = |row: Row| {
            let mut words = row.told.words(row.tells_lines);
            let more = words.len().saturating_sub(FIRST);
            words.truncate(FIRST);
            UnseenRow {
                title: row.named.title,
                path: row.path.to_string(),
                kind: row.named.kind,
                words,
                more: (more > 0).then(|| format!("and {more} more")),
                when: row.when.said(today),
                version: row.version,
            }
        };
        let unseen: BTreeSet<&RelPath> = rows.iter().map(|row| &row.path).collect();
        let is_told = |(path, named, on): &(RelPath, Named, Date)| {
            !unseen.contains(path) && named.kind != PageKind::Review && today.days_since(*on) <= FORTNIGHT
        };
        let mut lately: Vec<_> = lately.into_iter().filter(is_told).collect();
        lately
            .sort_by_cached_key(|(path, named, on)| (std::cmp::Reverse(*on), named.title.to_lowercase(), path.clone()));
        let seen = |(path, named, on): (RelPath, Named, Date)| SeenRow {
            title: named.title,
            path: path.to_string(),
            kind: named.kind,
            when: day(on, today),
        };
        ChangedWords {
            title: TITLE.to_owned(),
            says: (!rows.is_empty())
                .then(|| "Open a page to see what is new on it. Once you leave it, it counts as seen.".to_owned()),
            unseen: Unseen {
                name: "Not seen yet".to_owned(),
                all: "Mark all as seen".to_owned(),
                none: "Nothing is new since you last looked.".to_owned(),
                rows: rows.into_iter().map(row).collect(),
            },
            seen: AlreadySeen {
                name: "Already seen".to_owned(),
                says: "The last two weeks, your own changes too".to_owned(),
                rows: lately.into_iter().map(seen).collect(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn files() -> Files {
        Files::of(&["projects/port.md", "projects/yard.md", "projects/quay.md"].map(path))
    }

    fn page(fields: &str, body: &str) -> String {
        format!("---\ntitle: A\n{fields}---\n\n# A\n\n{body}")
    }

    fn parts(body: &str, title: &str) -> Parts {
        let titled = format!("\n# {title}\n");
        let from = if body.starts_with(&titled) { titled.len() } else { 0 };
        let mut at = 0;
        let mut found = Vec::new();
        for line in body.split_inclusive('\n') {
            found.extend(line.strip_prefix("## ").map(|name| Heading { at, name: name.trim().to_owned() }));
            at += line.len();
        }
        Parts { from, headings: found }
    }

    fn reads(files: &Files) -> Reads<'_> {
        Reads { files, parts: &parts, today: "2026-12-09".parse().expect("a date") }
    }

    fn seen(was: &str, now: &str) -> AsSeen {
        AsSeen::of(&path("projects/a.md"), was, now, &reads(&files())).expect("both read")
    }

    fn told(was: &str, now: &str) -> Vec<String> {
        let seen = seen(was, now);
        let now = parse(now).expect("a page");
        seen.news(&now, &reads(&files())).into_iter().map(|news| news.said).collect()
    }

    #[test]
    fn a_section_is_told_where_it_stands_and_one_only_moved_is_no_news() {
        let was = page("", "In.\n\n## One\n\n1\n\n## Two\n\n2\n\n## Two\n\n3\n\n## Three\n\n4\n");
        let now = page("", "In.\n\n## Zero\n\n0\n\n## Two\n\n2\n\n## Two\n\nx\n\n## `Four`\n\n4\n");
        assert_eq!(
            told(&was, &now),
            ["One was removed", "Zero was added", "Two changed", "Three was removed", "Four was added"]
        );
        let turned = page("", "In.\n\n## Three\n\n4\n\n## Two\n\n2\n\n## Two\n\n3\n\n## One\n\n1\n");
        assert_eq!(told(&was, &turned), Vec::<String>::new());
    }

    #[test]
    fn a_link_that_followed_its_page_is_no_news_wherever_it_stands() {
        let was = page(
            "parent: harbour\nwith: [\"[[harbour]]\"]\n",
            "By [[harbour#deep|it]] and [[quay]].\n\n[[harbour]] too. More.\n",
        );
        let now =
            page("parent: port\nwith: [\"[[port]]\"]\n", "By [[port#deep|it]] and [[quay]].\n\n[[port]] too. More.\n");
        assert_eq!(told(&was, &now), Vec::<String>::new());
        let more = now.replace("More.", "Less.");
        assert_eq!(told(&was, &more), ["The introduction changed"]);
        let seen = seen(&was, &more);
        assert!(seen.body.contains("[[port]] too. More."), "{}", seen.body);
        let another = page("", "By [[quay]].\n");
        assert_eq!(told(&page("", "By [[yard]].\n"), &another), ["The introduction changed"], "both are there");
        assert_eq!(told(&another, &page("", "By [[gone]].\n")), ["The introduction changed"], "the new one is none");
    }

    #[test]
    fn a_region_and_whitespace_read_as_they_do_now_even_where_the_rest_changed() {
        let region = |says: &str| format!("<!-- BEGIN generated: x -->\n{says}\n<!-- END generated -->\n");
        let was = page("created: 2026-01-01\n", &format!("a  b\n\n## Pages\n\n{}\nOld.\n", region("- one")));
        let now = page("", &format!("a\nb\n\n## Pages\n\n{}\nNew.\n", region("- two")));
        assert_eq!(told(&was, &now), ["Pages changed"]);
        let seen = seen(&was, &now);
        assert!(
            seen.body.contains("a\nb") && seen.body.contains("- two") && seen.body.contains("Old."),
            "{}",
            seen.body
        );
        assert!(seen.page.get("created").is_none());
    }

    #[test]
    fn a_line_seen_is_known_again_and_one_whose_page_moved_is_too() {
        let listed = ["projects/port.md", "projects/yard.md"].map(path);
        let keys = |lines: &[&str]| lines.iter().map(|line| line_key(line, &files())).collect::<Vec<_>>();
        let seen = keys(&["- a [[harbour]]", "- a [[harbour]]", "- b [[yard]]", "- c"]);
        let unseen = |lines: &[&str]| unseen_lines(&seen, &keys(lines), &listed);
        assert_eq!(unseen(&["- c", "- a [[port]]", "- a [[projects/port]]", "- b [[yard]]"]), Vec::<usize>::new());
        assert_eq!(unseen(&["- a [[port]]", "- a [[port]]", "- a [[port]]"]), [2], "seen twice");
        assert_eq!(unseen(&["- b [[port]]", "- d"]), [0, 1], "the yard is still there");
        assert_eq!(unseen_lines(&[], &keys(&["- c"]), &listed), [0]);
    }

    #[test]
    fn what_cannot_be_read_or_was_told_apart_is_never_named() {
        let node = |fields: &str| (path("resources/n.md"), parse(&page(fields, "")).expect("a page"));
        let plain = node("kind: resource\n");
        let own = node("kind: resource\ntags: [perf-review]\n");
        let about = node("kind: resource\ntags: [evidence]\nsubject: \"[[pat]]\"\n");
        let index = RefIndex::of(&[]);
        let named =
            |node: Option<&(RelPath, Page)>, was: Option<&Page>, apart| Named::of(node, was, apart, &index).title;
        assert_eq!(named(Some(&plain), None, false), "A");
        assert_eq!(named(Some(&own), Some(&plain.1), false), "Your review");
        assert_eq!(named(Some(&plain), Some(&about.1), true), "Evidence");
        assert_eq!(named(Some(&plain), None, true), "A page that cannot be read");
        assert_eq!(named(None, None, false), "A page that cannot be read");
    }

    #[test]
    fn a_date_that_says_nothing_is_no_date() {
        let due = |due: &str| page(due, "");
        assert_eq!(told(&due("due:\n"), &due("due: 2026-01-29\n")), ["Due 29 January"]);
        assert_eq!(told(&due("due: 2026-01-29\n"), &due("due:\n")), ["The date was taken away"]);
        assert_eq!(told(&due("due: 2026-01-29\n"), &due("")), ["The date was taken away"]);
        assert_eq!(told(&due("due: 2026-01-29\n"), &due("due: 2026-01-30\n")), ["The date moved to 30 January"]);
        assert_eq!(told(&due("due:\n"), &due("")), Vec::<String>::new());
    }

    #[test]
    fn a_line_that_names_a_page_told_apart_now_or_when_it_was_seen_is_never_told() {
        let review = parse(&page("tags: [perf-review]\n", "")).expect("a page");
        let plain = parse(&page("", "")).expect("a page");
        let (port, yard, quay) = (path("projects/port.md"), path("projects/yard.md"), path("projects/quay.md"));
        let told = |was: Option<bool>, now: Option<&Page>| {
            let apart = Apart::of([(&port, was, now), (&yard, Some(false), None), (&quay, Some(false), Some(&plain))]);
            let lines = ["- a [[port]]", "- b [[yard]]", "- c [[quay]]"].map(str::to_owned);
            let keys = lines.each_ref().map(|line| line_key(line, &files()));
            let now = Current { path: &port, bytes: b"x", page: Some(&plain), lines: &lines, keys: &keys };
            let before = Before { is_same: true, text: Some(b"x"), lines: &[], is_apart: false };
            match Compared::of(&now, Some(before), &apart, &[], &reads(&files())).told {
                Told::News { lines, .. } => lines.len(),
                told => panic!("{told:?}"),
            }
        };
        assert_eq!(told(Some(false), Some(&plain)), 3);
        assert_eq!(told(None, Some(&review)), 2);
        assert_eq!(told(Some(true), Some(&plain)), 2, "it was one when it was seen");
        assert_eq!(told(Some(true), None), 2, "it was one, and cannot be read now");
        assert_eq!(told(None, None), 2, "nobody can say what it is");
    }

    #[test]
    fn a_page_told_apart_is_never_among_those_already_seen_nor_one_with_news() {
        let today: Date = "2026-12-09".parse().expect("a date");
        let named = |kind: PageKind| Named { title: "A".to_owned(), kind };
        let worked = |at: &str, kind: PageKind, on: &str| (path(at), named(kind), on.parse().expect("a date"));
        let row = Row {
            path: path("projects/yard.md"),
            named: named(PageKind::Page),
            told: Told::New,
            tells_lines: true,
            when: When::NotCommitted,
            version: "1".to_owned(),
        };
        let lately = vec![
            worked("projects/yard.md", PageKind::Page, "2026-12-08"),
            worked("resources/n.md", PageKind::Review, "2026-12-08"),
            worked("projects/old.md", PageKind::Page, "2026-11-24"),
            worked("projects/port.md", PageKind::Page, "2026-11-25"),
        ];
        let seen = ChangedWords::of(vec![row], lately, today).seen.rows;
        assert_eq!(seen.iter().map(|row| row.path.as_str()).collect::<Vec<_>>(), ["projects/port.md"]);
    }

    #[test]
    fn a_page_is_compared_unless_its_text_as_it_was_seen_cannot_be_had() {
        let at = path("projects/port.md");
        let (was, now) = (page("", "In.\n"), page("", "Out.\n"));
        let read = parse(&now).expect("a page");
        let current = Current { path: &at, bytes: now.as_bytes(), page: Some(&read), lines: &[], keys: &[] };
        let compared = |text: Option<&[u8]>, is_apart: bool| {
            let before = Before { is_same: false, text, lines: &[], is_apart };
            Compared::of(&current, Some(before), &Apart::of([]), &[], &reads(&files())).is_compared()
        };
        assert!(compared(Some(was.as_bytes()), false) && compared(Some(was.as_bytes()), true));
        assert!(!compared(None, false) && !compared(None, true) && !compared(Some(b"torn"), false));
        assert!(Compared::of(&current, None, &Apart::of([]), &[], &reads(&files())).is_compared());
    }
}
