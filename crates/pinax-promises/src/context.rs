//! A task's context from the store, since dstask holds only a summary and tags (brain.py 14768–14826
//! `_task_mentions`, `_mention_line`, `_task_context`; 5370–5374 `_meeting_date`): the page its dstask `project:`
//! names, the pages that mention it by uuid (`dstask:<uuid or a prefix of 8 hex digits or more>`, in a page's body
//! outside its generated regions or in its `links`), and its creation date.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_links::graph::Node;
use pinax_pages::page::{Page, Value, stem};
use pinax_pages::resolve::RefIndex;
use regex::Regex;

use crate::task::Task;

/// A mention of a task: `dstask:` and its uuid, or a prefix of it of 8 hex digits or more.
static MENTION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"dstask:([0-9a-fA-F]{8}[0-9a-fA-F-]*)").expect("a valid pattern"));
/// A list item's marker, and its checkbox, at the start of a line.
static MARKER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(?:[-*+]|\d+[.)])\s+(?:\[[ xX]\]\s+)?").expect("a valid pattern"));
/// An empty pair of brackets, left where a mention was.
static EMPTY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[(\[]\s*[)\]]").expect("a valid pattern"));
/// A meeting's file name: its date, then a dash.
static MEETING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d{4}-\d{2}-\d{2})-").expect("a valid pattern"));

/// The most characters a mention's line keeps.
const LINE_MAX: usize = 200;

/// A page as the day names it: its path and its title (its stem when it has none).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageLink {
    pub path: RelPath,
    pub title: String,
}

impl PageLink {
    fn of(path: &RelPath, page: &Page) -> PageLink {
        let title = page.get("title").filter(|v| !v.is_falsy()).map(Value::to_python_str);
        PageLink { path: path.clone(), title: title.unwrap_or_else(|| stem(path.as_str()).to_owned()) }
    }
}

/// One mention of a task in a page: the page, its own date, the uuid's prefix as written (lower case), and the line
/// it is on (none for a mention in `links`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mention {
    page: PageLink,
    date: Option<Date>,
    prefix: String,
    line: Option<String>,
}

/// A page's own date: a `date` field, else a dated file name's (a meeting's or an event note's).
fn page_date(path: &RelPath, field: Option<&str>) -> Option<Date> {
    field.and_then(|d| d.parse().ok()).or_else(|| MEETING.captures(stem(path.as_str())).and_then(|c| c[1].parse().ok()))
}

/// Every mention of a task among `pages`, each a page with its body, its generated regions blanked: in its `links`,
/// then in its body line by line, in page order.
pub fn mentions<'p>(pages: impl IntoIterator<Item = (&'p Node, &'p str)>) -> Vec<Mention> {
    let mut out = Vec::new();
    for ((path, page), body) in pages {
        let mut found = |text: &str, line: Option<&str>| {
            for m in MENTION.captures_iter(text) {
                out.push(Mention {
                    page: PageLink::of(path, page),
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

/// The words of a line that mentions a task: the list marker, the checkbox and the reference dropped, whitespace
/// collapsed, at most 200 characters; none when nothing is left.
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

/// A page that mentions a task: the page, its own date, and the words of the first line that mentions it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub page: PageLink,
    pub date: Option<Date>,
    pub line: Option<String>,
}

/// A task's context: the page its project names (when exactly one does), the pages that mention it, dated ones
/// newest first then by path, and its creation date.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub project: Option<PageLink>,
    pub sources: Vec<Source>,
    pub created: Option<Date>,
}

/// The store's pages and their mentions of tasks, read once for every task's context.
pub struct Contexts<'a> {
    index: RefIndex<'a>,
    mentions: &'a [Mention],
}

impl<'a> Contexts<'a> {
    /// The contexts among `pages` (the store's pages with frontmatter), which hold `mentions`.
    pub fn of(pages: &'a [Node], mentions: &'a [Mention]) -> Contexts<'a> {
        Contexts { index: RefIndex::of(pages), mentions }
    }

    /// The context of `task`.
    pub fn of_task(&self, task: &Task) -> Context {
        let uuid = task.uuid.to_lowercase();
        let mut by_page: BTreeMap<&RelPath, &Mention> = BTreeMap::new();
        for m in self.mentions.iter().filter(|m| !uuid.is_empty() && uuid.starts_with(&m.prefix)) {
            let kept = by_page.entry(&m.page.path).or_insert(m);
            if kept.line.is_none() && m.line.is_some() {
                *kept = m;
            }
        }
        // by path (the map's order), then dated ones newest first, undated last
        let mut sources: Vec<Source> = by_page
            .into_values()
            .map(|m| Source { page: m.page.clone(), date: m.date, line: m.line.as_deref().and_then(words) })
            .collect();
        sources.sort_by_key(|s| std::cmp::Reverse(s.date));
        let project = (!task.project.is_empty())
            .then(|| self.index.resolve(&task.project))
            .flatten()
            .map(|(path, page)| PageLink::of(path, page));
        Context { project, sources, created: task.created }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mention_s_line_keeps_its_words() {
        assert_eq!(
            words("- [ ] Pat asked for the options audit by Friday (dstask:4f2a9c1e)").as_deref(),
            Some("Pat asked for the options audit by Friday")
        );
        assert_eq!(
            words("The audit feeds the decision: dstask:4f2a9c1e-0000").as_deref(),
            Some("The audit feeds the decision")
        );
        assert_eq!(words("1. dstask:4f2a9c1e"), None);
        let long = format!("{} dstask:4f2a9c1e", "x".repeat(250));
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
