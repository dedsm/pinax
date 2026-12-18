//! `pinax q` (brain.py 3771–3904: `page_json`, `is_live_work`, `cmd_query`): the store's pages with frontmatter that
//! pass every filter given, soonest first, as text rows or as brain's page JSON.
//!
//! The pass is pure: the caller reads the pages, scans each one's milestones (its body's generated regions and
//! verbatim spans are the Links context's to blank) and walks `--under`'s page's descendants (the Links context's
//! reference graph), and gives today's date. `--stale` arrives with the activity clock (E19).

use std::collections::BTreeSet;
use std::fmt::Write as _;

use pinax_config::registry::WORK_KINDS;
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use serde::Serialize;

use crate::milestones::Milestone;
use crate::page::{Page, Value, reference, stem};
use crate::schema::{Attention, Kind, Status};

/// The statuses of work in motion, which can go unverified (brain's `LIVE_STATUSES`).
const LIVE: [Status; 2] = [Status::Active, Status::Blocked];

/// The statuses of finished work, which is never overdue nor due.
const FINISHED: [Status; 2] = [Status::Done, Status::Archived];

/// Where a page with no date sorts: after every date (brain's `"9999-99-99"`).
const UNDATED: &str = "9999-99-99";

/// What `q` filters by; each one given must pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    /// `status` is this.
    pub status: Option<Status>,
    /// `kind` is this.
    pub kind: Option<Kind>,
    /// An item of `tags`, or a part of `tags` written as text (brain's `tag in tags`).
    pub tag: Option<String>,
    /// `attention` is this.
    pub attention: Option<Attention>,
    /// `due` is a date before today, and the page is not finished.
    pub overdue: bool,
    /// `due` is a date that sorts before this text (brain's `due < args.due_before`, a comparison of strings), and
    /// the page is not finished.
    pub due_before: Option<String>,
    /// A due date or an unticked dated milestone from today through this many days on, and the page not finished.
    pub due_within: Option<u64>,
    /// Live work not verified within this many days.
    pub unverified: Option<i64>,
    /// The page is one of these: the descendants of the page `--under` names.
    pub under: Option<BTreeSet<RelPath>>,
}

/// A page `q` may list: its path, its frontmatter and the milestones of its body.
#[derive(Clone, Debug)]
pub struct Listed {
    pub path: RelPath,
    pub page: Page,
    pub milestones: Vec<Milestone>,
}

/// A page `q` lists, and the date `--due-within` found for it.
#[derive(Clone, Copy, Debug)]
pub struct Row<'a> {
    pub listed: &'a Listed,
    pub near: Option<Date>,
}

/// The text of `key`, when the page has a value Python reads as true (`f.get(key) or …`).
fn truthy(page: &Page, key: &str) -> Option<String> {
    page.get(key).filter(|v| !v.is_falsy()).map(Value::to_python_str)
}

/// The date `key` holds, when it holds one.
fn date(page: &Page, key: &str) -> Option<Date> {
    page.text(key).and_then(|t| t.parse().ok())
}

/// Whether the page's `key` is one of `names`.
fn is_one_of(page: &Page, key: &str, names: &[&str]) -> bool {
    page.text(key).is_some_and(|v| names.contains(&v))
}

fn is_finished(page: &Page) -> bool {
    is_one_of(page, "status", &FINISHED.map(Status::name))
}

/// A page that can go stale: work-bearing kind, in a status that implies motion (brain's `is_live_work`).
fn is_live_work(page: &Page) -> bool {
    is_one_of(page, "kind", WORK_KINDS) && is_one_of(page, "status", &LIVE.map(Status::name))
}

/// Whether the page carries `tag`: an item of its `tags` list, or a part of its `tags` text.
fn has_tag(page: &Page, tag: &str) -> bool {
    match page.get("tags") {
        Some(Value::List(tags)) => tags.iter().any(|t| t == tag),
        Some(Value::Text(text)) => text.contains(tag),
        None => false,
    }
}

/// The dates of the unticked dated milestones of a work page (brain's `_dated_milestones`).
fn dated_milestones(listed: &Listed) -> impl Iterator<Item = Date> + '_ {
    let works = is_one_of(&listed.page, "kind", WORK_KINDS);
    listed.milestones.iter().filter(move |m| works && !m.ticked).filter_map(|m| m.dated.as_ref().map(|(d, _)| *d))
}

impl Filter {
    /// Whether `listed` passes, and the date `--due-within` found for it.
    fn pass(&self, listed: &Listed, today: Date) -> Option<Option<Date>> {
        let page = &listed.page;
        let is = |key: &str, name: Option<&str>| name.is_none_or(|n| page.text(key) == Some(n));
        // A due date written as one reads the same as its text, so a comparison of the texts is one of the dates.
        let due_before =
            |limit: &str| date(page, "due").is_some_and(|d| d.to_string().as_str() < limit) && !is_finished(page);
        let passes = self.under.as_ref().is_none_or(|under| under.contains(&listed.path))
            && is("status", self.status.map(Status::name))
            && is("kind", self.kind.map(Kind::name))
            && self.tag.as_deref().is_none_or(|tag| has_tag(page, tag))
            && (!self.overdue || due_before(&today.to_string()))
            && self.due_before.as_deref().is_none_or(due_before)
            && is("attention", self.attention.map(Attention::name));
        if !passes {
            return None;
        }
        let near = match self.due_within {
            None => None,
            Some(_) if is_finished(page) => return None,
            Some(days) => {
                let limit = i64::try_from(days).ok().and_then(|d| today.add_days(d)).unwrap_or(Date::MAX);
                let dates = date(page, "due").into_iter().chain(dated_milestones(listed));
                Some(dates.filter(|d| (today..=limit).contains(d)).min()?)
            }
        };
        if let Some(days) = self.unverified {
            let since = date(page, "verified").map(|v| today.days_since(v));
            if !is_live_work(page) || since.is_some_and(|d| d <= days) {
                return None;
            }
        }
        Some(near)
    }
}

/// The pages among `pages` (the store's pages with frontmatter, in discovery's order) that pass `filter` on `today`,
/// soonest first (the date `--due-within` found, else `due` as written), then by slug.
pub fn query<'a>(filter: &Filter, today: Date, pages: &'a [Listed]) -> Vec<Row<'a>> {
    let mut rows: Vec<Row<'a>> =
        pages.iter().filter_map(|listed| filter.pass(listed, today).map(|near| Row { listed, near })).collect();
    rows.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    rows
}

impl Row<'_> {
    /// The date the row shows: the one `--due-within` found, else `due` as written.
    fn date(&self) -> Option<String> {
        self.near.map(|d| d.to_string()).or_else(|| truthy(&self.listed.page, "due"))
    }

    fn slug(&self) -> &str {
        stem(self.listed.path.as_str())
    }

    fn sort_key(&self) -> (String, &str) {
        (self.date().unwrap_or_else(|| UNDATED.to_owned()), self.slug())
    }

    /// `<status:8> <due DATE:14> <ref> — <summary, else title>`.
    fn line(&self) -> String {
        let page = &self.listed.page;
        let status = page.get("status").map(Value::to_python_str).unwrap_or_default();
        let due = self.date().map(|d| format!("due {d}")).unwrap_or_default();
        let summary = truthy(page, "summary").or_else(|| truthy(page, "title")).unwrap_or_default();
        format!("{status:8} {due:14} {} — {summary}", reference(self.listed.path.as_str()))
    }
}

/// The rows as `q` prints them, one line each, or `(no matches)`.
pub fn text(rows: &[Row<'_>]) -> String {
    if rows.is_empty() {
        return "(no matches)\n".to_owned();
    }
    rows.iter().fold(String::new(), |mut out, row| {
        let _ = writeln!(out, "{}", row.line());
        out
    })
}

/// A page as `q --json` prints it (brain's `page_json`): a field the page lacks is null.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PageJson {
    #[serde(rename = "ref")]
    pub reference: String,
    pub slug: String,
    pub title: Option<Value>,
    pub kind: Option<Value>,
    pub status: Option<Value>,
    pub attention: Option<Value>,
    pub progress: Option<Value>,
    pub next: Option<Value>,
    pub due: Option<Value>,
    pub updated: Option<Value>,
    pub verified: Option<Value>,
    /// The summary, else the title, when the summary is empty or missing.
    pub summary: Option<Value>,
}

impl PageJson {
    /// The page at `path` whose frontmatter is `page`.
    pub fn of(path: &RelPath, page: &Page) -> PageJson {
        let field = |key: &str| page.get(key).cloned();
        let p = path.as_str();
        PageJson {
            reference: reference(p).to_owned(),
            slug: stem(p).to_owned(),
            title: field("title"),
            kind: field("kind"),
            status: field("status"),
            attention: field("attention"),
            progress: field("progress"),
            next: field("next"),
            due: field("due"),
            updated: field("updated"),
            verified: field("verified"),
            summary: page.get("summary").filter(|v| !v.is_falsy()).cloned().or_else(|| field("title")),
        }
    }
}

/// The rows as `q --json` prints them.
pub fn json(rows: &[Row<'_>]) -> Vec<PageJson> {
    rows.iter().map(|r| PageJson::of(&r.listed.path, &r.listed.page)).collect()
}
