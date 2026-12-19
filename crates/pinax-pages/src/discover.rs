//! Page discovery: which of the store's files are pages, and which are `.gitkeep`s, in brain's order (brain.py's
//! `bucket_pages`, `all_pages`, `_not_a_page_dir`, `_store_md_files` and `_store_gitkeeps`).
//!
//! A page is a `.md` file under a page bucket; a file under a hidden directory (`.git`, `.obsidian`, Obsidian's
//! `.trash`) or under the scratch folder `tmp/` is never one. Pages come bucket by bucket in the buckets' order, then
//! by path, a path compared part by part as Python compares paths (`a/x.md` before `a-b/x.md`, where the text's order
//! would put `-` first).

use pinax_kernel::relpath::RelPath;

use crate::page::stem;
use crate::schema::{Bucket, GITKEEP_NAME};

/// The directories of `path` (its parts but the last).
fn dirs(path: &RelPath) -> Vec<&str> {
    let mut parts: Vec<&str> = path.as_str().split('/').collect();
    parts.pop();
    parts
}

/// Whether `path` is out of the store's pages and files: under a hidden directory or the scratch folder `tmp/`.
pub fn is_out(path: &RelPath) -> bool {
    let dirs = dirs(path);
    dirs.first() == Some(&"tmp") || dirs.iter().any(|d| d.starts_with('.'))
}

/// The store's markdown files among `files`: each `.md` file that is not out, the files whose stems a bare `[[link]]`
/// names (brain's `_store_md_files`).
pub fn markdown(files: &[RelPath]) -> impl Iterator<Item = &RelPath> {
    files.iter().filter(|p| p.as_str().ends_with(".md") && !is_out(p))
}

/// The store's markdown files among `files` whose stem is `wanted`, by path and once each: the files a bare
/// `[[wanted]]` could name, so a new or renamed page keeps every stem store-unique.
pub fn with_stem<'f>(files: &'f [RelPath], wanted: &str) -> Vec<&'f RelPath> {
    let mut found: Vec<&RelPath> = markdown(files).filter(|p| stem(p.as_str()) == wanted).collect();
    found.sort_unstable();
    found.dedup();
    found
}

/// The bucket `path` is under, when it is under one.
pub fn bucket_of(path: &RelPath) -> Option<Bucket> {
    dirs(path).first().and_then(|d| Bucket::of_dir(d))
}

/// The parts of `path`, the key Python sorts paths by.
fn parts(path: &RelPath) -> Vec<&str> {
    path.as_str().split('/').collect()
}

/// The pages among `files`: each `.md` file under a bucket and not out, once, bucket by bucket, then by path.
pub fn pages(files: &[RelPath]) -> Vec<RelPath> {
    let mut found: Vec<(Bucket, &RelPath)> = files
        .iter()
        .filter(|p| p.as_str().ends_with(".md") && !is_out(p))
        .filter_map(|p| bucket_of(p).map(|b| (b, p)))
        .collect();
    found.sort_by(|(b1, p1), (b2, p2)| b1.cmp(b2).then_with(|| parts(p1).cmp(&parts(p2))));
    found.dedup_by(|a, b| a.1 == b.1);
    found.into_iter().map(|(_, p)| p.clone()).collect()
}

/// The `.gitkeep` files among `files` that are not out, once each, by path.
pub fn gitkeeps(files: &[RelPath]) -> Vec<RelPath> {
    let mut found: Vec<&RelPath> =
        files.iter().filter(|p| p.as_str().rsplit('/').next() == Some(GITKEEP_NAME) && !is_out(p)).collect();
    found.sort_by(|a, b| parts(a).cmp(&parts(b)));
    found.dedup();
    found.into_iter().cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(texts: &[&str]) -> Vec<RelPath> {
        texts.iter().map(|t| RelPath::new(t).expect("a path")).collect()
    }

    fn texts(paths: &[RelPath]) -> Vec<&str> {
        paths.iter().map(RelPath::as_str).collect()
    }

    #[test]
    fn hidden_directories_and_tmp_are_out() {
        for p in ["tmp/x.md", ".git/x.md", "projects/.drafts/x.md", "a/b/.c/d.md"] {
            assert!(is_out(&paths(&[p])[0]), "{p}");
        }
        for p in ["x.md", ".x.md", "projects/tmp/x.md", "projects/.gitkeep", "projects/x.md"] {
            assert!(!is_out(&paths(&[p])[0]), "{p}");
        }
    }

    #[test]
    fn pages_come_bucket_by_bucket_then_by_their_parts() {
        let files = paths(&[
            "resources/r.md",
            "projects/a-b/x.md",
            "projects/a/x.md",
            "projects/a/x.md",
            "index.md",
            "raw/n.md",
            "goals/g.md",
            "goals/g.txt",
            "archive/x.md",
            "projects/.d/x.md",
            "projects",
        ]);
        assert_eq!(
            texts(&pages(&files)),
            ["goals/g.md", "projects/a/x.md", "projects/a-b/x.md", "archive/x.md", "resources/r.md"]
        );
    }

    #[test]
    fn gitkeeps_are_anywhere_but_out() {
        let files = paths(&["raw/.gitkeep", "tmp/.gitkeep", ".h/.gitkeep", "a-b/.gitkeep", "a/.gitkeep", "x.gitkeep"]);
        assert_eq!(texts(&gitkeeps(&files)), ["a/.gitkeep", "a-b/.gitkeep", "raw/.gitkeep"]);
    }
}
