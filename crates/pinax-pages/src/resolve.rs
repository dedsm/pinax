use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::StoreFiles;

use crate::discover;
use crate::frontmatter::parse;
use crate::page::{Page, Value, reference, stem, strip};
use crate::ports::PageUniverse;

fn is_file(files: &dyn StoreFiles, path: &RelPath) -> bool {
    files.read_prefix(path, 0).is_ok()
}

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

pub fn ref_target(value: &str) -> &str {
    let v = strip(strip(value).trim_matches(['[', ']']));
    let v = v.split('#').next().unwrap_or_default();
    strip(v.split('|').next().unwrap_or_default())
}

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

pub fn link_ref<'a>(path: &'a str, shared: &BTreeSet<&str>) -> &'a str {
    if shared.contains(stem(path)) { path.strip_suffix(".md").unwrap_or(path) } else { reference(path) }
}

pub fn store_pages(files: &[RelPath], store: &dyn StoreFiles) -> Vec<(RelPath, Page)> {
    discover::pages(files)
        .into_iter()
        .filter_map(|path| {
            let page = parse(&store.read_text(&path).ok()?)?;
            Some((path, page))
        })
        .collect()
}

fn is_named_history_of(name: &str, parent: &str) -> bool {
    let is_year = |text: &str| text.len() == 4 && text.bytes().all(|b| b.is_ascii_digit());
    let rest = name.strip_prefix(parent).and_then(|rest| rest.strip_prefix("-history"));
    rest.is_some_and(|rest| rest.is_empty() || rest.strip_prefix('-').is_some_and(is_year))
}

pub struct RefIndex<'a> {
    by_path: BTreeMap<&'a str, &'a (RelPath, Page)>,
    by_stem: BTreeMap<&'a str, Vec<&'a (RelPath, Page)>>,
}

impl<'a> RefIndex<'a> {
    pub fn of(pages: &'a [(RelPath, Page)]) -> RefIndex<'a> {
        let mut index = RefIndex { by_path: BTreeMap::new(), by_stem: BTreeMap::new() };
        for entry in pages {
            let p = entry.0.as_str();
            index.by_path.insert(p.strip_suffix(".md").unwrap_or(p), entry);
            index.by_stem.entry(stem(p)).or_default().push(entry);
        }
        index
    }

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

    pub fn parent_of(&self, page: &Page) -> Option<&'a (RelPath, Page)> {
        self.resolve(&page.get("parent").map(Value::to_python_str).unwrap_or_default())
    }

    pub fn page_of_history(&self, path: &RelPath, page: &Page) -> Option<&'a (RelPath, Page)> {
        self.parent_of(page).filter(|(parent, _)| is_named_history_of(stem(path.as_str()), stem(parent.as_str())))
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;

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
