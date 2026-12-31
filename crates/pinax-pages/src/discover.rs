use pinax_kernel::relpath::RelPath;

use crate::event::is_raw;
use crate::page::stem;
use crate::schema::{Bucket, is_gitkeep};

fn dirs(path: &RelPath) -> Vec<&str> {
    let mut parts: Vec<&str> = path.as_str().split('/').collect();
    parts.pop();
    parts
}

pub fn is_out(path: &RelPath) -> bool {
    let dirs = dirs(path);
    dirs.first() == Some(&"tmp") || dirs.iter().any(|d| d.starts_with('.'))
}

pub fn markdown(files: &[RelPath]) -> impl Iterator<Item = &RelPath> {
    files.iter().filter(|p| p.as_str().ends_with(".md") && !is_out(p))
}

pub fn raw(files: &[RelPath]) -> Vec<&RelPath> {
    let mut found: Vec<&RelPath> = markdown(files).filter(|p| is_raw(p)).collect();
    found.sort_unstable();
    found.dedup();
    found
}

pub fn with_stem<'f>(files: &'f [RelPath], wanted: &str) -> Vec<&'f RelPath> {
    let mut found: Vec<&RelPath> = markdown(files).filter(|p| stem(p.as_str()) == wanted).collect();
    found.sort_unstable();
    found.dedup();
    found
}

pub fn bucket_of(path: &RelPath) -> Option<Bucket> {
    dirs(path).first().and_then(|d| Bucket::of_dir(d))
}

fn parts(path: &RelPath) -> Vec<&str> {
    path.as_str().split('/').collect()
}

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

pub fn gitkeeps(files: &[RelPath]) -> Vec<RelPath> {
    let mut found: Vec<&RelPath> = files.iter().filter(|p| is_gitkeep(p) && !is_out(p)).collect();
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
    fn what_was_kept_as_it_came_is_the_markdown_of_raw_at_any_depth() {
        let files =
            paths(&["raw/b.md", "raw/a/c.md", "raw/a.txt", "raw/.x/d.md", "raw.md", "projects/raw/e.md", "raw/b.md"]);
        assert_eq!(raw(&files).into_iter().map(RelPath::as_str).collect::<Vec<_>>(), ["raw/a/c.md", "raw/b.md"]);
    }

    #[test]
    fn gitkeeps_are_anywhere_but_out() {
        let files = paths(&["raw/.gitkeep", "tmp/.gitkeep", ".h/.gitkeep", "a-b/.gitkeep", "a/.gitkeep", "x.gitkeep"]);
        assert_eq!(texts(&gitkeeps(&files)), ["a/.gitkeep", "a-b/.gitkeep", "raw/.gitkeep"]);
    }
}
