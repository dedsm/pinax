//! The StoreFiles port: the one way the domain reads a file of the store's working tree; the StoreWriter port, the one
//! way a computed write set reaches it; and the Revisions port, the one way it reads a path as git holds it (at HEAD,
//! in the index).
//!
//! Every read of a store file comes through it, as every read in brain comes through `_read_store` (brain.py:7433):
//! a file that is still git-crypt's ciphertext (a locked checkout, or one file left encrypted) is never handed over
//! as bytes or parsed as text; it is `ReadError::Locked`. Only `read_raw`, for a reader that looks for ciphertext,
//! sees it. The fs adapter implements the port on disk; a context's
//! domain tests hold a `MemoryStore`.

use std::fmt;

use crate::relpath::RelPath;

/// git-crypt's header: the first ten bytes of every file it encrypted (brain's `CRYPT_HEADER`).
pub const CRYPT_HEADER: &[u8] = b"\0GITCRYPT\0";

/// Why a store file was not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadError {
    /// Nothing is there (brain's `exists()` is false: no file, a dangling link, a parent that is not a directory).
    Missing,
    /// The file is still ciphertext: it starts with `CRYPT_HEADER` (brain's `StoreLocked`).
    Locked,
    /// Read as text, the bytes are not UTF-8 (brain's `UnicodeDecodeError`).
    NotText,
    /// The file is there but could not be read (brain's `OSError`): why, as the system said it.
    Unreadable(String),
}

/// The files of a store's working tree, by their paths from its root.
///
/// An implementation provides `read_raw` alone; the ciphertext rule is the trait's own, in `read_bytes` and
/// `read_text`, so no implementation can hand ciphertext to the domain as bytes.
pub trait StoreFiles {
    /// The bytes of the file at `path` as they are, ciphertext included: what an implementation provides, and what a
    /// reader that only looks for ciphertext uses (brain's header tests). Every other read is `read_bytes` or
    /// `read_text`.
    fn read_raw(&self, path: &RelPath) -> Result<Vec<u8>, ReadError>;

    /// At most the first `len` bytes of the file at `path`, as they are, ciphertext included: what a reader that
    /// only tests for git-crypt's header reads (brain's 10-byte read), so a large file is never read whole. An
    /// implementation that can read less than the whole file provides it, and reads only regular files.
    fn read_prefix(&self, path: &RelPath, len: usize) -> Result<Vec<u8>, ReadError> {
        let mut bytes = self.read_raw(path)?;
        bytes.truncate(len);
        Ok(bytes)
    }

    /// The bytes of the file at `path`; ciphertext is `ReadError::Locked`, never bytes.
    fn read_bytes(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
        plaintext(self.read_raw(path)?)
    }

    /// The file at `path` as UTF-8 text, strictly decoded.
    fn read_text(&self, path: &RelPath) -> Result<String, ReadError> {
        String::from_utf8(self.read_bytes(path)?).map_err(|_| ReadError::NotText)
    }
}

/// Why a store file was not written: the system's reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteError(pub String);

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for WriteError {}

/// A git object's id: 40 (SHA-1) or 64 (SHA-256) lowercase hexadecimal digits, as git prints them.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectId(String);

impl ObjectId {
    /// The id `text` is, or none when it is not one.
    pub fn parse(text: &str) -> Option<ObjectId> {
        let hex = text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        (hex && matches!(text.len(), 40 | 64)).then(|| ObjectId(text.to_owned()))
    }

    /// Whether it is the id of no object (all zeros): a branch's on the side that has none.
    pub fn is_zero(&self) -> bool {
        self.0.bytes().all(|b| b == b'0')
    }

    /// Its text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ObjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Writing the files of a store's working tree, by their paths from its root: how a write set a context computed is
/// applied. The fs adapter implements it on disk.
pub trait StoreWriter {
    /// Replaces the file at `path` with `bytes`, making it, and the directories above it, when they are not there.
    fn write(&self, path: &RelPath, bytes: &[u8]) -> Result<(), WriteError>;

    /// Removes the file at `path` (a link itself, never what it leads to); the directories above it stay.
    fn remove(&self, path: &RelPath) -> Result<(), WriteError>;

    /// Removes the directory at `path` when it is empty (a series' folder its pages moved out of); one that holds
    /// anything, or is not there, stays as it is. An implementation with no directories has nothing to remove.
    fn remove_empty_dir(&self, path: &RelPath) -> Result<(), WriteError> {
        let _ = path;
        Ok(())
    }

    /// Replaces the existing file at `path` with `bytes` in one step, its mode kept: a new file beside it, renamed
    /// over it, so a reader sees the old bytes or the new, never part of them (an unlock's decrypted file). An
    /// implementation that cannot do better writes it (`write`).
    fn replace(&self, path: &RelPath, bytes: &[u8]) -> Result<(), WriteError> {
        self.write(path, bytes)
    }
}

/// Whether `bytes` are git-crypt's ciphertext: they start with its header.
pub fn is_ciphertext(bytes: &[u8]) -> bool {
    bytes.starts_with(CRYPT_HEADER)
}

/// The bytes a store file holds, or `ReadError::Locked` when they are ciphertext: the one place the rule is written.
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

/// What HEAD holds at a path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Revision {
    /// Nothing: HEAD has no entry there.
    Missing,
    /// A file (a blob: a regular file, an executable or a symbolic link), its bytes as git stores them: the clean
    /// filter's output, so ciphertext for a path git-crypt encrypts.
    Blob(Vec<u8>),
    /// A directory (a tree), or a submodule: an entry with no bytes of its own.
    Tree,
}

/// Why a revision could not be read: no HEAD yet (a repository with no commit), or git could not say. The text is
/// git's (or the runner's) own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RevisionError(pub String);

impl fmt::Display for RevisionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for RevisionError {}

/// A store's paths as git holds them: at HEAD and in the index, by their paths from the store's root. The git
/// adapter implements it; a context's domain tests hold a `MemoryRevisions`.
///
/// The bytes are git's as it stores them, never smudged: ciphertext stays ciphertext, and only a reader that knows
/// the path is plaintext by rule (the fixed files) reads them as text.
pub trait Revisions {
    /// What HEAD holds at `path`.
    fn at_head(&self, path: &RelPath) -> Result<Revision, RevisionError>;

    /// The bytes the index holds at `path` (stage 0), or `None` when the index has no file there.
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

    /// What the in-memory store holds at a path.
    #[derive(Clone, Debug)]
    enum Entry {
        File(Vec<u8>),
        Unreadable(String),
    }

    /// A store's files in memory: the in-memory StoreFiles a context's domain tests hold.
    #[derive(Clone, Debug, Default)]
    pub struct MemoryStore {
        files: RefCell<BTreeMap<RelPath, Entry>>,
    }

    impl MemoryStore {
        /// A store with no files.
        pub fn new() -> MemoryStore {
            MemoryStore::default()
        }

        /// The same store, with `bytes` at `path`.
        pub fn with(mut self, path: RelPath, bytes: impl Into<Vec<u8>>) -> MemoryStore {
            self.files.get_mut().insert(path, Entry::File(bytes.into()));
            self
        }

        /// The same store, with a file at `path` that cannot be read, for `why`.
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

    /// Writing replaces the file in memory; a file that cannot be read cannot be written either.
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

    /// A repository's HEAD and index in memory: the in-memory Revisions a context's domain tests hold. With no HEAD
    /// (`without_head`), every read at HEAD fails, as it does in a repository with no commit.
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
        /// A HEAD and an index with nothing in them.
        pub fn new() -> MemoryRevisions {
            MemoryRevisions::default()
        }

        /// A repository with no commit: no HEAD to read.
        pub fn without_head() -> MemoryRevisions {
            MemoryRevisions { head: None, index: BTreeMap::new() }
        }

        /// The same repository, with HEAD holding `revision` at `path`.
        pub fn with_head(mut self, path: RelPath, revision: Revision) -> MemoryRevisions {
            self.head.get_or_insert_with(BTreeMap::new).insert(path, revision);
            self
        }

        /// The same repository, with the index holding `bytes` at `path`.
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
