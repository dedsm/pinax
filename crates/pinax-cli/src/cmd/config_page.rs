//! `pinax config --page P [--json]` (brain.py's `_config_page`, 11914–11968): for one page with frontmatter, each
//! per-page setting it takes, the value in force, its layer and the chain of layers that could set it (the Links
//! context's `inherit`); beside them its kind, status, attention and dates, its activity (the Activity context's
//! clock, with no time budget, and an area's effective activity), and a person's or series' dstask tag. The page is
//! resolved as every verb resolves one (`Context::page`); one without frontmatter is refused.

use std::io::{self, Write};

use pinax_activity::clock::{Dating, Sources, clock_json, read};
use pinax_activity::effective::effective;
use pinax_config::resolved::Resolved;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_links::graph::Node;
use pinax_links::inherit::{PerPage, Setting, Value, resolve};
use pinax_pages::page::{Value as Written, stem};
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_pages::schema::ShapeTag;
use serde::{Serialize, Serializer};

use super::{Context, json};

/// The page's fields shown beside its settings, in brain's order.
const SHOWN: [&str; 3] = ["kind", "status", "attention"];

/// The page's dates, in brain's order.
const DATES: [&str; 4] = ["created", "updated", "verified", "due"];

/// The width of the first column.
const NAME: usize = 16;

/// The width of the value's column in a setting's or the activity's row.
const VALUE: usize = 12;

/// Runs `config --page named`, as JSON for `json`, by `config`: exit 0, or the refusal's status.
pub fn run(
    named: &str,
    json: bool,
    config: &Resolved,
    cx: &Context<'_>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<u8> {
    let view = match View::of(named, config, cx) {
        Ok(view) => view,
        Err(refusal) => {
            writeln!(err, "pinax: {refusal}")?;
            return Ok(refusal.exit_status());
        }
    };
    if json {
        writeln!(out, "{}", json::dumps(&view.document()))?;
    } else {
        out.write_all(view.text().as_bytes())?;
    }
    Ok(0)
}

/// A page's settings and activity, computed once for both renderings.
struct View {
    node: Node,
    settings: Vec<(PerPage, Setting)>,
    /// The page's activity date and its evidence, when it has one.
    activity: Option<(String, String)>,
    /// The clock's state as the JSON names it, and why when it is degraded.
    clock: (&'static str, Option<String>),
}

impl View {
    fn of(named: &str, config: &Resolved, cx: &Context<'_>) -> Result<View, Refusal> {
        let path = cx.page(named)?;
        let pages = store_pages(&cx.universe.files(), cx.files);
        let Some(node) = pages.iter().find(|p| p.0 == path) else {
            return Err(Refusal::new(RefusalCode::NoFrontmatter, format!("{path} is not a page with frontmatter")));
        };
        let index = RefIndex::of(&pages);
        let settings = PerPage::of(&node.1).into_iter().map(|s| (s, resolve(node, s, config, &index))).collect();
        let dating: Vec<Dating<'_>> = pages.iter().map(|(path, page)| (path, Some(page))).collect();
        let clock = read(&Sources { history: cx.git, cache: cx.git, clock: cx.clock, budget: None }, &dating);
        let activity = effective(node, &clock, &pages).map(|d| (d.date.to_string(), d.evidence.to_string()));
        let state = clock_json(&clock);
        Ok(View { node: node.clone(), settings, activity, clock: (state.state, state.detail) })
    }

    /// The page's value of `key`, when it has one that is not empty.
    fn field(&self, key: &str) -> Option<&Written> {
        self.node.1.get(key).filter(|v| !v.is_falsy())
    }

    /// The page's dates, in brain's order.
    fn dates(&self) -> Vec<(&'static str, &Written)> {
        DATES.iter().filter_map(|d| self.field(d).map(|v| (*d, v))).collect()
    }

    fn text(&self) -> String {
        let mut lines = vec![format!("{:<NAME$} {}", "page", self.node.0)];
        for key in SHOWN {
            if let Some(v) = self.field(key) {
                lines.push(format!("{key:<NAME$} {}", v.to_python_str()));
            }
        }
        lines.extend(self.dates().into_iter().map(|(d, v)| format!("{d:<NAME$} {}", v.to_python_str())));
        let (date, evidence) = self.activity.clone().unwrap_or_else(|| ("none".to_owned(), "no date".to_owned()));
        let why = match &self.clock {
            (state, Some(detail)) => format!("{evidence} (clock {state}: {detail})"),
            (_, None) => evidence,
        };
        lines.push(format!("{:<NAME$} {date:<VALUE$} {why}", "activity"));
        for (name, setting) in &self.settings {
            let shown = if setting.never() { "never".to_owned() } else { setting.value().shown() };
            lines.push(format!("{:<NAME$} {shown:<VALUE$} {}", name.name(), setting.source()));
            let last = setting.chain().len() - 1;
            for (i, (source, value)) in setting.chain().iter().enumerate() {
                let applies = if i == last { "   ← applies" } else { "" };
                lines.push(format!("    {source} = {}{applies}", value.shown()));
            }
        }
        if ShapeTag::Person.on(&self.node.1) || ShapeTag::Series.on(&self.node.1) {
            let (tag, from) = match self.field("dstask_tag") {
                Some(own) => (own.to_python_str(), "page"),
                None => (stem(self.node.0.as_str()).to_owned(), "filename stem"),
            };
            lines.push(format!("{:<NAME$} {tag:<VALUE$} {from}", "dstask_tag"));
        }
        lines.iter().map(|l| format!("{l}\n")).collect()
    }

    fn document(&self) -> Document<'_> {
        let settings = self
            .settings
            .iter()
            .map(|(name, setting)| {
                let last = setting.chain().len() - 1;
                let chain = setting
                    .chain()
                    .iter()
                    .enumerate()
                    .map(|(i, (source, value))| Step {
                        layer: source.to_string(),
                        value: value.shown(),
                        applies: i == last,
                    })
                    .collect();
                let doc =
                    SettingDoc { value: json_value(setting.value()), source: setting.source().to_string(), chain };
                (name.name(), doc)
            })
            .collect();
        let (date, evidence) = self.activity.clone().unzip();
        Document {
            page: self.node.0.to_string(),
            kind: self.node.1.get("kind"),
            status: self.node.1.get("status"),
            attention: self.node.1.get("attention"),
            dates: Ordered(self.dates()),
            activity: ActivityDoc { date, evidence, clock: self.clock.0, detail: self.clock.1.clone() },
            settings: Ordered(settings),
        }
    }
}

/// A setting's value as the JSON holds it (brain's `_config_json_value`): a date as its ISO text, an unset one as null.
fn json_value(value: &Value) -> serde_json::Value {
    match value {
        Value::Int(n) => (*n).into(),
        Value::Text(s) => s.as_str().into(),
        Value::Date(d) => d.as_str().into(),
        Value::Unset => serde_json::Value::Null,
    }
}

/// A map written in the order its entries come (as a Python dict keeps them).
struct Ordered<'a, V>(Vec<(&'a str, V)>);

impl<V: Serialize> Serialize for Ordered<'_, V> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|(k, v)| (k, v)))
    }
}

/// `config --page --json`'s document, in brain's shape and order (uncontracted).
#[derive(Serialize)]
struct Document<'a> {
    page: String,
    kind: Option<&'a Written>,
    status: Option<&'a Written>,
    attention: Option<&'a Written>,
    dates: Ordered<'a, &'a Written>,
    activity: ActivityDoc,
    settings: Ordered<'a, SettingDoc>,
}

/// The page's activity and the clock's state.
#[derive(Serialize)]
struct ActivityDoc {
    date: Option<String>,
    evidence: Option<String>,
    clock: &'static str,
    detail: Option<String>,
}

/// A setting: its value in force, where it comes from, and every layer that sets it.
#[derive(Serialize)]
struct SettingDoc {
    value: serde_json::Value,
    source: String,
    chain: Vec<Step>,
}

/// A layer of a setting's chain: its value as the text shows it, and whether it applies.
#[derive(Serialize)]
struct Step {
    layer: String,
    value: String,
    applies: bool,
}
