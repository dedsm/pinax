use std::collections::BTreeSet;
use std::fmt::Write as _;

use pinax_config::registry::WORK_KINDS;
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use serde::Serialize;

use crate::discover::bucket_of;
use crate::milestones::Milestone;
use crate::page::{Page, Value, reference, stem};
use crate::schema::{Attention, Bucket, Kind, ShapeTag, Status, is_live_work};

const FINISHED: [Status; 2] = [Status::Done, Status::Archived];

const UNDATED: &str = "9999-99-99";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    pub status: Option<Status>,
    pub kind: Option<Kind>,
    pub tag: Option<String>,
    pub attention: Option<Attention>,
    pub overdue: bool,
    pub due_before: Option<String>,
    pub due_within: Option<u64>,
    pub unverified: Option<i64>,
    pub under: Option<BTreeSet<RelPath>>,
}

#[derive(Clone, Debug)]
pub struct Listed {
    pub path: RelPath,
    pub page: Page,
    pub milestones: Vec<Milestone>,
}

#[derive(Clone, Copy, Debug)]
pub struct Row<'a> {
    pub listed: &'a Listed,
    pub near: Option<Date>,
}

fn truthy(page: &Page, key: &str) -> Option<String> {
    page.get(key).filter(|v| !v.is_falsy()).map(Value::to_python_str)
}

fn date(page: &Page, key: &str) -> Option<Date> {
    page.text(key).and_then(|t| t.parse().ok())
}

fn is_one_of(page: &Page, key: &str, names: &[&str]) -> bool {
    page.text(key).is_some_and(|v| names.contains(&v))
}

pub fn is_finished(page: &Page) -> bool {
    is_one_of(page, "status", &FINISHED.map(Status::name))
}

pub fn is_over(path: &RelPath, page: Option<&Page>) -> bool {
    bucket_of(path) == Some(Bucket::Archive) || page.is_some_and(is_finished)
}

pub fn is_a_record(path: &RelPath, page: Option<&Page>) -> bool {
    let is_dated = |page: &Page| ShapeTag::Event.on(page) || ShapeTag::Digest.on(page);
    is_over(path, page) || page.is_some_and(is_dated)
}

fn has_tag(page: &Page, tag: &str) -> bool {
    match page.get("tags") {
        Some(Value::List(tags)) => tags.iter().any(|t| t == tag),
        Some(Value::Text(text)) => text.contains(tag),
        None => false,
    }
}

pub fn open_milestones(listed: &Listed) -> impl Iterator<Item = &Milestone> {
    let works = is_one_of(&listed.page, "kind", WORK_KINDS);
    listed.milestones.iter().filter(move |m| works && !m.ticked)
}

pub fn dated_milestones(listed: &Listed) -> impl Iterator<Item = (Date, &str)> {
    open_milestones(listed).filter_map(|m| Some((m.dated?, m.text.as_str())))
}

impl Filter {
    fn pass(&self, listed: &Listed, today: Date) -> Option<Option<Date>> {
        let page = &listed.page;
        let is = |key: &str, name: Option<&str>| name.is_none_or(|n| page.text(key) == Some(n));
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
                let dates = date(page, "due").into_iter().chain(dated_milestones(listed).map(|(d, _)| d));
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

pub fn query<'a>(filter: &Filter, today: Date, pages: &'a [Listed]) -> Vec<Row<'a>> {
    let mut rows: Vec<Row<'a>> =
        pages.iter().filter_map(|listed| filter.pass(listed, today).map(|near| Row { listed, near })).collect();
    rows.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    rows
}

impl Row<'_> {
    fn date(&self) -> Option<String> {
        self.near.map(|d| d.to_string()).or_else(|| truthy(&self.listed.page, "due"))
    }

    fn slug(&self) -> &str {
        stem(self.listed.path.as_str())
    }

    fn sort_key(&self) -> (String, &str) {
        (self.date().unwrap_or_else(|| UNDATED.to_owned()), self.slug())
    }

    fn line(&self) -> String {
        let page = &self.listed.page;
        let status = page.get("status").map(Value::to_python_str).unwrap_or_default();
        let due = self.date().map(|d| format!("due {d}")).unwrap_or_default();
        let summary = truthy(page, "summary").or_else(|| truthy(page, "title")).unwrap_or_default();
        format!("{status:8} {due:14} {} — {summary}", reference(self.listed.path.as_str()))
    }
}

pub fn text(rows: &[Row<'_>]) -> String {
    if rows.is_empty() {
        return "(no matches)\n".to_owned();
    }
    rows.iter().fold(String::new(), |mut out, row| {
        let _ = writeln!(out, "{}", row.line());
        out
    })
}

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
    pub summary: Option<Value>,
}

impl PageJson {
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

pub fn json(rows: &[Row<'_>]) -> Vec<PageJson> {
    rows.iter().map(|r| PageJson::of(&r.listed.path, &r.listed.page)).collect()
}
