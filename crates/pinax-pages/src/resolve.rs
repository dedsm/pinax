//! A page named by slug or path (brain.py 1700–1721, `resolve_page`): what every command that names a page resolves
//! it by. Files only: a directory is never a page.
//!
//! In order: the store file the name is the path of (a path from the store's root, or an absolute path, its links
//! followed and still in the store),
//! then the same with `.md` added when it has none, then the one page whose stem is the
//! name's stem. No page is NotFound, several are Ambiguous, each with brain's message.
//!
//! One departure from brain, which read any file an absolute path named: a page is a file of the store, so an
//! absolute path outside it is resolved by its stem like any other name.
//!
//! A reference a page's field holds resolves among the store's pages as the link lint resolves a link (brain.py
//! 2301–2324, `_RefIndex`): a path form by its path, a bare name by the one page with that stem; none, or several, is
//! no page.

use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::StoreFiles;

use crate::discover;
use crate::frontmatter::parse;
use crate::page::{Page, Value, reference, stem, strip};
use crate::ports::PageUniverse;

/// Whether the store holds a file at `path`: something a read can open, never a directory.
fn is_file(files: &dyn StoreFiles, path: &RelPath) -> bool {
    files.read_prefix(path, 0).is_ok()
}

/// The page `named` names, in the store whose files are `files` and whose pages are among `universe`'s. `in_store`
/// reads a name (from the store's root, or absolute) as the store path it names once its links are followed, or none
/// when that is outside the store: the caller knows where the store is, and a link never leads a name out of it.
pub fn resolve(
    named: &str,
    in_store: &dyn Fn(&str) -> Option<RelPath>,
    universe: &dyn PageUniverse,
    files: &dyn StoreFiles,
) -> Result<RelPath, Refusal> {
    let store_path = in_store;
    let mut candidates = vec![store_path(named)];
    if !named.ends_with(".md") {
        candidates.push(store_path(&format!("{named}.md")));
    }
    if let Some(path) = candidates.into_iter().flatten().find(|p| is_file(files, p)) {
        return Ok(path);
    }
    let wanted = stem(named);
    let mut matches: Vec<RelPath> =
        discover::pages(&universe.files()).into_iter().filter(|p| stem(p.as_str()) == wanted).collect();
    match matches.len() {
        1 => Ok(matches.remove(0)),
        0 => Err(Refusal::new(RefusalCode::NotFound, format!("no page matching '{named}'"))),
        _ => {
            let paths: Vec<&str> = matches.iter().map(RelPath::as_str).collect();
            Err(Refusal::new(RefusalCode::Ambiguous, format!("ambiguous ref '{named}': {}", paths.join(", "))))
        }
    }
}

/// The target of a reference field's value: `[[x]]`, `[[a/b|label]]`, `[[x#heading]]` or bare (brain's
/// `_ref_target`).
pub fn ref_target(value: &str) -> &str {
    let v = strip(strip(value).trim_matches(['[', ']']));
    let v = v.split('#').next().unwrap_or_default();
    strip(v.split('|').next().unwrap_or_default())
}

/// The stems more than one of the store's markdown files has, among `files` (what git sees): a file under a hidden
/// directory or `tmp/` is none of them (brain's `_dup_stems` over `_store_md_files`). A link to a page with one of these
/// stems names it by its path.
pub fn shared_stems(files: &[RelPath]) -> BTreeSet<&str> {
    let markdown: BTreeSet<&RelPath> = discover::markdown(files).collect();
    let mut seen = BTreeSet::new();
    let mut shared = BTreeSet::new();
    for file in markdown {
        let s = stem(file.as_str());
        if !seen.insert(s) {
            shared.insert(s);
        }
    }
    shared
}

/// The page at `path` as a link names it (brain's `page_ref` with `_dup_stems`), `shared` being the stems more than
/// one markdown file has (`shared_stems`): its path without `.md` when its stem is one of them, else as `reference`
/// names it.
pub fn link_ref<'a>(path: &'a str, shared: &BTreeSet<&str>) -> &'a str {
    if shared.contains(stem(path)) { path.strip_suffix(".md").unwrap_or(path) } else { reference(path) }
}

/// The store's pages that have frontmatter, among `files`, in discovery's order, each read from the working tree
/// (brain's `_pages_at("worktree")` less the pages with none): what a `RefIndex` is built over. A page that is not
/// there, or cannot be read as text, is passed over; the check reports it where it judges pages.
pub fn store_pages(files: &[RelPath], store: &dyn StoreFiles) -> Vec<(RelPath, Page)> {
    discover::pages(files)
        .into_iter()
        .filter_map(|path| {
            let page = parse(&store.read_text(&path).ok()?)?;
            Some((path, page))
        })
        .collect()
}

/// The pages a reference may name: a path form by its path, a bare one by a stem only one page has.
pub struct RefIndex<'a> {
    by_path: BTreeMap<&'a str, &'a (RelPath, Page)>,
    by_stem: BTreeMap<&'a str, Vec<&'a (RelPath, Page)>>,
}

impl<'a> RefIndex<'a> {
    /// The index of `pages`, the store's pages with frontmatter.
    pub fn of(pages: &'a [(RelPath, Page)]) -> RefIndex<'a> {
        let mut index = RefIndex { by_path: BTreeMap::new(), by_stem: BTreeMap::new() };
        for entry in pages {
            let p = entry.0.as_str();
            index.by_path.insert(p.strip_suffix(".md").unwrap_or(p), entry);
            index.by_stem.entry(stem(p)).or_default().push(entry);
        }
        index
    }

    /// The page `reference` names, when exactly one does.
    pub fn resolve(&self, reference: &str) -> Option<&'a (RelPath, Page)> {
        let target = ref_target(reference);
        let target = target.strip_suffix(".md").unwrap_or(target);
        if target.is_empty() {
            return None;
        }
        if target.contains('/') {
            return self.by_path.get(target).copied();
        }
        match self.by_stem.get(target).map(Vec::as_slice) {
            Some([one]) => Some(*one),
            _ => None,
        }
    }

    /// The page `page`'s `parent` names, when exactly one does.
    pub fn parent_of(&self, page: &Page) -> Option<&'a (RelPath, Page)> {
        self.resolve(&page.get("parent").map(Value::to_python_str).unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;

    /// A store with no links: a relative name is its path, an absolute one none.
    fn relative(text: &str) -> Option<RelPath> {
        RelPath::new(text).ok()
    }
    use crate::ports::MemoryUniverse;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn store(paths: &[&str]) -> (MemoryUniverse, MemoryStore) {
        let universe = MemoryUniverse(paths.iter().map(|p| path(p)).collect());
        let files = paths.iter().fold(MemoryStore::new(), |s, p| s.with(path(p), "x"));
        (universe, files)
    }

    fn resolved(named: &str, paths: &[&str]) -> Result<String, (RefusalCode, String)> {
        let (universe, files) = store(paths);
        resolve(named, &relative, &universe, &files)
            .map(|p| p.as_str().to_owned())
            .map_err(|r| (r.code(), r.message().to_owned()))
    }

    #[test]
    fn a_path_then_the_path_with_md_then_the_stem() {
        let paths = ["projects/p.md", "areas/a.md", "raw/n.txt"];
        assert_eq!(resolved("projects/p.md", &paths), Ok("projects/p.md".into()));
        assert_eq!(resolved("./projects//p", &paths), Ok("projects/p.md".into()));
        assert_eq!(resolved("raw/n.txt", &paths), Ok("raw/n.txt".into()));
        assert_eq!(resolved("a", &paths), Ok("areas/a.md".into()));
        assert_eq!(resolved("elsewhere/a.md", &paths), Ok("areas/a.md".into()));
        assert_eq!(resolved("/abs/a.md", &paths), Ok("areas/a.md".into()));
    }

    #[test]
    fn an_absolute_path_in_the_store_is_its_file_with_or_without_md() {
        let (universe, files) = store(&["projects/p.md", "tmp/p.md", "areas/dup.md", "goals/dup.md"]);
        let absolute = |text: &str| RelPath::new(text.strip_prefix("/store/").unwrap_or(text)).ok();
        for (named, want) in
            [("/store/tmp/p.md", "tmp/p.md"), ("/store/tmp/p", "tmp/p.md"), ("/store/areas/dup", "areas/dup.md")]
        {
            assert_eq!(resolve(named, &absolute, &universe, &files).ok(), Some(path(want)), "{named}");
        }
        assert_eq!(resolve("/elsewhere/p", &absolute, &universe, &files).ok(), Some(path("projects/p.md")));
    }

    #[test]
    fn none_is_not_found_and_several_ambiguous_in_the_pages_order() {
        let paths = ["areas/dup.md", "goals/dup.md", "tmp/x.md"];
        assert_eq!(resolved("nope", &paths), Err((RefusalCode::NotFound, "no page matching 'nope'".into())));
        assert_eq!(resolved("x", &paths), Err((RefusalCode::NotFound, "no page matching 'x'".into())));
        assert_eq!(
            resolved("dup", &paths),
            Err((RefusalCode::Ambiguous, "ambiguous ref 'dup': goals/dup.md, areas/dup.md".into()))
        );
    }

    #[test]
    fn a_directory_is_no_page() {
        let (universe, _) = store(&["projects/p.md"]);
        let files = MemoryStore::new().with(path("projects/p.md"), "x").with_unreadable(path("projects"), "a dir");
        assert!(resolve("projects", &relative, &universe, &files).is_err());
    }
}
