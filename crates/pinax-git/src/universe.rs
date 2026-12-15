//! The store's files a page may be among (pages' PageUniverse; brain.py's `_store_md_files`): what git sees, tracked
//! files and untracked ones it does not ignore (`.gitignore`, `info/exclude`, the global excludes), so an ignored
//! draft is no page. Without git to say (no `.git` at the store's root, or git failing), every file a walk of the
//! store finds. Either way only regular files (through a link) are listed, and the walk never enters a hidden
//! directory or the top-level `tmp/`, which hold no page.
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
        names.into_iter().filter(|p| store.join(p.as_str()).is_file()).collect()
    }
}

/// The paths of `git ls-files -z`'s output; a path that is not UTF-8 or not a store path names no page.
fn names(listing: &[u8]) -> Vec<RelPath> {
    listing
        .split(|b| *b == 0)
        .filter_map(|p| std::str::from_utf8(p).ok())
        .filter_map(|p| RelPath::new(p).ok())
        .collect()
}

/// Every file under `store`, its hidden directories and `tmp/` left unread.
fn walk(store: &Path) -> Vec<RelPath> {
    let pruned = |e: &walkdir::DirEntry| {
        let name = e.file_name().to_string_lossy();
        e.file_type().is_dir() && (name.starts_with('.') || (e.depth() == 1 && name == "tmp"))
    };
    WalkDir::new(store)
        .min_depth(1)
        .into_iter()
        .filter_entry(|e| !pruned(e))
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
        assert_eq!(sorted(repo.files()), [".top.md", "a.md", "p/b.md", "p/tmp/t.md"]);
    }

    #[test]
    fn when_git_cannot_say_the_store_is_walked() {
        let (dir, _) = repo(&[(".gitignore", "ignored.md\n"), ("a.md", "a")]);
        write(dir.path(), "ignored.md", "i");
        let broken = Repo::new(
            Tool::find("git", "PINAX_GIT", Some(std::ffi::OsStr::new("/nonexistent/git")), None),
            dir.path().into(),
        );
        assert_eq!(sorted(broken.files()), [".gitignore", "a.md", "ignored.md"]);
    }
}
