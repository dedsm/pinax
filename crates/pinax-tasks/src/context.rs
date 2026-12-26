use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_links::graph::Node;
use pinax_pages::page::{Page, Value, stem};
use pinax_pages::resolve::RefIndex;
use regex::Regex;

use crate::task::{OLD_PREFIX, PREFIX, START, Task};

static MENTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r"\b(?:{PREFIX}|{OLD_PREFIX})([0-9a-fA-F]{{{START}}}[0-9a-fA-F-]*)")).expect("a valid pattern")
});
static MARKER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(?:[-*+]|\d+[.)])\s+(?:\[[ xX]\]\s+)?").expect("a valid pattern"));
static EMPTY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[(\[]\s*[)\]]").expect("a valid pattern"));
static MEETING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d{4}-\d{2}-\d{2})-").expect("a valid pattern"));

const LINE_MAX: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageLink {
    pub path: RelPath,
    pub title: String,
    pub sensitive: bool,
}

pub(crate) fn title(path: &RelPath, page: &Page) -> String {
    let title = page.get("title").filter(|v| !v.is_falsy()).map(Value::to_python_str);
    title.unwrap_or_else(|| stem(path.as_str()).to_owned())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mention {
    path: RelPath,
    title: String,
    date: Option<Date>,
    prefix: String,
    line: Option<String>,
}

fn page_date(path: &RelPath, field: Option<&str>) -> Option<Date> {
    field.and_then(|d| d.parse().ok()).or_else(|| MEETING.captures(stem(path.as_str())).and_then(|c| c[1].parse().ok()))
}

pub fn mentions<'p>(pages: impl IntoIterator<Item = (&'p Node, &'p str)>) -> Vec<Mention> {
    let mut out = Vec::new();
    for ((path, page), body) in pages {
        let mut found = |text: &str, line: Option<&str>| {
            for m in MENTION.captures_iter(text) {
                out.push(Mention {
                    path: path.clone(),
                    title: title(path, page),
                    date: page_date(path, page.text("date")),
                    prefix: m[1].to_lowercase(),
                    line: line.map(str::to_owned),
                });
            }
        };
        let links = match page.get("links") {
            Some(Value::List(items)) => items.clone(),
            Some(Value::Text(t)) if !t.is_empty() => vec![t.clone()],
            _ => Vec::new(),
        };
        for link in &links {
            found(link, None);
        }
        for line in body.split('\n') {
            found(line, Some(line));
        }
    }
    out
}

fn words(line: &str) -> Option<String> {
    let text = MENTION.replace_all(line, "");
    let text = MARKER.replace(&text, "");
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let text = EMPTY.replace_all(&collapsed, "");
    let text = text.trim_matches([' ', ',', ';', ':', '—', '-']);
    let text = if text.chars().count() > LINE_MAX {
        text.chars().take(LINE_MAX - 1).chain(std::iter::once('…')).collect()
    } else {
        text.to_owned()
    };
    (!text.is_empty()).then_some(text)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub page: PageLink,
    pub date: Option<Date>,
    pub line: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub project: Option<PageLink>,
    pub sources: Vec<Source>,
    pub created: Option<Date>,
}

pub struct Contexts<'a> {
    index: RefIndex<'a>,
    mentions: &'a [Mention],
    sensitive: &'a BTreeSet<RelPath>,
}

impl<'a> Contexts<'a> {
    pub fn of(pages: &'a [Node], mentions: &'a [Mention], sensitive: &'a BTreeSet<RelPath>) -> Contexts<'a> {
        Contexts { index: RefIndex::of(pages), mentions, sensitive }
    }

    fn link(&self, path: &RelPath, title: String) -> PageLink {
        PageLink { path: path.clone(), title, sensitive: self.sensitive.contains(path) }
    }

    pub fn of_task(&self, task: &Task) -> Context {
        let uuid = task.uuid.to_lowercase();
        let mut by_page: BTreeMap<&RelPath, &Mention> = BTreeMap::new();
        for m in self.mentions.iter().filter(|m| !uuid.is_empty() && uuid.starts_with(&m.prefix)) {
            let kept = by_page.entry(&m.path).or_insert(m);
            if kept.line.is_none() && m.line.is_some() {
                *kept = m;
            }
        }
        let mut sources: Vec<Source> = by_page
            .into_values()
            .map(|m| Source {
                page: self.link(&m.path, m.title.clone()),
                date: m.date,
                line: m.line.as_deref().and_then(words),
            })
            .collect();
        sources.sort_by_key(|s| std::cmp::Reverse(s.date));
        let project = (!task.project.is_empty())
            .then(|| self.index.resolve(&task.project))
            .flatten()
            .map(|(path, page)| self.link(path, title(path, page)));
        Context { project, sources, created: task.created }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mention_s_line_keeps_its_words() {
        assert_eq!(
            words("- [ ] Pat asked for the options audit by Friday (task:4f2a9c1e)").as_deref(),
            Some("Pat asked for the options audit by Friday")
        );
        assert_eq!(
            words("The audit feeds the decision: dstask:4f2a9c1e-0000").as_deref(),
            Some("The audit feeds the decision")
        );
        assert_eq!(words("1. dstask:4f2a9c1e"), None);
        let long = format!("{} task:4f2a9c1e", "x".repeat(250));
        let kept = words(&long).expect("words");
        assert_eq!((kept.chars().count(), kept.ends_with('…')), (200, true));
    }

    #[test]
    fn a_dated_file_name_dates_its_page() {
        let path = |p: &str| RelPath::new(p).expect("a path");
        assert_eq!(page_date(&path("resources/s/2026-12-02-s.md"), None), "2026-12-02".parse().ok());
        assert_eq!(page_date(&path("resources/s/2026-12-02-s.md"), Some("2026-11-30")), "2026-11-30".parse().ok());
        assert_eq!(page_date(&path("projects/p.md"), Some("soon")), None);
        assert_eq!(page_date(&path("resources/s/2026-13-02-s.md"), None), None);
    }
}
