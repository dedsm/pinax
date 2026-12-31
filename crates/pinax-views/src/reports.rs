use pinax_capture::report::{Kept, Kind, OneLine};
use pinax_kernel::date::{Date, LocalDateTime};
use pinax_pages::resolve::RefIndex;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::contract::{Contract, SchemaName};
use crate::head::{Made, StoreHead};
use crate::page::named_in_words;
use crate::words::{capital, day};

pub const PUT_AWAY: &str = "The report is put away";

pub const LISTED_AGAIN: &str = "Undone: it is listed again";

pub const IS_GONE: &str = "This report is no longer there.";

pub fn turned(is_on: bool) -> String {
    format!("Reports are {}", if is_on { "on" } else { "off" })
}

pub fn unread(why: &[&str]) -> Option<String> {
    let each: String = why.iter().map(|why| format!("{}. ", why.trim_end_matches('.'))).collect();
    (!why.is_empty()).then(|| format!("{each}Mend such a file or delete it. No other report is touched."))
}

fn hour(written: LocalDateTime) -> String {
    format!("{:02}:{:02}", written.hour(), written.minute())
}

pub fn text(reports: &[Kept]) -> String {
    if reports.is_empty() {
        return "no reports\n".to_owned();
    }
    reports.iter().map(of_one).collect()
}

fn of_one(Kept { id, written, report, .. }: &Kept) -> String {
    let kind: &str = report.kind.into();
    let page = report.page.as_ref().map(|page| format!("[[{page}]]"));
    let said = |held: &Option<OneLine>| held.as_ref().map(OneLine::to_string);
    let under = [("used", said(&report.used)), ("instead", said(&report.instead)), ("page", page)];
    let under = under.into_iter().filter_map(|(name, held)| Some(format!("  {name}: {}\n", held?)));
    let first = format!("{id}  {} {}  {kind}  {}\n", written.date(), hour(*written), report.text);
    std::iter::once(first).chain(under).collect()
}

/// One thing an agent wrote down of Pinax. `kind` is `fault`, `wish` or `around`, `at` the moment with its offset, `used` the feature it is
/// about, `instead` what was done, `page` the page the work was about as a link names it; each of the three is null when it was not said.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ReportEntry {
    pub id: String,
    pub at: String,
    pub kind: String,
    pub text: String,
    pub used: Option<String>,
    pub instead: Option<String>,
    pub page: Option<String>,
}

/// pinax.reports/1: what agents wrote down of Pinax in this store, the newest first, and whether they are asked to: `wanted` is null when nobody
/// said, and when a mistake in pinax.toml has it set nothing. Every key is always present; consumers ignore unknown keys.
#[derive(Serialize, JsonSchema)]
pub struct ReportsDoc {
    pub schema: SchemaName<ReportsDoc>,
    pub date: String,
    pub generated_at: String,
    pub store: StoreHead,
    pub wanted: Option<bool>,
    pub reports: Vec<ReportEntry>,
}

impl Contract for ReportsDoc {
    const NAME: &'static str = "pinax.reports";
    const MAJOR: u32 = 1;
}

impl ReportsDoc {
    pub fn new(wanted: Option<bool>, reports: Vec<Kept>, made: Made, store: StoreHead) -> ReportsDoc {
        let entry = |Kept { id, report, .. }| ReportEntry {
            id,
            at: report.at.to_string(),
            kind: <&str>::from(report.kind).to_owned(),
            text: report.text.into(),
            used: report.used.map(String::from),
            instead: report.instead.map(String::from),
            page: report.page.map(String::from),
        };
        ReportsDoc {
            schema: SchemaName::default(),
            date: made.date,
            generated_at: made.generated_at,
            store,
            wanted,
            reports: reports.into_iter().map(entry).collect(),
        }
    }
}

/// The reports the day tells of: how many, as the `title` says them, what the `newest` says, and `at` what moment that one was written, which closes the message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReportsTold {
    pub count: usize,
    pub title: String,
    pub newest: String,
    pub at: String,
}

impl ReportsTold {
    pub fn of(reports: &[Kept]) -> Option<ReportsTold> {
        let Kept { moment, report, .. } = reports.first()?;
        let title = match reports.len() {
            1 => "1 report about Pinax".to_owned(),
            count => format!("{count} reports about Pinax"),
        };
        Some(ReportsTold {
            count: reports.len(),
            title,
            newest: format!("The newest: {}", report.text),
            at: String::from(*moment),
        })
    }
}

/// What a report is, which its colour says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ReportKind {
    Fault,
    Wish,
    Around,
}

/// A report as its page says it: what `kind` it is and how that is `named`, when it was written, the title of the `page` the work was about,
/// its `text`, what was used and done instead `beside` it, and the text that a `copy` of it is, which never names the page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReportWords {
    pub id: String,
    pub kind: ReportKind,
    pub named: String,
    pub when: String,
    pub page: Option<String>,
    pub text: String,
    pub beside: Option<String>,
    pub copy: String,
}

/// The page of the reports: whether agents are asked for them, the reports, the newest first, and what is `unread`: which files of theirs are none, why, and what to do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReportsWords {
    pub wanted: bool,
    pub unread: Option<String>,
    pub reports: Vec<ReportWords>,
}

fn when(written: LocalDateTime, today: Date) -> String {
    let on = written.date();
    let day = if (2..=6).contains(&today.days_since(on)) { on.weekday_name() } else { capital(&day(on, today)) };
    format!("{day}, {}", hour(written))
}

impl ReportWords {
    pub fn of(Kept { id, written, report, .. }: &Kept, pages: &RefIndex<'_>, today: Date) -> ReportWords {
        let (kind, named) = match report.kind {
            Kind::Fault => (ReportKind::Fault, "Fault"),
            Kind::Wish => (ReportKind::Wish, "Wish"),
            Kind::Around => (ReportKind::Around, "Went around it"),
        };
        let said = |held: &Option<OneLine>| held.as_ref().map(OneLine::to_string);
        let beside: Vec<(&str, String)> = [("Used", said(&report.used)), ("Did instead", said(&report.instead))]
            .into_iter()
            .filter_map(|(name, held)| Some((name, held?)))
            .collect();
        let sentence = |(name, held): &(&str, String)| format!("{name}: {}.", held.trim_end_matches('.'));
        let line = |(name, held): &(&str, String)| format!("{name}: {held}");
        let first = [format!("{named}, {} {}", written.date(), hour(*written)), report.text.to_string()];
        let page = report.page.as_ref().and_then(|page| pages.resolve(&page.to_string()));
        ReportWords {
            id: id.clone(),
            kind,
            named: named.to_owned(),
            when: when(*written, today),
            page: page.map(|node| named_in_words(node, pages, today)),
            text: report.text.to_string(),
            beside: (!beside.is_empty()).then(|| beside.iter().map(sentence).collect::<Vec<_>>().join(" ")),
            copy: first.into_iter().chain(beside.iter().map(line)).collect::<Vec<_>>().join("\n"),
        }
    }
}
