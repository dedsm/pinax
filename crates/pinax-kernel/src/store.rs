//! The StoreFiles port: the one way the domain reads a file of the store's working tree.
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

    /// The bytes of the file at `path`; ciphertext is `ReadError::Locked`, never bytes.
    fn read_bytes(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
        plaintext(self.read_raw(path)?)
    }

    /// The file at `path` as UTF-8 text, strictly decoded.
    fn read_text(&self, path: &RelPath) -> Result<String, ReadError> {
        String::from_utf8(self.read_bytes(path)?).map_err(|_| ReadError::NotText)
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

#[cfg(any(test, feature = "testing"))]
pub use memory::MemoryStore;

#[cfg(any(test, feature = "testing"))]
mod memory {
    use std::collections::BTreeMap;

    use super::{ReadError, StoreFiles};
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
        files: BTreeMap<RelPath, Entry>,
    }

    impl MemoryStore {
        /// A store with no files.
        pub fn new() -> MemoryStore {
            MemoryStore::default()
        }

        /// The same store, with `bytes` at `path`.
        pub fn with(mut self, path: RelPath, bytes: impl Into<Vec<u8>>) -> MemoryStore {
            self.files.insert(path, Entry::File(bytes.into()));
            self
        }

        /// The same store, with a file at `path` that cannot be read, for `why`.
        pub fn with_unreadable(mut self, path: RelPath, why: &str) -> MemoryStore {
            self.files.insert(path, Entry::Unreadable(why.to_owned()));
            self
        }
    }

    impl StoreFiles for MemoryStore {
        fn read_raw(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
            match self.files.get(path) {
                None => Err(ReadError::Missing),
                Some(Entry::Unreadable(why)) => Err(ReadError::Unreadable(why.clone())),
                Some(Entry::File(bytes)) => Ok(bytes.clone()),
            }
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
    }

    #[test]
    fn text_is_strict_utf8() {
        let store = MemoryStore::new().with(path("ok.md"), "é\n").with(path("bad.md"), b"\xff\n".to_vec());
        assert_eq!(store.read_text(&path("ok.md")), Ok("é\n".to_owned()));
        assert_eq!(store.read_text(&path("bad.md")), Err(ReadError::NotText));
        assert_eq!(store.read_bytes(&path("bad.md")), Ok(b"\xff\n".to_vec()));
    }

    #[test]
    fn missing_and_unreadable_files_say_so() {
        let store = MemoryStore::new().with_unreadable(path("dir"), "Is a directory");
        assert_eq!(store.read_text(&path("none.md")), Err(ReadError::Missing));
        assert_eq!(store.read_text(&path("dir")), Err(ReadError::Unreadable("Is a directory".to_owned())));
    }
}
