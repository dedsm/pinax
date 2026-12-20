//! The store on disk: its identity (`store_key`) and its files (`DiskStore`, the disk StoreFiles).

use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

use path_clean::PathClean;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles, StoreWriter, WriteError};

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

/// Whether there is a store at `root`: a directory with anything in it (brain's `_has_store`, brain.py 8477). An empty
/// directory, or none, is no store yet.
pub fn has_store(root: &Path) -> bool {
    std::fs::read_dir(root).is_ok_and(|mut entries| entries.next().is_some())
}

/// Whether `path` is a directory (through any link): a folder a verb is given by name, the store's included.
pub fn is_dir(path: &Path) -> bool {
    path.is_dir()
}

/// The nearest folder at or above `dir` (its links resolved, as `store_key` resolves them) that holds a file named
/// `marker`, the stamp a store keeps: the store `dir` is in (brain's `_enclosing_store`, brain.py 9613); none when no
/// folder does.
pub fn enclosing(dir: &Path, marker: &str) -> Option<PathBuf> {
    store_key(dir).ancestors().find(|folder| folder.join(marker).is_file()).map(Path::to_path_buf)
}

/// The bytes of the file at `path`, a file a verb is given by name outside the store (git's commit message file, for
/// `check --commit-msg`): input the composition root reads once and hands on as a value, as it reads stdin (D-014).
pub fn read_named(path: &Path) -> std::io::Result<Vec<u8>> {
    std::fs::read(path)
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
        std::fs::read(self.root.join(path.as_str())).map_err(read_error)
    }

    fn read_prefix(&self, path: &RelPath, len: usize) -> Result<Vec<u8>, ReadError> {
        // Only a regular file (through any link): a FIFO would block the open and a device never end.
        let p = self.root.join(path.as_str());
        let meta = std::fs::metadata(&p).map_err(read_error)?;
        if !meta.is_file() {
            return Err(ReadError::Unreadable("not a regular file".to_owned()));
        }
        let mut bytes = Vec::with_capacity(len);
        let file = std::fs::File::open(&p).map_err(read_error)?;
        file.take(len as u64).read_to_end(&mut bytes).map_err(read_error)?;
        Ok(bytes)
    }
}

impl StoreWriter for DiskStore {
    fn write(&self, path: &RelPath, bytes: &[u8]) -> Result<(), WriteError> {
        let full = self.root.join(path.as_str());
        let why = |e: std::io::Error| WriteError(e.to_string());
        // A writer reaches only its store's files (D-006): no link, of a directory on the way or of the file itself,
        // carries a write out of the store, and a dangling link is never written through.
        let dangling = std::fs::symlink_metadata(&full).is_ok_and(|m| m.is_symlink()) && !full.exists();
        if dangling || !store_key(&full).starts_with(store_key(&self.root)) {
            return Err(WriteError("a link leads it out of the store".to_owned()));
        }
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).map_err(why)?;
        }
        std::fs::write(full, bytes).map_err(why)
    }

    fn replace(&self, path: &RelPath, bytes: &[u8]) -> Result<(), WriteError> {
        use std::io::Write;
        use std::os::unix::fs::PermissionsExt;
        let full = self.root.join(path.as_str());
        let why = |e: std::io::Error| WriteError(e.to_string());
        // The file must be one of the store's own, a regular file in a directory of the store's: no link, of a
        // directory on the way or of the file itself, carries the write out of it (D-006).
        let meta = std::fs::symlink_metadata(&full).map_err(why)?;
        let dir = full.parent().ok_or_else(|| WriteError("no directory".to_owned()))?;
        if !meta.is_file() || !store_key(dir).starts_with(store_key(&self.root)) {
            return Err(WriteError("a link leads it out of the store".to_owned()));
        }
        let mut file = tempfile::Builder::new().prefix(".pinax-unlock-").tempfile_in(dir).map_err(why)?;
        file.write_all(bytes).map_err(why)?;
        file.as_file()
            .set_permissions(std::fs::Permissions::from_mode(meta.permissions().mode() & 0o7777))
            .map_err(why)?;
        file.persist(&full).map_err(|e| why(e.error))?;
        Ok(())
    }

    fn remove(&self, path: &RelPath) -> Result<(), WriteError> {
        let full = self.root.join(path.as_str());
        // The file's own directory must be the store's: a linked directory never carries a removal out of it.
        if !full.parent().is_some_and(|dir| store_key(dir).starts_with(store_key(&self.root))) {
            return Err(WriteError("a link leads it out of the store".to_owned()));
        }
        std::fs::remove_file(full).map_err(|e| WriteError(e.to_string()))
    }

    fn remove_empty_dir(&self, path: &RelPath) -> Result<(), WriteError> {
        let full = self.root.join(path.as_str());
        if !store_key(&full).starts_with(store_key(&self.root)) {
            return Err(WriteError("a link leads it out of the store".to_owned()));
        }
        match std::fs::remove_dir(full) {
            Err(e) if !matches!(e.kind(), ErrorKind::NotFound | ErrorKind::DirectoryNotEmpty) => {
                Err(WriteError(e.to_string()))
            }
            _ => Ok(()),
        }
    }
}

/// A failed read as the port says it: brain's `exists()` is false for no file, a dangling link and a parent that
/// is not a directory; anything else is unreadable, for the system's reason.
fn read_error(e: std::io::Error) -> ReadError {
    match e.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => ReadError::Missing,
        _ => ReadError::Unreadable(e.to_string()),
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
    fn files_are_written_under_the_root() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        std::fs::create_dir(dir.path().join("projects")).expect("a directory");
        let store = DiskStore::new(dir.path());
        assert_eq!(store.write(&path("projects/p.md"), b"one"), Ok(()));
        assert_eq!(store.write(&path("projects/p.md"), b"two"), Ok(()));
        assert_eq!(store.read_text(&path("projects/p.md")), Ok("two".to_owned()));
        assert_eq!(store.write(&path("raw/inbox/n.md"), b"x"), Ok(()), "its directories are made");
        assert_eq!(store.read_text(&path("raw/inbox/n.md")), Ok("x".to_owned()));
        std::fs::write(dir.path().join("file"), "x").expect("a file");
        assert!(store.write(&path("file/p.md"), b"x").is_err(), "a file is no directory");
        let outside = tempfile::tempdir().expect("a temporary directory");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("ext")).expect("a link");
        std::os::unix::fs::symlink(outside.path().join("none"), dir.path().join("gone.md")).expect("a link");
        let out = Err(WriteError("a link leads it out of the store".to_owned()));
        assert_eq!(store.write(&path("ext/deep/p.md"), b"x"), out, "through a linked directory");
        assert_eq!(store.write(&path("gone.md"), b"x"), out, "through a dangling link");
        assert!(!outside.path().join("deep").exists() && !outside.path().join("none").exists());
        std::os::unix::fs::symlink(dir.path().join("projects/p.md"), dir.path().join("in.md")).expect("a link");
        assert_eq!(store.write(&path("in.md"), b"three"), Ok(()), "a link inside the store is written through");
        assert_eq!(store.read_text(&path("projects/p.md")), Ok("three".to_owned()));
    }

    #[test]
    fn a_file_is_replaced_whole_its_mode_kept_and_never_through_a_link_out() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("a temporary directory");
        let store = DiskStore::new(dir.path());
        assert_eq!(store.write(&path("projects/run.sh"), b"ciphertext"), Ok(()));
        let file = dir.path().join("projects/run.sh");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).expect("its mode");
        assert_eq!(store.replace(&path("projects/run.sh"), b"plaintext"), Ok(()));
        assert_eq!(store.read_text(&path("projects/run.sh")), Ok("plaintext".to_owned()));
        assert_eq!(std::fs::metadata(&file).expect("it").permissions().mode() & 0o7777, 0o755);
        assert_eq!(std::fs::read_dir(dir.path().join("projects")).expect("listed").count(), 1, "nothing beside it");
        assert!(store.replace(&path("projects/none.md"), b"x").is_err(), "only a file that is there");
        let outside = tempfile::tempdir().expect("a temporary directory");
        std::fs::write(outside.path().join("p.md"), "ciphertext").expect("a file");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("ext")).expect("a link");
        std::os::unix::fs::symlink(outside.path().join("p.md"), dir.path().join("l.md")).expect("a link");
        let out = Err(WriteError("a link leads it out of the store".to_owned()));
        assert_eq!(store.replace(&path("ext/p.md"), b"plaintext"), out, "through a linked directory");
        assert_eq!(store.replace(&path("l.md"), b"plaintext"), out, "a link itself");
        assert_eq!(std::fs::read(outside.path().join("p.md")).expect("read"), b"ciphertext");
    }

    #[test]
    fn a_file_is_removed_under_the_root_only() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let store = DiskStore::new(dir.path());
        assert_eq!(store.write(&path("projects/p.md"), b"x"), Ok(()));
        assert_eq!(store.remove(&path("projects/p.md")), Ok(()));
        assert!(!dir.path().join("projects/p.md").exists() && dir.path().join("projects").is_dir());
        assert!(store.remove(&path("projects/p.md")).is_err(), "no file, no removal");
        let outside = tempfile::tempdir().expect("a temporary directory");
        std::fs::write(outside.path().join("o.md"), "o").expect("a file");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("ext")).expect("a link");
        assert_eq!(store.remove(&path("ext/o.md")), Err(WriteError("a link leads it out of the store".to_owned())));
        assert!(outside.path().join("o.md").exists());
    }

    #[test]
    fn a_prefix_is_read_from_regular_files_only() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        std::fs::write(dir.path().join("a.md"), "0123456789abc").expect("a file");
        std::os::unix::fs::symlink("/dev/zero", dir.path().join("zero")).expect("a link");
        std::os::unix::fs::symlink("a.md", dir.path().join("link.md")).expect("a link");
        let store = DiskStore::new(dir.path());
        assert_eq!(store.read_prefix(&path("a.md"), 10), Ok(b"0123456789".to_vec()));
        assert_eq!(store.read_prefix(&path("link.md"), 4), Ok(b"0123".to_vec()));
        assert_eq!(store.read_prefix(&path("zero"), 10), Err(ReadError::Unreadable("not a regular file".to_owned())));
        assert_eq!(store.read_prefix(&path("none.md"), 10), Err(ReadError::Missing));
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
