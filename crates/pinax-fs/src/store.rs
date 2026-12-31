use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use path_clean::PathClean;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles, StoreWriter, WorkingCopies, WorkingCopy, WriteError};

use crate::memory::Memory;

// D-031
pub fn store_key(path: &Path) -> PathBuf {
    for ancestor in path.ancestors() {
        if let Ok(real) = std::fs::canonicalize(ancestor) {
            let rest = path.strip_prefix(ancestor).unwrap_or(Path::new(""));
            return real.join(rest).clean();
        }
    }
    path.to_path_buf()
}

pub fn has_store(root: &Path) -> bool {
    std::fs::read_dir(root).is_ok_and(|mut entries| entries.next().is_some())
}

pub fn is_dir(path: &Path) -> bool {
    path.is_dir()
}

pub fn enclosing(dir: &Path, marker: &str) -> Option<PathBuf> {
    store_key(dir).ancestors().find(|folder| folder.join(marker).is_file()).map(Path::to_path_buf)
}

pub fn read_named(path: &Path) -> std::io::Result<Vec<u8>> {
    std::fs::read(path)
}

#[derive(Clone, Debug)]
pub struct DiskStore {
    root: PathBuf,
    pub(crate) memory: Memory,
}

impl DiskStore {
    pub fn new(root: impl Into<PathBuf>) -> DiskStore {
        DiskStore { root: root.into(), memory: Memory::default() }
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    fn at(&self, path: &RelPath) -> PathBuf {
        self.root.join(path.as_str())
    }

    fn is_known_by_another_name(&self, full: &Path) -> bool {
        full.strip_prefix(&self.root).map_or(true, |rel| store_key(full) != store_key(&self.root).join(rel))
    }

    fn remembers_a_write(&self, full: &Path, bytes: &[u8]) {
        if self.is_known_by_another_name(full) {
            self.memory.forget();
        } else {
            self.memory.wrote(full, bytes);
        }
    }
}

const TEXT: &str = "md";

impl StoreFiles for DiskStore {
    fn read_raw(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
        self.memory.read(&self.at(path)).map(|known| known.bytes.to_vec()).map_err(read_error)
    }

    fn read_raw_anew(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
        self.memory.read_anew(&self.at(path)).map(|known| known.bytes.to_vec()).map_err(read_error)
    }

    // D-042
    fn read_prefix(&self, path: &RelPath, len: usize) -> Result<Vec<u8>, ReadError> {
        let p = self.at(path);
        let meta = std::fs::metadata(&p).map_err(read_error)?;
        if !meta.is_file() {
            return Err(ReadError::Unreadable("not a regular file".to_owned()));
        }
        if p.extension().is_some_and(|ending| ending == TEXT) {
            self.memory.read(&p).map_err(read_error)?;
        }
        self.memory.begins(&p, len).map_err(read_error)
    }
}

impl WorkingCopies for DiskStore {
    fn copy(&self, path: &RelPath) -> Option<WorkingCopy> {
        let known = self.memory.read(&self.at(path)).ok()?;
        Some(WorkingCopy { bytes: known.bytes.to_vec(), stood: known.stood })
    }

    fn forget(&self) {
        self.memory.forget();
    }
}

impl StoreWriter for DiskStore {
    fn write(&self, path: &RelPath, bytes: &[u8]) -> Result<(), WriteError> {
        let full = self.root.join(path.as_str());
        let why = |e: std::io::Error| WriteError(e.to_string());
        let dangling = std::fs::symlink_metadata(&full).is_ok_and(|m| m.is_symlink()) && !full.exists();
        if dangling || !store_key(&full).starts_with(store_key(&self.root)) {
            return Err(WriteError("a link leads it out of the store".to_owned()));
        }
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).map_err(why)?;
        }
        std::fs::write(&full, bytes).map_err(|e| {
            self.memory.forget();
            why(e)
        })?;
        self.remembers_a_write(&full, bytes);
        Ok(())
    }

    fn replace(&self, path: &RelPath, bytes: &[u8]) -> Result<(), WriteError> {
        use std::io::Write;
        use std::os::unix::fs::PermissionsExt;
        let full = self.root.join(path.as_str());
        let why = |e: std::io::Error| WriteError(e.to_string());
        let meta = std::fs::symlink_metadata(&full).map_err(why)?;
        let dir = full.parent().ok_or_else(|| WriteError("no directory".to_owned()))?;
        if !meta.is_file() || !store_key(dir).starts_with(store_key(&self.root)) {
            return Err(WriteError("a link leads it out of the store".to_owned()));
        }
        let mut file =
            tempfile::Builder::new().prefix(".pinax-unlock-").tempfile_in(dir).map_err(|e| why(e.kind().into()))?;
        file.write_all(bytes).map_err(why)?;
        file.as_file()
            .set_permissions(std::fs::Permissions::from_mode(meta.permissions().mode() & 0o7777))
            .map_err(why)?;
        file.persist(&full).map_err(|e| why(e.error))?;
        self.remembers_a_write(&full, bytes);
        Ok(())
    }

    fn remove(&self, path: &RelPath) -> Result<(), WriteError> {
        let full = self.root.join(path.as_str());
        if !full.parent().is_some_and(|dir| store_key(dir).starts_with(store_key(&self.root))) {
            return Err(WriteError("a link leads it out of the store".to_owned()));
        }
        std::fs::remove_file(&full).map_err(|e| WriteError(e.to_string()))?;
        if self.is_known_by_another_name(&full) {
            self.memory.forget();
        } else {
            self.memory.removed(&full);
        }
        Ok(())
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

fn read_error(e: std::io::Error) -> ReadError {
    match e.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => ReadError::Missing,
        _ => ReadError::Unreadable(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::CRYPT_HEADER;
    use pinax_pages::ports::PageUniverse;

    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a store path")
    }

    #[test]
    fn what_is_about_to_be_written_over_is_read_from_the_disk_and_no_text_is_shown() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        std::fs::write(dir.path().join("p.md"), "a secret").expect("a page");
        let store = DiskStore::new(dir.path());
        assert_eq!(store.read_text(&path("p.md")).as_deref(), Ok("a secret"));
        std::fs::write(dir.path().join("p.md"), "theirs").expect("another program's");
        assert_eq!(store.read_text(&path("p.md")).as_deref(), Ok("a secret"));
        assert_eq!(store.read_text_anew(&path("p.md")).as_deref(), Ok("theirs"));
        assert_eq!(store.read_text(&path("p.md")).as_deref(), Ok("theirs"));
        assert!(format!("{store:?}").contains("whole: 1"), "{store:?}");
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
    fn what_a_run_read_is_answered_again_until_it_is_forgotten() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let page = dir.path().join("p.md");
        std::fs::write(&page, "one").expect("a page");
        std::fs::write(dir.path().join("big.pdf"), "0123456789abcdef").expect("a file");
        let store = DiskStore::new(dir.path());
        assert_eq!(store.read_prefix(&path("p.md"), 1), Ok(b"o".to_vec()));
        assert_eq!(store.read_prefix(&path("big.pdf"), 2), Ok(b"01".to_vec()));
        assert_eq!(store.files().len(), 2);
        std::fs::write(&page, "another's").expect("written past the store");
        std::fs::write(dir.path().join("big.pdf"), "x").expect("written past the store");
        std::fs::write(dir.path().join("new.md"), "").expect("written past the store");
        assert_eq!(store.read_text(&path("p.md")), Ok("one".to_owned()));
        assert_eq!(store.read_prefix(&path("big.pdf"), 10), Ok(b"0123456789".to_vec()));
        assert_eq!(store.files().len(), 2);
        store.forget();
        assert_eq!(store.read_text(&path("p.md")), Ok("another's".to_owned()));
        assert_eq!(store.read_prefix(&path("big.pdf"), 10), Ok(b"x".to_vec()), "shorter than what was asked");
        assert_eq!(store.files().len(), 3);
    }

    #[test]
    fn a_copy_says_how_its_file_stood_when_it_was_read_and_nothing_of_one_the_run_wrote() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        std::fs::write(dir.path().join("p.md"), "one").expect("a page");
        let store = DiskStore::new(dir.path());
        let stood = pinax_exec::stamp::at(&dir.path().join("p.md"));
        assert!(stood.is_some());
        let read = WorkingCopy { bytes: b"one".to_vec(), stood };
        assert_eq!(store.copy(&path("p.md")), Some(read));
        assert_eq!(store.write(&path("p.md"), b"two"), Ok(()));
        assert_eq!(store.copy(&path("p.md")), Some(WorkingCopy { bytes: b"two".to_vec(), stood: None }));
        assert_eq!(store.remove(&path("p.md")), Ok(()));
        assert_eq!(store.copy(&path("p.md")), None);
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
