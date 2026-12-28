use std::collections::BTreeSet;

use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};
use pinax_pages::discover;
use pinax_pages::frontmatter::parse;
use pinax_pages::page::{Page, Value, reference, stem};
use pinax_pages::resolve::shared_stems;

use crate::index;
use crate::region;

pub static INDEX: RelPath = RelPath::from_static(INDEX_NAME);

const INDEX_NAME: &str = "index.md";

pub const MEETINGS: RelPath = RelPath::from_static("mocs/meetings.md");

pub fn written() -> Vec<RelPath> {
    std::iter::once(INDEX.clone()).chain(crate::directory::NOT_APPEARANCES).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub path: RelPath,
    pub page: Option<Page>,
    text: String,
}

impl Entry {
    pub fn new(path: RelPath, text: String) -> Entry {
        Entry { page: parse(&text), path, text }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn body(&self) -> &str {
        self.page.as_ref().map_or(&self.text, Page::body)
    }

    pub fn slug(&self) -> &str {
        stem(self.path.as_str())
    }

    pub fn value(&self, key: &str) -> Option<String> {
        self.page.as_ref().and_then(|p| p.get(key)).filter(|v| !v.is_falsy()).map(Value::to_python_str)
    }

    pub fn has_tag(&self, tag: &str) -> bool {
        match self.page.as_ref().and_then(|p| p.get("tags")) {
            Some(Value::List(tags)) => tags.iter().any(|t| t == tag),
            Some(Value::Text(text)) => text.contains(tag),
            None => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Catalog {
    pages: Vec<Entry>,
    ambiguous: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreadable {
    pub path: RelPath,
    pub error: ReadError,
}

impl Catalog {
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

    pub fn of(pages: Vec<Entry>, listed: &[RelPath]) -> Catalog {
        let ambiguous = shared_stems(listed).into_iter().map(str::to_owned).collect();
        Catalog { pages, ambiguous }
    }

    pub fn pages(&self) -> &[Entry] {
        &self.pages
    }

    pub fn reference<'a>(&self, path: &'a RelPath) -> &'a str {
        let p = path.as_str();
        if self.ambiguous.contains(stem(p)) { p.strip_suffix(".md").unwrap_or(p) } else { reference(p) }
    }
}

pub trait GeneratedFile {
    fn path(&self) -> RelPath;

    fn render(&self, catalog: &Catalog, old: &str) -> Option<String>;

    fn refreshed(&self) -> String;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refreshed {
    pub path: RelPath,
    pub text: String,
    pub said: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reindex {
    pub index: String,
    pub index_stale: bool,
    pub missing_summary: Vec<String>,
    pub refreshed: Vec<Refreshed>,
}

impl Reindex {
    pub fn stale(&self) -> Vec<&str> {
        let index = self.index_stale.then_some(INDEX_NAME);
        index.into_iter().chain(self.refreshed.iter().map(|r| r.path.as_str())).collect()
    }
}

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
