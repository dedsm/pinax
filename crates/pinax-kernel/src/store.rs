use std::fmt;

use crate::relpath::RelPath;

pub const CRYPT_HEADER: &[u8] = b"\0GITCRYPT\0";

pub const LOG_FILE: &str = "log.md";

pub const LOG_ARCHIVE_DIR: &str = "log-archive";

pub fn is_log(path: &RelPath) -> bool {
    let path = path.as_str();
    let archived = path.strip_prefix(LOG_ARCHIVE_DIR).and_then(|rest| rest.strip_prefix('/'));
    path == LOG_FILE || archived.is_some_and(|name| name.ends_with(".md"))
}

pub fn log_path() -> RelPath {
    RelPath::new(LOG_FILE).expect("log.md is a store path")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadError {
    Missing,
    Locked,
    NotText,
    Unreadable(String),
}

pub trait StoreFiles {
    fn read_raw(&self, path: &RelPath) -> Result<Vec<u8>, ReadError>;

    fn read_prefix(&self, path: &RelPath, len: usize) -> Result<Vec<u8>, ReadError> {
        let mut bytes = self.read_raw(path)?;
        bytes.truncate(len);
        Ok(bytes)
    }

    fn read_bytes(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
        plaintext(self.read_raw(path)?)
    }

    // D-082
    fn read_raw_anew(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
        self.read_raw(path)
    }

    fn read_text_anew(&self, path: &RelPath) -> Result<String, ReadError> {
        String::from_utf8(plaintext(self.read_raw_anew(path)?)?).map_err(|_| ReadError::NotText)
    }

    fn read_text(&self, path: &RelPath) -> Result<String, ReadError> {
        String::from_utf8(self.read_bytes(path)?).map_err(|_| ReadError::NotText)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteError(pub String);

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for WriteError {}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectId(String);

impl ObjectId {
    pub fn parse(text: &str) -> Option<ObjectId> {
        let hex = text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        (hex && matches!(text.len(), 40 | 64)).then(|| ObjectId(text.to_owned()))
    }

    pub fn is_zero(&self) -> bool {
        self.0.bytes().all(|b| b == b'0')
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ObjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

pub trait StoreWriter {
    fn write(&self, path: &RelPath, bytes: &[u8]) -> Result<(), WriteError>;

    fn remove(&self, path: &RelPath) -> Result<(), WriteError>;

    fn remove_empty_dir(&self, path: &RelPath) -> Result<(), WriteError> {
        let _ = path;
        Ok(())
    }

    fn replace(&self, path: &RelPath, bytes: &[u8]) -> Result<(), WriteError> {
        self.write(path, bytes)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileStood {
    pub file: u64,
    pub size: u64,
    pub modified: (i64, i64),
    pub changed: (i64, i64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkingCopy {
    pub bytes: Vec<u8>,
    pub stood: Option<FileStood>,
}

// D-082
pub trait WorkingCopies: fmt::Debug + Send + Sync {
    fn copy(&self, path: &RelPath) -> Option<WorkingCopy>;

    fn forget(&self);
}

pub fn is_ciphertext(bytes: &[u8]) -> bool {
    bytes.starts_with(CRYPT_HEADER)
}

fn plaintext(bytes: Vec<u8>) -> Result<Vec<u8>, ReadError> {
    if is_ciphertext(&bytes) { Err(ReadError::Locked) } else { Ok(bytes) }
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadError::Missing => f.write_str("missing"),
            ReadError::Locked => f.write_str("still ciphertext"),
            ReadError::NotText => f.write_str("not UTF-8 text"),
            ReadError::Unreadable(why) => write!(f, "unreadable: {why}"),
        }
    }
}

impl std::error::Error for ReadError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Revision {
    Missing,
    Blob(Vec<u8>),
    Tree,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RevisionError(pub String);

impl fmt::Display for RevisionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for RevisionError {}

pub trait Revisions {
    fn at_head(&self, path: &RelPath) -> Result<Revision, RevisionError>;

    fn in_index(&self, path: &RelPath) -> Result<Option<Vec<u8>>, RevisionError>;
}

#[cfg(any(test, feature = "testing"))]
pub use memory::{MemoryRevisions, MemoryStore};

#[cfg(any(test, feature = "testing"))]
mod memory {
    use std::collections::BTreeMap;

    use std::cell::RefCell;

    use super::{ReadError, Revision, RevisionError, Revisions, StoreFiles, StoreWriter, WriteError};
    use crate::relpath::RelPath;

    #[derive(Clone, Debug)]
    enum Entry {
        File(Vec<u8>),
        Unreadable(String),
    }

    #[derive(Clone, Debug, Default)]
    pub struct MemoryStore {
        files: RefCell<BTreeMap<RelPath, Entry>>,
    }

    impl MemoryStore {
        pub fn new() -> MemoryStore {
            MemoryStore::default()
        }

        pub fn with(mut self, path: RelPath, bytes: impl Into<Vec<u8>>) -> MemoryStore {
            self.files.get_mut().insert(path, Entry::File(bytes.into()));
            self
        }

        pub fn with_unreadable(mut self, path: RelPath, why: &str) -> MemoryStore {
            self.files.get_mut().insert(path, Entry::Unreadable(why.to_owned()));
            self
        }
    }

    impl StoreFiles for MemoryStore {
        fn read_raw(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
            match self.files.borrow().get(path) {
                None => Err(ReadError::Missing),
                Some(Entry::Unreadable(why)) => Err(ReadError::Unreadable(why.clone())),
                Some(Entry::File(bytes)) => Ok(bytes.clone()),
            }
        }
    }

    impl StoreWriter for MemoryStore {
        fn write(&self, path: &RelPath, bytes: &[u8]) -> Result<(), WriteError> {
            let mut files = self.files.borrow_mut();
            if let Some(Entry::Unreadable(why)) = files.get(path) {
                return Err(WriteError(why.clone()));
            }
            files.insert(path.clone(), Entry::File(bytes.to_vec()));
            Ok(())
        }

        fn remove(&self, path: &RelPath) -> Result<(), WriteError> {
            match self.files.borrow_mut().remove(path) {
                Some(_) => Ok(()),
                None => Err(WriteError("no such file".to_owned())),
            }
        }
    }

    #[derive(Clone, Debug)]
    pub struct MemoryRevisions {
        head: Option<BTreeMap<RelPath, Revision>>,
        index: BTreeMap<RelPath, Vec<u8>>,
    }

    impl Default for MemoryRevisions {
        fn default() -> MemoryRevisions {
            MemoryRevisions { head: Some(BTreeMap::new()), index: BTreeMap::new() }
        }
    }

    impl MemoryRevisions {
        pub fn new() -> MemoryRevisions {
            MemoryRevisions::default()
        }

        pub fn without_head() -> MemoryRevisions {
            MemoryRevisions { head: None, index: BTreeMap::new() }
        }

        pub fn with_head(mut self, path: RelPath, revision: Revision) -> MemoryRevisions {
            self.head.get_or_insert_with(BTreeMap::new).insert(path, revision);
            self
        }

        pub fn with_index(mut self, path: RelPath, bytes: impl Into<Vec<u8>>) -> MemoryRevisions {
            self.index.insert(path, bytes.into());
            self
        }
    }

    impl Revisions for MemoryRevisions {
        fn at_head(&self, path: &RelPath) -> Result<Revision, RevisionError> {
            let head = self.head.as_ref().ok_or_else(|| RevisionError("no HEAD".to_owned()))?;
            Ok(head.get(path).cloned().unwrap_or(Revision::Missing))
        }

        fn in_index(&self, path: &RelPath) -> Result<Option<Vec<u8>>, RevisionError> {
            Ok(self.index.get(path).cloned())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a store path")
    }

    #[test]
    fn ciphertext_is_locked_never_bytes() {
        let mut cipher = CRYPT_HEADER.to_vec();
        cipher.extend_from_slice(b"\x01\x02rest");
        let store = MemoryStore::new()
            .with(path("a.md"), cipher)
            .with(path("header.md"), CRYPT_HEADER)
            .with(path("part.md"), &CRYPT_HEADER[..9]);
        assert_eq!(store.read_bytes(&path("a.md")), Err(ReadError::Locked));
        assert_eq!(store.read_text(&path("a.md")), Err(ReadError::Locked));
        assert!(store.read_raw(&path("a.md")).is_ok_and(|raw| is_ciphertext(&raw)));
        assert_eq!(store.read_bytes(&path("header.md")), Err(ReadError::Locked));
        assert_eq!(store.read_bytes(&path("part.md")), Ok(CRYPT_HEADER[..9].to_vec()));
        assert_eq!(store.read_prefix(&path("a.md"), CRYPT_HEADER.len()), Ok(CRYPT_HEADER.to_vec()));
        assert_eq!(store.read_prefix(&path("part.md"), 100), Ok(CRYPT_HEADER[..9].to_vec()));
    }

    #[test]
    fn text_is_strict_utf8() {
        let store = MemoryStore::new().with(path("ok.md"), "é\n").with(path("bad.md"), b"\xff\n".to_vec());
        assert_eq!(store.read_text(&path("ok.md")), Ok("é\n".to_owned()));
        assert_eq!(store.read_text(&path("bad.md")), Err(ReadError::NotText));
        assert_eq!(store.read_bytes(&path("bad.md")), Ok(b"\xff\n".to_vec()));
    }

    #[test]
    fn revisions_read_head_and_the_index() {
        let revs = MemoryRevisions::new()
            .with_head(path(".gitattributes"), Revision::Blob(b"* x\n".to_vec()))
            .with_head(path(".git-crypt"), Revision::Tree)
            .with_index(path("a.md"), "a\n");
        assert_eq!(revs.at_head(&path(".gitattributes")), Ok(Revision::Blob(b"* x\n".to_vec())));
        assert_eq!(revs.at_head(&path(".git-crypt")), Ok(Revision::Tree));
        assert_eq!(revs.at_head(&path("a.md")), Ok(Revision::Missing));
        assert_eq!(revs.in_index(&path("a.md")), Ok(Some(b"a\n".to_vec())));
        assert_eq!(revs.in_index(&path("b.md")), Ok(None));
        assert!(MemoryRevisions::without_head().at_head(&path("a.md")).is_err());
    }

    #[test]
    fn the_memory_store_is_written_in_place() {
        let store = MemoryStore::new().with(path("a.md"), "one").with_unreadable(path("dir"), "Is a directory");
        assert_eq!(store.write(&path("a.md"), b"two"), Ok(()));
        assert_eq!(store.write(&path("new.md"), b"new"), Ok(()));
        assert_eq!(store.read_text(&path("a.md")), Ok("two".to_owned()));
        assert_eq!(store.read_text(&path("new.md")), Ok("new".to_owned()));
        assert_eq!(store.write(&path("dir"), b"x"), Err(WriteError("Is a directory".to_owned())));
    }

    #[test]
    fn missing_and_unreadable_files_say_so() {
        let store = MemoryStore::new().with_unreadable(path("dir"), "Is a directory");
        assert_eq!(store.read_text(&path("none.md")), Err(ReadError::Missing));
        assert_eq!(store.read_text(&path("dir")), Err(ReadError::Unreadable("Is a directory".to_owned())));
    }
}
