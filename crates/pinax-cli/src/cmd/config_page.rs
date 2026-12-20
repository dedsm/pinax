//! `pinax config --page P [--json]` (brain.py's `_config_page`, 11914–11968): one page's settings in force, each with
//! the chain of layers that could set it.

use std::io::Write;

use pinax_activity::clock::{Dating, Sources, clock_json, read};
use pinax_activity::effective::effective;
use pinax_config::resolved::Resolved;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_links::graph::Node;
use pinax_links::inherit::{PerPage, Setting, resolve};
use pinax_pages::page::{Value as Written, stem};
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_pages::schema::ShapeTag;
use serde::{Serialize, Serializer};

use super::config::json_value;
use super::{Context, Ran, json};

// In brain's order.
const SHOWN: [&str; 3] = ["kind", "status", "attention"];

// In brain's order.
const DATES: [&str; 4] = ["created", "updated", "verified", "due"];

const NAME: usize = 16;

const VALUE: usize = 12;

pub fn run(named: &str, json: bool, config: &Resolved, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let view = View::of(named, config, cx)?;
    if json {
        writeln!(out, "{}", json::dumps(&view.document()))?;
    } else {
        out.write_all(view.text().as_bytes())?;
    }
    Ok(0)
}

struct View {
    node: Node,
    settings: Vec<(PerPage, Setting)>,
    activity: Option<(String, String)>,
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

    fn field(&self, key: &str) -> Option<&Written> {
        self.node.1.get(key).filter(|v| !v.is_falsy())
    }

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

// Written in the order its entries come, as a Python dict keeps them.
struct Ordered<'a, V>(Vec<(&'a str, V)>);

impl<V: Serialize> Serialize for Ordered<'_, V> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|(k, v)| (k, v)))
    }
}

// Brain's shape and order (uncontracted).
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

#[derive(Serialize)]
struct ActivityDoc {
    date: Option<String>,
    evidence: Option<String>,
    clock: &'static str,
    detail: Option<String>,
}

#[derive(Serialize)]
struct SettingDoc {
    value: serde_json::Value,
    source: String,
    chain: Vec<Step>,
}

#[derive(Serialize)]
struct Step {
    layer: String,
    value: String,
    applies: bool,
}
