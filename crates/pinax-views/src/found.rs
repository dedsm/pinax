use std::collections::BTreeSet;

use pinax_kernel::relpath::RelPath;
use pinax_links::generated::{Catalog, Entry};
use pinax_links::headings::sections;
use pinax_links::region;
use pinax_links::resolved::{Files, Link};
use pinax_pages::schema::LIVE_STATUSES;
use pinax_pages::statelint::{TRACKER, section_name};
use pinax_search::passages::{Passage, of_body, shortened};
use pinax_search::search::{Found, Hit, Source, Why};
use schemars::JsonSchema;
use serde::Serialize;

use crate::contract::{Contract, SchemaName};
use crate::head::{Made, StoreHead};
use crate::links::{Named, PageRef};
use crate::page::{leads_to_one_of, names_one_of};
use crate::words::on_a_line;

const NOTHING: &str = "nothing found";

const HOW_TO_READ: &str = "Excerpts only: open whole each page that could matter, once, before you answer, and name \
                           those you passed over that may matter too.";

const SHOWN: usize = 160;

/// Why a page is listed: the words asked are in it, it links to the page that changed or that page to it, or it is that
/// page's parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Reason {
    Found,
    Linked,
    Parent,
}

/// A passage near the words asked, and the line of the file it begins on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FoundPassage {
    pub line: usize,
    pub text: String,
}

/// A page listed. `next` and `check`, what its Tracker names, are of one that is active or blocked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FoundPage {
    pub page: PageRef,
    pub status: Option<String>,
    pub updated: Option<String>,
    pub why: Reason,
    pub passages: Vec<FoundPassage>,
    pub next: Option<String>,
    pub check: Vec<String>,
}

/// A file of the log or of raw/ that speaks of the words asked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FoundSource {
    pub path: String,
    pub passages: Vec<FoundPassage>,
}

/// pinax.find/2: the pages the words asked find, or with `changed` those a change of that page may have left out of
/// date. `sources` are the files of the log and of raw/ that speak of the words. `left_out` counts the review and
/// evidence pages about a person, and the files of raw/ they are about, that would have been listed. Every key is
/// always present; consumers ignore unknown keys.
#[derive(Serialize, JsonSchema)]
pub struct FindDoc {
    pub schema: SchemaName<FindDoc>,
    pub date: String,
    pub generated_at: String,
    pub store: StoreHead,
    pub words: String,
    pub changed: Option<PageRef>,
    pub current: Vec<FoundPage>,
    pub records: Vec<FoundPage>,
    pub sources: Vec<FoundSource>,
    pub left_out: usize,
}

impl Contract for FindDoc {
    const NAME: &'static str = "pinax.find";
    const MAJOR: u32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FoundView {
    changed: Option<PageRef>,
    current: Vec<FoundPage>,
    records: Vec<FoundPage>,
    sources: Vec<FoundSource>,
    left_out: usize,
}

pub fn tells_of_one_of(files: &BTreeSet<RelPath>, text: &str, links: &Files) -> bool {
    names_one_of(files, text, links) || files.iter().any(|file| text.contains(file.as_str()))
}

pub fn left_out_with(
    about_a_person: &[&Entry],
    raw: &[Entry],
    about: &dyn Fn(&Entry) -> Option<RelPath>,
    links: &Files,
) -> BTreeSet<RelPath> {
    let pages: BTreeSet<RelPath> = about_a_person.iter().map(|page| page.path.clone()).collect();
    let told: Vec<_> = about_a_person.iter().map(|page| (page.text(), links.in_text(page.text()))).collect();
    let is_told = |file: &RelPath| {
        let it = BTreeSet::from([file.clone()]);
        let leads_to_it = |link: &Link, text: &str| leads_to_one_of(&it, link, text);
        told.iter()
            .any(|(text, named)| text.contains(file.as_str()) || named.iter().any(|link| leads_to_it(link, text)))
    };
    let is_about = |file: &Entry| about(file).is_some_and(|page| pages.contains(&page));
    let goes_with_them =
        |file: &&Entry| is_told(&file.path) || is_about(file) || tells_of_one_of(&pages, file.text(), links);
    let with_them: Vec<RelPath> = raw.iter().filter(goes_with_them).map(|file| file.path.clone()).collect();
    pages.into_iter().chain(with_them).collect()
}

fn tracked(entry: &Entry) -> Vec<String> {
    let body = region::blank(entry.body());
    let named = sections(&body).into_iter().filter(|(name, _)| section_name(name) == TRACKER);
    let lines = named.flat_map(|(_, text)| of_body(text, 1)).map(|passage| passage.text);
    lines
        .map(|line| ["- ", "* ", "+ "].iter().find_map(|sign| line.strip_prefix(sign)).unwrap_or(&line).to_owned())
        .collect()
}

fn told(passages: Vec<Passage>) -> Vec<FoundPassage> {
    passages.into_iter().map(|Passage { line, text }| FoundPassage { line, text }).collect()
}

fn quoted(passages: &[FoundPassage]) -> impl Iterator<Item = String> {
    passages.iter().map(|FoundPassage { line, text }| format!("  {line}: {text}"))
}

fn cut_short(passages: &[FoundPassage]) -> impl Iterator<Item = String> {
    passages.iter().map(|FoundPassage { line, text }| format!("  {line}: {}", shortened(text, SHOWN)))
}

fn lines(head: String, under: impl Iterator<Item = String>) -> String {
    std::iter::once(head).chain(under).map(|line| line + "\n").collect()
}

impl FoundPage {
    fn of(hit: Hit<'_>, sensitive: &dyn Fn(&RelPath) -> bool) -> FoundPage {
        let Hit { entry, why, passages } = hit;
        let said = |key: &str| entry.value(key).map(|value| on_a_line(&value));
        let status = said("status");
        let goes_on = LIVE_STATUSES.iter().any(|live| status.as_deref() == Some(live.name()));
        FoundPage {
            page: Named::new(&entry.path, entry.page.as_ref(), sensitive(&entry.path)).page_ref(),
            updated: said("updated"),
            why: match why {
                Why::Found => Reason::Found,
                Why::Linked => Reason::Linked,
                Why::Parent => Reason::Parent,
            },
            passages: told(passages),
            next: said("next").filter(|_| goes_on),
            check: if goes_on { tracked(entry) } else { Vec::new() },
            status,
        }
    }

    fn head(&self) -> String {
        let title = on_a_line(&self.page.title);
        let updated = self.updated.as_ref().map(|day| format!("updated {day}"));
        let parts = [Some(self.page.path.clone()), Some(title), self.status.clone(), updated];
        parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
    }

    fn found(&self) -> String {
        lines(self.head(), cut_short(self.passages.get(..1).unwrap_or_default()))
    }

    fn left_out_of_date(&self) -> String {
        let why = match self.why {
            Reason::Found => "found",
            Reason::Linked => "linked",
            Reason::Parent => "parent",
        };
        let next = self.next.iter().map(|next| format!("  next: {next}"));
        let check = (!self.check.is_empty()).then(|| format!("  check: {}", self.check.join(", ")));
        lines(format!("{} · {why}", self.head()), quoted(&self.passages).chain(next).chain(check))
    }
}

impl FoundSource {
    fn found(&self) -> String {
        lines(self.path.clone(), cut_short(&self.passages))
    }
}

impl FoundView {
    pub fn new(
        found: Found<'_>,
        changed: Option<&RelPath>,
        catalog: &Catalog,
        sensitive: &dyn Fn(&RelPath) -> bool,
    ) -> FoundView {
        let listed = |hits: Vec<Hit<'_>>| hits.into_iter().map(|hit| FoundPage::of(hit, sensitive)).collect();
        let changed = changed.map(|path| {
            let entry = catalog.pages().iter().find(|entry| entry.path == *path);
            Named::new(path, entry.and_then(|entry| entry.page.as_ref()), sensitive(path)).page_ref()
        });
        let source =
            |Source { path, passages }: Source<'_>| FoundSource { path: path.to_string(), passages: told(passages) };
        FoundView {
            changed,
            current: listed(found.current),
            records: listed(found.records),
            sources: found.sources.into_iter().map(source).collect(),
            left_out: found.left_out,
        }
    }

    fn parts(&self) -> Vec<String> {
        if self.changed.is_some() {
            let pages: String = self.current.iter().map(FoundPage::left_out_of_date).collect();
            return Some(pages).filter(|pages| !pages.is_empty()).into_iter().collect();
        }
        let pages = |listed: &[FoundPage]| listed.iter().map(FoundPage::found).collect::<String>();
        let sources = self.sources.iter().map(FoundSource::found).collect();
        let groups = [("Current", pages(&self.current)), ("Records", pages(&self.records)), ("Sources", sources)];
        let groups = groups.into_iter().filter(|(_, listed)| !listed.is_empty());
        let groups: Vec<String> = groups.map(|(name, listed)| format!("{name}\n{listed}")).collect();
        let how_to_read = (!groups.is_empty()).then(|| format!("{HOW_TO_READ}\n"));
        how_to_read.into_iter().chain(groups).collect()
    }

    pub fn text(&self) -> String {
        let mut parts = self.parts();
        if parts.is_empty() {
            parts.push(format!("{NOTHING}\n"));
        }
        let left_out = match self.left_out {
            0 => String::new(),
            1 => "left out: 1 review or evidence page about a person\n".to_owned(),
            pages => format!("left out: {pages} review or evidence pages about a person\n"),
        };
        parts.join("\n") + &left_out
    }

    pub fn document(self, words: &str, made: Made, store: StoreHead) -> FindDoc {
        FindDoc {
            schema: SchemaName::default(),
            date: made.date,
            generated_at: made.generated_at,
            store,
            words: words.to_owned(),
            changed: self.changed,
            current: self.current,
            records: self.records,
            sources: self.sources,
            left_out: self.left_out,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_page_about_a_person_names_or_names_it_is_left_out_with_it() {
        let entry = |at: &str, text: &str| Entry::new(RelPath::new(at).expect("a path"), text.to_owned());
        let report = entry(
            "resources/n-1.md",
            "---\ntitle: T\nsource: \"[[raw/source]]\"\n---\n[[raw/linked|x]], [[Bare]] and `raw/told.md`",
        );
        let raw = [
            ("source", "x"),
            ("linked", "x"),
            ("bare", "x"),
            ("told", "x"),
            ("apart", "x"),
            ("names", "of [[N-1]]"),
            ("about", "x"),
            ("other", "of [[n-10]]"),
        ];
        let raw = raw.map(|(name, says)| entry(&format!("raw/{name}.md"), says));
        let listed: Vec<RelPath> = raw.iter().chain([&report]).map(|file| file.path.clone()).collect();
        let about = |file: &Entry| (file.slug() == "about").then(|| report.path.clone());
        let out = left_out_with(&[&report], &raw, &about, &Files::of(&listed));
        let out: Vec<&str> = out.iter().map(RelPath::as_str).collect();
        let with_it = ["raw/about.md", "raw/bare.md", "raw/linked.md", "raw/names.md", "raw/source.md", "raw/told.md"];
        assert_eq!(out, [&with_it[..], &["resources/n-1.md"]].concat());
    }
}
