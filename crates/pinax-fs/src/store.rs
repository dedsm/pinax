//! The store on disk.

use std::path::{Path, PathBuf};

use path_clean::PathClean;

/// `path` with every symlink resolved in its longest leading part that exists, the rest kept as written: brain's
/// `_store_key` (brain.py:1134, Python's non-strict `Path.resolve`), so two names of one store compare equal and a
/// link to the default store is the default store. Neither `std::fs::canonicalize` (it needs the whole path to
/// exist) nor a crate we found resolves part of a path, so this walks the ancestors to the first that canonicalizes
/// (D-003).
pub fn store_key(path: &Path) -> PathBuf {
    for ancestor in path.ancestors() {
        if let Ok(real) = std::fs::canonicalize(ancestor) {
            let rest = path.strip_prefix(ancestor).unwrap_or(Path::new(""));
            return real.join(rest).clean();
        }
    }
    path.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_existing_path_is_resolved_and_the_rest_kept() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let real = std::fs::canonicalize(dir.path()).expect("the directory resolves");
        assert_eq!(store_key(dir.path()), real);
        assert_eq!(store_key(&dir.path().join("missing/./store")), real.join("missing/store"));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_is_the_store_it_names() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let target = dir.path().join("store");
        std::fs::create_dir(&target).expect("the store");
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&target, &link).expect("the link");
        assert_eq!(store_key(&link), store_key(&target));
        assert_eq!(store_key(&link.join("sub")), store_key(&target).join("sub"));
    }
}
