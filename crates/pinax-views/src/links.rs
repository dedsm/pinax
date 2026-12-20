//! A page's backlinks, as text (`pinax links --to P`) and as pinax.links/1 (`--json`): one computed view, rendered
//! twice (brain.py 2266–2275, `cmd_links`; 10637–10662, `_links_doc` and `_link_ref`; 1635–1644, `page_ref`).
//!
//! The text is one line per page, its reference as a link writes it (the slug of a page directly under a bucket, the
//! path without `.md` deeper), sorted; or `(no pages link to <stem>)`. The document names the page and the pages that
//! link to it, each a PageRef, sorted by path; a store it cannot read has no page and none linking to it.

use pinax_kernel::relpath::RelPath;
use pinax_links::lint::Backlink;
use pinax_pages::page::{Page, reference, stem};
use schemars::JsonSchema;
use serde::Serialize;

use crate::contract::{Contract, SchemaName};
use crate::head::{Made, StoreHead};

/// A page the view names: its path, the title its frontmatter gives, when it gives one, and whether it is sensitive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub path: RelPath,
    pub title: Option<String>,
    pub sensitive: bool,
}

impl Named {
    /// The page at `path`, its frontmatter `page` when it has some, `sensitive` when its name would say who it is
    /// about (the Meetings context's sensitive set).
    pub fn new(path: &RelPath, page: Option<&Page>, sensitive: bool) -> Named {
        let title = page.and_then(|p| p.get("title")).filter(|v| !v.is_falsy()).map(|v| v.to_python_str());
        Named { path: path.clone(), title, sensitive }
    }

    fn stem(&self) -> &str {
        stem(self.path.as_str())
    }

    /// Its reference as a link writes it: the slug of a page directly under a bucket (or at the root), else its path
    /// without `.md`.
    fn reference(&self) -> &str {
        reference(self.path.as_str())
    }

    fn page_ref(&self) -> PageRef {
        PageRef {
            path: self.path.to_string(),
            stem: self.stem().to_owned(),
            title: self.title.clone().unwrap_or_else(|| self.stem().to_owned()),
            sensitive: self.sensitive,
        }
    }
}

/// A page's backlinks: the page, and the pages that link to it, sorted by path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backlinks {
    pub to: Named,
    pub from: Vec<Named>,
}

impl Backlinks {
    /// The backlinks of the page at `to` (its frontmatter `page`), `from` as the lint found them, `sensitive` saying
    /// which pages are.
    pub fn new(
        to: &RelPath,
        page: Option<&Page>,
        from: &[Backlink],
        sensitive: &dyn Fn(&RelPath) -> bool,
    ) -> Backlinks {
        let mut from: Vec<Named> =
            from.iter().map(|b| Named::new(&b.path, b.page.as_ref(), sensitive(&b.path))).collect();
        from.sort_by(|a, b| a.path.cmp(&b.path));
        Backlinks { to: Named::new(to, page, sensitive(to)), from }
    }

    /// The text form: each page's reference on a line of its own, sorted, or the line that says there is none.
    pub fn text(&self) -> String {
        if self.from.is_empty() {
            return format!("(no pages link to {})\n", self.to.stem());
        }
        let mut refs: Vec<&str> = self.from.iter().map(Named::reference).collect();
        refs.sort_unstable();
        refs.iter().map(|r| format!("{r}\n")).collect()
    }

    /// The document, made as `made` says from the store `store` says.
    pub fn document(view: Option<&Backlinks>, made: Made, store: StoreHead) -> LinksDoc {
        LinksDoc {
            schema: SchemaName::default(),
            date: made.date,
            generated_at: made.generated_at,
            store,
            to: view.map(|v| v.to.page_ref()),
            from: view.map(|v| v.from.iter().map(Named::page_ref).collect()).unwrap_or_default(),
        }
    }
}

/// A page as the contracts name it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct PageRef {
    pub path: String,
    pub stem: String,
    pub title: String,
    pub sensitive: bool,
}

/// pinax.links/1: the pages that link to a page. Every key is always present; consumers ignore unknown keys.
#[derive(Serialize, JsonSchema)]
pub struct LinksDoc {
    pub schema: SchemaName<LinksDoc>,
    pub date: String,
    pub generated_at: String,
    pub store: StoreHead,
    pub to: Option<PageRef>,
    pub from: Vec<PageRef>,
}

impl Contract for LinksDoc {
    const NAME: &'static str = "pinax.links";
    const MAJOR: u32 = 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn backlink(p: &str) -> Backlink {
        Backlink { path: path(p), page: None }
    }

    #[test]
    fn the_text_sorts_references_and_the_document_paths() {
        let view = Backlinks::new(
            &path("projects/p.md"),
            None,
            &[backlink("projects/sub/alpha.md"), backlink("areas/zeta.md")],
            &|p| p.as_str() == "areas/zeta.md",
        );
        assert_eq!(view.text(), "projects/sub/alpha\nzeta\n");
        let refs: Vec<(String, String)> = view.from.iter().map(Named::page_ref).map(|r| (r.path, r.title)).collect();
        assert_eq!(refs, [("areas/zeta.md".into(), "zeta".into()), ("projects/sub/alpha.md".into(), "alpha".into())]);
        let sensitive: Vec<bool> = view.from.iter().map(|n| n.page_ref().sensitive).collect();
        assert_eq!(sensitive, [true, false]);
    }

    #[test]
    fn none_says_so() {
        assert_eq!(Backlinks::new(&path("projects/p.md"), None, &[], &|_| false).text(), "(no pages link to p)\n");
    }

    #[test]
    fn a_page_at_the_root_is_named_by_its_slug() {
        assert_eq!(Named::new(&path("index.md"), None, false).reference(), "index");
        assert_eq!(Named::new(&path("raw/n.txt"), None, false).reference(), "n");
        assert_eq!(Named::new(&path("raw/a/n.txt"), None, false).reference(), "raw/a/n.txt");
    }
}
