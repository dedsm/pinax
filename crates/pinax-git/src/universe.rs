//! The store's files a page may be among (pages' PageUniverse; brain.py's `_store_md_files`): what git sees, tracked
//! files and untracked ones it does not ignore (`.gitignore`, `info/exclude`, the global excludes), so an ignored
//! draft is no page. Without git to say (no `.git` at the store's root, or git failing), every file a walk of the
//! store finds. Either way only regular files are listed, and only those that are in the store once links are
//! followed: a link to a file outside the store (a page, a `.gitkeep`) is no file of the store, so no writer reaches
//! out of the store through one (brain wrote through such a page link, and skipped every linked `.gitkeep`). The
//! walk lists every file: which are pages, and that hidden directories and `tmp/` hold none, is `pages::discover`'s
//! (D-006).
//!
//! The walk is `walkdir`'s (D-003).

use std::path::Path;

use pinax_kernel::relpath::RelPath;
use pinax_pages::ports::PageUniverse;
use walkdir::WalkDir;

use crate::repo::Repo;

impl PageUniverse for Repo {
    fn files(&self) -> Vec<RelPath> {
        let store = self.git.store();
        let listed = if store.join(".git").exists() {
            self.git.run(["ls-files", "--cached", "--others", "--exclude-standard", "-z"]).ok()
        } else {
            None
        };
        let names = match listed {
            Some(listing) => names(&listing),
            None => walk(store),
        };
        let Ok(root) = store.canonicalize() else { return Vec::new() };
        names.into_iter().filter(|p| in_store(&root, &store.join(p.as_str()))).collect()
    }
}

/// Whether `path` is a regular file whose real path, its links followed, is under `root` (the store's real path).
fn in_store(root: &Path, path: &Path) -> bool {
    path.is_file() && path.canonicalize().is_ok_and(|real| real.starts_with(root))
}

/// The paths of `git ls-files -z`'s output; a path that is not UTF-8 or not a store path names no page.
fn names(listing: &[u8]) -> Vec<RelPath> {
    listing
        .split(|b| *b == 0)
        .filter_map(|p| std::str::from_utf8(p).ok())
        .filter_map(|p| RelPath::new(p).ok())
        .collect()
}

/// Every file under `store`.
fn walk(store: &Path) -> Vec<RelPath> {
    WalkDir::new(store)
        .min_depth(1)
        .into_iter()
        .filter_map(Result::ok)
        .filter_map(|e| e.path().strip_prefix(store).ok().and_then(|p| p.to_str()).and_then(|p| RelPath::new(p).ok()))
        .collect()
}

#[cfg(test)]
mod tests {
    use pinax_exec::tool::Tool;

    use super::*;
    use crate::repo::tests::{git, repo};

    fn sorted(mut files: Vec<RelPath>) -> Vec<String> {
        files.sort();
        files.into_iter().map(|p| p.as_str().to_owned()).collect()
    }

    fn write(dir: &Path, rel: &str, text: &str) {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().expect("a parent")).expect("directories");
        std::fs::write(p, text).expect("written");
    }

    #[test]
    fn git_says_what_it_sees() {
        let (dir, repo) = repo(&[(".gitignore", "ignored.md\n"), ("a.md", "a")]);
        write(dir.path(), "new.md", "n");
        write(dir.path(), "ignored.md", "i");
        write(dir.path(), "sub/deep.md", "d");
        git(dir.path(), &["rm", "-q", "--cached", "a.md"]);
        git(dir.path(), &["add", "sub/deep.md"]);
        std::fs::remove_file(dir.path().join("sub/deep.md")).expect("removed");
        assert_eq!(sorted(repo.files()), [".gitignore", "a.md", "new.md"], "deleted files are no files");
    }

    #[test]
    fn without_git_the_store_is_walked() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        for rel in ["a.md", "p/b.md", "p/.h/c.md", ".obsidian/x.md", "tmp/t.md", "p/tmp/t.md", ".top.md"] {
            write(dir.path(), rel, "x");
        }
        let repo = Repo::new(Tool::find("git", "PINAX_GIT", None, None), dir.path().to_path_buf());
        let files = sorted(repo.files());
        assert_eq!(files, [".obsidian/x.md", ".top.md", "a.md", "p/.h/c.md", "p/b.md", "p/tmp/t.md", "tmp/t.md"]);
    }

    #[test]
    fn a_link_out_of_the_store_is_no_file_of_it() {
        let outside = tempfile::tempdir().expect("a temporary directory");
        write(outside.path(), "empty", "");
        write(outside.path(), "x.md", "x");
        let (dir, repo) = repo(&[("a.md", "a")]);
        write(dir.path(), "p/real.md", "r");
        std::os::unix::fs::symlink(outside.path().join("empty"), dir.path().join(".gitkeep")).expect("a link");
        std::os::unix::fs::symlink(outside.path().join("x.md"), dir.path().join("p/out.md")).expect("a link");
        std::os::unix::fs::symlink("real.md", dir.path().join("p/in.md")).expect("a link");
        assert_eq!(sorted(repo.files()), ["a.md", "p/in.md", "p/real.md"]);
    }

    #[test]
    fn when_git_cannot_say_the_store_is_walked() {
        let (dir, _) = repo(&[(".gitignore", "ignored.md\n"), ("a.md", "a")]);
        write(dir.path(), "ignored.md", "i");
        let broken = Repo::new(
            Tool::find("git", "PINAX_GIT", Some(std::ffi::OsStr::new("/nonexistent/git")), None),
            dir.path().into(),
        );
        let files = sorted(broken.files());
        assert!(files.iter().any(|f| f.starts_with(".git/")), "the walk lists the git directory too");
        let outside_git: Vec<&str> = files.iter().map(String::as_str).filter(|f| !f.starts_with(".git/")).collect();
        assert_eq!(outside_git, [".gitignore", "a.md", "ignored.md"]);
    }
}
