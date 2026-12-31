use pinax_capture::report::{Kept, OneLine};
use schemars::JsonSchema;
use serde::Serialize;

use crate::contract::{Contract, SchemaName};
use crate::head::{Made, StoreHead};

pub fn text(reports: &[Kept]) -> String {
    if reports.is_empty() {
        return "no reports\n".to_owned();
    }
    reports.iter().map(of_one).collect()
}

fn of_one(Kept { id, report }: &Kept) -> String {
    let kind: &str = report.kind.into();
    let page = report.page.as_ref().map(|page| format!("[[{page}]]"));
    let said = |held: &Option<OneLine>| held.as_ref().map(OneLine::to_string);
    let under = [("used", said(&report.used)), ("instead", said(&report.instead)), ("page", page)];
    let under = under.into_iter().filter_map(|(name, held)| Some(format!("  {name}: {}\n", held?)));
    let first = format!("{id}  {}  {kind}  {}\n", report.day_and_time(), report.text);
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
        let entry = |Kept { id, report }| ReportEntry {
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
