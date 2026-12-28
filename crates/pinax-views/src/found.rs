use pinax_kernel::relpath::RelPath;
use pinax_links::generated::{Catalog, Entry};
use pinax_links::headings::sections;
use pinax_links::region;
use pinax_pages::schema::LIVE_STATUSES;
use pinax_pages::statelint::{TRACKER, section_name};
use pinax_search::passages::of_body;
use pinax_search::search::{Found, Hit, Why};
use schemars::JsonSchema;
use serde::Serialize;

use crate::contract::{Contract, SchemaName};
use crate::head::{Made, StoreHead};
use crate::links::{Named, PageRef};
use crate::words::on_a_line;

const NOTHING: &str = "nothing found";

const HOW_TO_READ: &str = "Excerpts only: open whole the first ten of Current and the first five of Records before you \
                           answer, and search once more in other words.";

/// Why a page is listed: the words asked are in it, it links to the page that changed or that page to it, or it is that
/// page's parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Reason {
    Found,
    Linked,
    Parent,
}

/// A passage near the words asked, and the line of the page's file it begins on.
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

/// pinax.find/1: the pages the words asked find, or with `changed` those a change of that page may have left out of
/// date. `left_out` counts the review and evidence pages about a person that would have been listed. Every key is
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
    pub left_out: usize,
}

impl Contract for FindDoc {
    const NAME: &'static str = "pinax.find";
    const MAJOR: u32 = 1;
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Listed {
    reference: String,
    page: FoundPage,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FoundView {
    changed: Option<PageRef>,
    current: Vec<Listed>,
    records: Vec<Listed>,
    left_out: usize,
}

fn tracked(entry: &Entry) -> Vec<String> {
    let body = region::blank(entry.body());
    let named = sections(&body).into_iter().filter(|(name, _)| section_name(name) == TRACKER);
    let lines = named.flat_map(|(_, text)| of_body(text, 1)).map(|passage| passage.text);
    lines
        .map(|line| ["- ", "* ", "+ "].iter().find_map(|sign| line.strip_prefix(sign)).unwrap_or(&line).to_owned())
        .collect()
}

impl Listed {
    fn of(hit: Hit<'_>, catalog: &Catalog, sensitive: &dyn Fn(&RelPath) -> bool) -> Listed {
        let Hit { entry, why, passages } = hit;
        let said = |key: &str| entry.value(key).map(|value| on_a_line(&value));
        let status = said("status");
        let goes_on = LIVE_STATUSES.iter().any(|live| status.as_deref() == Some(live.name()));
        let page = FoundPage {
            page: Named::new(&entry.path, entry.page.as_ref(), sensitive(&entry.path)).page_ref(),
            updated: said("updated"),
            why: match why {
                Why::Found => Reason::Found,
                Why::Linked => Reason::Linked,
                Why::Parent => Reason::Parent,
            },
            passages: passages.into_iter().map(|p| FoundPassage { line: p.line, text: p.text }).collect(),
            next: said("next").filter(|_| goes_on),
            check: if goes_on { tracked(entry) } else { Vec::new() },
            status,
        };
        Listed { reference: catalog.reference(&entry.path).to_owned(), page }
    }

    fn text(&self, says_why: bool) -> String {
        let FoundPage { page, status, updated, why, passages, next, check } = &self.page;
        let why = says_why.then_some(match why {
            Reason::Found => "found",
            Reason::Linked => "linked",
            Reason::Parent => "parent",
        });
        let head = [
            Some(format!("[[{}]] {}", self.reference, on_a_line(&page.title))),
            status.clone(),
            updated.as_ref().map(|day| format!("updated {day}")),
            why.map(str::to_owned),
        ];
        let head = head.into_iter().flatten().collect::<Vec<_>>().join(" · ");
        let passages = passages.iter().map(|passage| format!("  {}: {}", passage.line, passage.text));
        let next = next.iter().map(|next| format!("  next: {next}"));
        let check = (!check.is_empty()).then(|| format!("  check: {}", check.join(", ")));
        let lines = std::iter::once(head).chain(passages).chain(next).chain(check);
        lines.map(|line| line + "\n").collect()
    }
}

impl FoundView {
    pub fn new(
        found: Found<'_>,
        changed: Option<&RelPath>,
        catalog: &Catalog,
        sensitive: &dyn Fn(&RelPath) -> bool,
    ) -> FoundView {
        let listed = |hits: Vec<Hit<'_>>| hits.into_iter().map(|hit| Listed::of(hit, catalog, sensitive)).collect();
        let changed = changed.map(|path| {
            let entry = catalog.pages().iter().find(|entry| entry.path == *path);
            Named::new(path, entry.and_then(|entry| entry.page.as_ref()), sensitive(path)).page_ref()
        });
        FoundView { changed, current: listed(found.current), records: listed(found.records), left_out: found.left_out }
    }

    pub fn text(&self) -> String {
        let is_around_a_change = self.changed.is_some();
        let pages = |listed: &[Listed]| listed.iter().map(|page| page.text(is_around_a_change)).collect::<String>();
        let groups = [("Current", &self.current), ("Records", &self.records)];
        let groups = groups.into_iter().filter(|(_, listed)| !listed.is_empty());
        let mut parts: Vec<String> = if is_around_a_change {
            groups.map(|(_, listed)| pages(listed)).collect()
        } else {
            groups.map(|(name, listed)| format!("{name}\n{}", pages(listed))).collect()
        };
        if parts.is_empty() {
            parts.push(format!("{NOTHING}\n"));
        } else if !is_around_a_change {
            parts.insert(0, format!("{HOW_TO_READ}\n"));
        }
        let left_out = match self.left_out {
            0 => String::new(),
            1 => "left out: 1 review or evidence page about a person\n".to_owned(),
            pages => format!("left out: {pages} review or evidence pages about a person\n"),
        };
        parts.join("\n") + &left_out
    }

    pub fn document(self, words: &str, made: Made, store: StoreHead) -> FindDoc {
        let pages = |listed: Vec<Listed>| listed.into_iter().map(|listed| listed.page).collect();
        FindDoc {
            schema: SchemaName::default(),
            date: made.date,
            generated_at: made.generated_at,
            store,
            words: words.to_owned(),
            changed: self.changed,
            current: pages(self.current),
            records: pages(self.records),
            left_out: self.left_out,
        }
    }
}
