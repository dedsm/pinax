use std::path::Path;

use ignore::{DirEntry, WalkBuilder};
use pinax_kernel::relpath::RelPath;
use pinax_pages::ports::PageUniverse;

use crate::store::DiskStore;

const REPOSITORY: &str = ".git";

impl PageUniverse for DiskStore {
    // D-067
    fn files(&self) -> Vec<RelPath> {
        self.memory.listed(|| listed(self.root()))
    }
}

fn listed(root: &Path) -> Vec<RelPath> {
    let is_repository = root.join(REPOSITORY).exists();
    let mut walk = WalkBuilder::new(root);
    walk.standard_filters(false).current_dir(root);
    if is_repository {
        walk.git_ignore(true).git_exclude(true).git_global(true).filter_entry(is_the_store_s);
    }
    walk.sort_by_file_name(Ord::cmp)
        .build()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_some_and(|kind| kind.is_file()))
        .filter_map(|entry| RelPath::new(entry.path().strip_prefix(root).ok()?.to_str()?).ok())
        .collect()
}

pub fn under(root: &Path, folder: &str) -> Vec<RelPath> {
    WalkBuilder::new(root.join(folder))
        .standard_filters(false)
        .sort_by_file_name(Ord::cmp)
        .build()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_some_and(|kind| !kind.is_dir()))
        .filter_map(|entry| RelPath::new(entry.path().strip_prefix(root).ok()?.to_str()?).ok())
        .collect()
}

fn is_the_store_s(entry: &DirEntry) -> bool {
    let is_another_repository = entry.depth() > 0
        && entry.file_type().is_some_and(|kind| kind.is_dir())
        && entry.path().join(REPOSITORY).exists();
    entry.file_name() != REPOSITORY && !is_another_repository
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("a temporary directory");
        files.iter().for_each(|(rel, text)| write(dir.path(), rel, text));
        dir
    }

    fn write(dir: &Path, rel: &str, text: &str) {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("directories");
        std::fs::write(path, text).expect("written");
    }

    fn files(dir: &Path) -> Vec<String> {
        DiskStore::new(dir).files().into_iter().map(|path| path.to_string()).collect()
    }

    #[test]
    fn a_repository_lists_what_no_rule_ignores_and_nothing_of_git_or_of_another() {
        let dir = store(&[
            (".git/HEAD", "ref: refs/heads/main\n"),
            (".git/info/exclude", "excluded.md\n"),
            (".gitignore", "tmp/\n/a/ignored.md\n"),
            ("a/.gitignore", "*.txt\n!kept.txt\n"),
            ("a/ignored.md", ""),
            ("a/kept.txt", ""),
            ("a/left.txt", ""),
            ("a/page.md", ""),
            ("excluded.md", ""),
            ("other/.git/HEAD", ""),
            ("other/theirs.md", ""),
            ("tmp/t.md", ""),
            (".hidden/h.md", ""),
        ]);
        assert_eq!(files(dir.path()), [".gitignore", ".hidden/h.md", "a/.gitignore", "a/kept.txt", "a/page.md"]);
    }

    #[test]
    fn a_folder_that_is_no_repository_is_walked_whole() {
        let dir = store(&[(".gitignore", "a.md\n"), ("a.md", ""), ("p/.h/c.md", ""), ("tmp/t.md", "")]);
        assert_eq!(files(dir.path()), [".gitignore", "a.md", "p/.h/c.md", "tmp/t.md"]);
    }

    #[test]
    fn a_link_is_no_file_of_the_store_wherever_it_leads() {
        let outside = store(&[("x.md", "x")]);
        let dir = store(&[(".git/HEAD", ""), ("p/real.md", "r")]);
        std::os::unix::fs::symlink(outside.path().join("x.md"), dir.path().join("p/out.md")).expect("a link");
        std::os::unix::fs::symlink("real.md", dir.path().join("p/in.md")).expect("a link");
        assert_eq!(files(dir.path()), ["p/real.md"]);
    }
}
