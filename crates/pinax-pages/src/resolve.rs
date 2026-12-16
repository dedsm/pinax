//! A page named by slug or path (brain.py 1700–1721, `resolve_page`): what every command that names a page resolves
//! it by. Files only: a directory is never a page.
//!
//! In order: the store file the name is the path of (an absolute path the caller read as a path of the store, or a
//! path from the store's root), then the same with `.md` added when it has none, then the one page whose stem is the
//! name's stem. No page is NotFound, several are Ambiguous, each with brain's message.
//!
//! One departure from brain, which read any file an absolute path named: a page is a file of the store, so an
//! absolute path outside it is resolved by its stem like any other name.

use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::StoreFiles;

use crate::discover;
use crate::page::stem;
use crate::ports::PageUniverse;

/// Whether the store holds a file at `path`: something a read can open, never a directory.
fn is_file(files: &dyn StoreFiles, path: &RelPath) -> bool {
    files.read_prefix(path, 0).is_ok()
}

/// The page `named` names, in the store whose files are `files` and whose pages are among `universe`'s. `in_store` is
/// the store path an absolute `named` names, when it names one in the store.
pub fn resolve(
    named: &str,
    in_store: Option<&RelPath>,
    universe: &dyn PageUniverse,
    files: &dyn StoreFiles,
) -> Result<RelPath, Refusal> {
    if let Some(path) = in_store.filter(|p| is_file(files, p)) {
        return Ok(path.clone());
    }
    let mut candidates = vec![RelPath::new(named).ok()];
    if !named.ends_with(".md") {
        candidates.push(RelPath::new(&format!("{named}.md")).ok());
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

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;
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
        resolve(named, None, &universe, &files)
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
    fn an_absolute_path_in_the_store_is_its_file() {
        let (universe, files) = store(&["projects/p.md", "tmp/p.md"]);
        let named = "/store/tmp/p.md";
        assert_eq!(resolve(named, Some(&path("tmp/p.md")), &universe, &files).ok(), Some(path("tmp/p.md")));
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
        assert!(resolve("projects", None, &universe, &files).is_err());
    }
}
