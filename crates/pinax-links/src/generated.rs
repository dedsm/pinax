//! The generated files and `reindex` (brain.py 1635–1660 and 3486–3612: `page_ref`, `_dup_stems`, `has_tag`,
//! `_reindex_render`, `cmd_reindex`): index.md's region, rewritten from the pages, and each file a `GeneratedFile`
//! provides (people.md's and orgs.md's "Where they appear" column here; the Meetings context adds meetings.md), each
//! regenerated from the same parsed store, the `Catalog`.
//!
//! The pass computes; it writes nothing. What changed comes back as a value (`Reindex`), which the caller writes or,
//! for `--check`, names as stale. Its output depends on the pages alone, never on the date or the configuration: the
//! files it writes are committed.

use std::collections::BTreeSet;

use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};
use pinax_pages::discover;
use pinax_pages::frontmatter::parse;
use pinax_pages::page::{Page, Value, reference, stem};
use pinax_pages::resolve::shared_stems;

use crate::index;
use crate::region;

/// The index's path.
pub static INDEX: RelPath = RelPath::from_static(INDEX_NAME);

/// The index's path as text.
const INDEX_NAME: &str = "index.md";

/// The meetings directory's path: one of the files reindex writes, whose text the Meetings context generates through
/// the provider point (`GeneratedFile`), its path declared here once for both.
pub const MEETINGS: RelPath = RelPath::from_static("mocs/meetings.md");

/// The files reindex writes: index.md and each directory (people.md, orgs.md, and meetings.md, which the Meetings
/// context generates; brain's `_generated_files`). A commit plan leaves them to the commit that regenerates them.
pub fn written() -> Vec<RelPath> {
    std::iter::once(INDEX.clone()).chain(crate::directory::NOT_APPEARANCES).collect()
}

/// A page of the store: its frontmatter when it has some, and its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub path: RelPath,
    pub page: Option<Page>,
    text: String,
}

impl Entry {
    /// The page at `path` whose text is `text`.
    pub fn new(path: RelPath, text: String) -> Entry {
        Entry { page: parse(&text), path, text }
    }

    /// Its body: after the frontmatter, or the whole text without any.
    pub fn body(&self) -> &str {
        self.page.as_ref().map_or(&self.text, Page::body)
    }

    /// Its slug: the stem of its file.
    pub fn slug(&self) -> &str {
        stem(self.path.as_str())
    }

    /// The value of `key` as brain's truth test reads it: none when the page has none, or an empty one.
    pub fn value(&self, key: &str) -> Option<String> {
        self.page.as_ref().and_then(|p| p.get(key)).filter(|v| !v.is_falsy()).map(Value::to_python_str)
    }

    /// Whether it carries `tag` (brain's `has_tag`: `tag in tags`, so a `tags` written as text holds it as a part).
    pub fn has_tag(&self, tag: &str) -> bool {
        match self.page.as_ref().and_then(|p| p.get("tags")) {
            Some(Value::List(tags)) => tags.iter().any(|t| t == tag),
            Some(Value::Text(text)) => text.contains(tag),
            None => false,
        }
    }
}

/// The store as reindex reads it: its pages in discovery's order, and the stems more than one of its markdown files
/// has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Catalog {
    pages: Vec<Entry>,
    ambiguous: BTreeSet<String>,
}

/// A page reindex had to read and could not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreadable {
    pub path: RelPath,
    pub error: ReadError,
}

impl Catalog {
    /// The store whose files git sees are `listed`. A page gone since it was listed is passed over; one that cannot
    /// be read stops the pass (brain let the error reach its `main`).
    pub fn read(listed: &[RelPath], files: &dyn StoreFiles) -> Result<Catalog, Unreadable> {
        let mut pages = Vec::new();
        for path in discover::pages(listed) {
            match files.read_text(&path) {
                Ok(text) => pages.push(Entry::new(path, text)),
                Err(ReadError::Missing) => {}
                Err(error) => return Err(Unreadable { path, error }),
            }
        }
        Ok(Catalog::of(pages, listed))
    }

    /// The catalog of `pages`, the store's files being `listed`.
    pub fn of(pages: Vec<Entry>, listed: &[RelPath]) -> Catalog {
        let ambiguous = shared_stems(listed).into_iter().map(str::to_owned).collect();
        Catalog { pages, ambiguous }
    }

    /// The pages, in discovery's order.
    pub fn pages(&self) -> &[Entry] {
        &self.pages
    }

    /// The page at `path` as a generated file links it (brain's `page_ref`): as a link names it, but by its path when
    /// another file shares its stem, so a generated file never writes a link the gate would reject.
    pub fn reference<'a>(&self, path: &'a RelPath) -> &'a str {
        let p = path.as_str();
        if self.ambiguous.contains(stem(p)) { p.strip_suffix(".md").unwrap_or(p) } else { reference(p) }
    }
}

/// A file reindex regenerates beside index.md: the provider point another context adds its own through.
pub trait GeneratedFile {
    /// Where it is in the store.
    fn path(&self) -> RelPath;

    /// Its text regenerated from `catalog`, `old` being what it holds now; none when it holds nothing to generate.
    fn render(&self, catalog: &Catalog, old: &str) -> Option<String>;

    /// What reindex says once it has written it.
    fn refreshed(&self) -> String;
}

/// A generated file whose text changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refreshed {
    pub path: RelPath,
    pub text: String,
    /// What reindex says once it has written it.
    pub said: String,
}

/// What reindex computed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reindex {
    /// index.md's new text.
    pub index: String,
    /// Whether it differs from what index.md holds (or index.md is missing).
    pub index_stale: bool,
    /// The slugs of the index's pages without a summary, a page once for each section that lists it.
    pub missing_summary: Vec<String>,
    /// The generated files whose text changed, in the providers' order.
    pub refreshed: Vec<Refreshed>,
}

impl Reindex {
    /// The stale files' paths, index.md first, as `--check` names them.
    pub fn stale(&self) -> Vec<&str> {
        let index = self.index_stale.then_some(INDEX_NAME);
        index.into_iter().chain(self.refreshed.iter().map(|r| r.path.as_str())).collect()
    }
}

/// index.md's region regenerated from `catalog`, and each of `providers`' files that changed. A provider whose file
/// is missing or cannot be read is passed over, as brain passes a directory over; index.md that cannot be read
/// stops the pass.
pub fn reindex(
    catalog: &Catalog,
    files: &dyn StoreFiles,
    providers: &[&dyn GeneratedFile],
) -> Result<Reindex, Unreadable> {
    let old = match files.read_text(&INDEX) {
        Ok(text) => Some(text),
        Err(ReadError::Missing) => None,
        Err(error) => return Err(Unreadable { path: INDEX.clone(), error }),
    };
    let (body, missing_summary) = index::render(catalog);
    let index = region::rewrite(old.as_deref().unwrap_or(index::HEAD), &body);
    let refreshed = providers
        .iter()
        .filter_map(|provider| {
            let path = provider.path();
            let old = files.read_text(&path).ok()?;
            let text = provider.render(catalog, &old).filter(|text| *text != old)?;
            Some(Refreshed { path, text, said: provider.refreshed() })
        })
        .collect();
    Ok(Reindex { index_stale: old.as_deref() != Some(index.as_str()), index, missing_summary, refreshed })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(p: &str) -> RelPath {
        RelPath::new(p).expect("a path")
    }

    #[test]
    fn a_stem_two_markdown_files_share_is_linked_by_its_path() {
        let listed = [path("projects/a.md"), path("areas/a.md"), path("projects/b.md"), path(".trash/b.md")];
        let catalog = Catalog::of(Vec::new(), &listed);
        assert_eq!(catalog.reference(&path("projects/a.md")), "projects/a");
        assert_eq!(catalog.reference(&path("projects/b.md")), "b");
        assert_eq!(catalog.reference(&path("projects/x/c.md")), "projects/x/c");
    }

    #[test]
    fn a_tag_is_an_item_of_a_list_or_a_part_of_a_text() {
        let entry = |fm: &str| Entry::new(path("resources/p.md"), format!("---\n{fm}\n---\n"));
        assert!(entry("tags: [person, x]").has_tag("person"));
        assert!(!entry("tags: [personal]").has_tag("person"));
        assert!(entry("tags: personal").has_tag("person"));
        assert!(!entry("title: x").has_tag("person"));
    }
}
