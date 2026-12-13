//! The store on disk: its identity (`store_key`) and its files (`DiskStore`, the disk StoreFiles).

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use path_clean::PathClean;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};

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

/// The store's working tree on disk, at the root the composition root chose: the disk StoreFiles. It provides the
/// raw bytes; the port reads ciphertext as `ReadError::Locked` (brain's `_read_store`, brain.py:7433).
#[derive(Clone, Debug)]
pub struct DiskStore {
    root: PathBuf,
}

impl DiskStore {
    /// The store whose root is `root` (absolute, as the composition root settled it). Nothing is read until a file
    /// is asked for, so a store that does not exist yet is a store with no files.
    pub fn new(root: impl Into<PathBuf>) -> DiskStore {
        DiskStore { root: root.into() }
    }
}

impl StoreFiles for DiskStore {
    fn read_raw(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
        match std::fs::read(self.root.join(path.as_str())) {
            Ok(bytes) => Ok(bytes),
            // brain's `exists()` is false for these: no file, a dangling link, a parent that is not a directory.
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => Err(ReadError::Missing),
            Err(e) => Err(ReadError::Unreadable(e.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::CRYPT_HEADER;

    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a store path")
    }

    #[test]
    fn files_are_read_from_the_root() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        std::fs::create_dir(dir.path().join("projects")).expect("a directory");
        std::fs::write(dir.path().join("projects/p1.md"), "# P1\n").expect("a page");
        std::fs::write(dir.path().join("bad.md"), b"\xff").expect("bytes");
        let store = DiskStore::new(dir.path());
        assert_eq!(store.read_text(&path("projects/p1.md")), Ok("# P1\n".to_owned()));
        assert_eq!(store.read_text(&path("bad.md")), Err(ReadError::NotText));
        assert_eq!(store.read_bytes(&path("bad.md")), Ok(b"\xff".to_vec()));
    }

    #[test]
    fn ciphertext_is_locked() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let mut cipher = CRYPT_HEADER.to_vec();
        cipher.extend_from_slice(b"\x00\x01 rest");
        std::fs::write(dir.path().join("a.md"), cipher).expect("ciphertext");
        std::fs::write(dir.path().join("part.md"), &CRYPT_HEADER[..9]).expect("part of the header");
        let store = DiskStore::new(dir.path());
        assert_eq!(store.read_bytes(&path("a.md")), Err(ReadError::Locked));
        assert!(store.read_raw(&path("a.md")).is_ok_and(|raw| raw.starts_with(CRYPT_HEADER)));
        assert_eq!(store.read_bytes(&path("part.md")), Ok(CRYPT_HEADER[..9].to_vec()));
    }

    #[test]
    fn what_is_not_there_is_missing_and_a_directory_unreadable() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        std::fs::write(dir.path().join("file"), "x").expect("a file");
        std::fs::create_dir(dir.path().join("dir")).expect("a directory");
        let store = DiskStore::new(dir.path());
        assert_eq!(store.read_bytes(&path("none.md")), Err(ReadError::Missing));
        assert_eq!(store.read_bytes(&path("file/below")), Err(ReadError::Missing));
        assert!(matches!(store.read_bytes(&path("dir")), Err(ReadError::Unreadable(_))));
        assert_eq!(DiskStore::new(dir.path().join("no-store")).read_bytes(&path("a")), Err(ReadError::Missing));
    }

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
