//! The Index port: the repository's index and HEAD as a commit stages and records them (brain's `_git_store` calls
//! in `cmd_commit`, `_classify_path`, `_git_add`, `_stage_text` and `_reindex_staged`). The git adapter implements
//! it; the domain tests hold a `MemoryIndex`.

use std::collections::BTreeMap;
use std::fmt;

use pinax_kernel::relpath::RelPath;

/// Why the index could not be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IndexError {
    /// git failed: why, as it said.
    Git(String),
    /// A verb that records a commit, refused while the fixed clock is in force and the store has not opted in: the
    /// refusal's text, as the composition root worded it.
    FixedClock(String),
}

impl fmt::Display for IndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IndexError::Git(why) | IndexError::FixedClock(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for IndexError {}

/// A blob written to the repository: its id, and the first bytes git stored, which say whether it is ciphertext.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blob {
    pub id: String,
    pub head: Vec<u8>,
}

/// How a `git commit` ended: whether it recorded the commit, and what it printed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    pub ok: bool,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

/// The repository's index and HEAD, by paths from the store's root.
pub trait Index {
    /// Whether the index holds `path`, or a file under it when it is a directory (`ls-files --error-unmatch`).
    fn tracks(&self, path: &RelPath) -> Result<bool, IndexError>;

    /// Whether HEAD holds `path` (a file or a directory); false when there is no HEAD.
    fn in_head(&self, path: &RelPath) -> Result<bool, IndexError>;

    /// The paths whose staged content differs from HEAD's (`diff --cached --name-only -z`), a rename as its new path
    /// alone when `renames`, as both of its paths when not. git's own names, never quoted.
    fn staged(&self, renames: bool) -> Result<Vec<String>, IndexError>;

    /// Stages `paths` as they are in the working tree, a path gone from it as a deletion (`add -A`).
    fn add(&self, paths: &[RelPath]) -> Result<(), IndexError>;

    /// The text the index holds at `path`, decrypted; none when it holds no file there.
    fn staged_text(&self, path: &RelPath) -> Result<Option<String>, IndexError>;

    /// The texts the index holds at `paths`, decrypted, each it holds; read once, as the commit records them.
    fn staged_texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, IndexError>;

    /// Every path the index holds (`ls-files --cached`).
    fn listed(&self) -> Result<Vec<RelPath>, IndexError>;

    /// Writes `text` as a blob, through the filter `path` takes (`hash-object -w --path`): encrypted, for a path
    /// git-crypt encrypts. Nothing is staged.
    fn hash(&self, path: &RelPath, text: &str) -> Result<Blob, IndexError>;

    /// Stages the blob `id` at `path` (a regular file), whatever the working tree holds.
    fn place(&self, path: &RelPath, id: &str) -> Result<(), IndexError>;

    /// Whether anything is staged: the index's blobs differ from HEAD's (`diff --cached --quiet --no-textconv`).
    fn has_staged(&self) -> Result<bool, IndexError>;

    /// Records what is staged as a commit with `message`; `IndexError::FixedClock` when the fixed clock refuses it.
    fn commit(&self, message: &str) -> Result<Recorded, IndexError>;
}

#[cfg(any(test, feature = "testing"))]
pub use memory::MemoryIndex;

#[cfg(any(test, feature = "testing"))]
mod memory {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use pinax_kernel::relpath::RelPath;
    use pinax_kernel::store::{CRYPT_HEADER, StoreFiles};

    use super::{Blob, Index, IndexError, Recorded};

    /// HEAD, the index and the working tree in memory: the in-memory Index the domain tests hold. Its working tree is
    /// a `StoreFiles` it is given; a path under `plain/` hashes to plaintext, every other to ciphertext, as a store
    /// whose clean filter skips `plain/` would.
    #[derive(Debug, Default)]
    pub struct MemoryIndex<W> {
        head: BTreeMap<String, String>,
        index: RefCell<BTreeMap<String, String>>,
        blobs: RefCell<BTreeMap<String, String>>,
        working: W,
        /// Whether the clean filter passes every path through as plaintext.
        plain_filter: bool,
        /// The messages committed, in order.
        pub commits: RefCell<Vec<String>>,
    }

    impl<W: StoreFiles> MemoryIndex<W> {
        /// HEAD and the index both holding `head`, over the working tree `working`.
        pub fn new(head: &[(&str, &str)], working: W) -> MemoryIndex<W> {
            let head: BTreeMap<String, String> = head.iter().map(|(p, t)| ((*p).to_owned(), (*t).to_owned())).collect();
            MemoryIndex {
                index: RefCell::new(head.clone()),
                head,
                blobs: RefCell::default(),
                working,
                plain_filter: false,
                commits: RefCell::default(),
            }
        }

        /// The same repository, with `text` staged at `path`.
        pub fn staging(self, path: &str, text: &str) -> MemoryIndex<W> {
            self.index.borrow_mut().insert(path.to_owned(), text.to_owned());
            self
        }

        /// The same repository, whose clean filter encrypts nothing.
        pub fn with_plain_filter(mut self) -> MemoryIndex<W> {
            self.plain_filter = true;
            self
        }

        /// The text the index holds at `path`.
        pub fn indexed(&self, path: &str) -> Option<String> {
            self.index.borrow().get(path).cloned()
        }

        fn under(map: &BTreeMap<String, String>, path: &str) -> bool {
            map.keys().any(|k| k == path || k.starts_with(&format!("{path}/")))
        }
    }

    impl<W: StoreFiles> Index for MemoryIndex<W> {
        fn tracks(&self, path: &RelPath) -> Result<bool, IndexError> {
            Ok(Self::under(&self.index.borrow(), path.as_str()))
        }

        fn in_head(&self, path: &RelPath) -> Result<bool, IndexError> {
            Ok(Self::under(&self.head, path.as_str()))
        }

        fn staged(&self, _renames: bool) -> Result<Vec<String>, IndexError> {
            let index = self.index.borrow();
            let mut names: Vec<String> =
                index.iter().filter(|(p, t)| self.head.get(*p) != Some(t)).map(|(p, _)| p.clone()).collect();
            names.extend(self.head.keys().filter(|p| !index.contains_key(*p)).cloned());
            names.sort();
            Ok(names)
        }

        fn add(&self, paths: &[RelPath]) -> Result<(), IndexError> {
            let mut index = self.index.borrow_mut();
            for path in paths {
                match self.working.read_text(path) {
                    Ok(text) => {
                        index.insert(path.to_string(), text);
                    }
                    Err(_) => {
                        index.retain(|k, _| k != path.as_str() && !k.starts_with(&format!("{path}/")));
                    }
                }
            }
            Ok(())
        }

        fn staged_text(&self, path: &RelPath) -> Result<Option<String>, IndexError> {
            Ok(self.indexed(path.as_str()))
        }

        fn staged_texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, IndexError> {
            let index = self.index.borrow();
            Ok(paths.iter().filter_map(|p| index.get(p.as_str()).map(|t| (p.clone(), t.clone()))).collect())
        }

        fn listed(&self) -> Result<Vec<RelPath>, IndexError> {
            Ok(self.index.borrow().keys().filter_map(|p| RelPath::new(p).ok()).collect())
        }

        fn hash(&self, path: &RelPath, text: &str) -> Result<Blob, IndexError> {
            let id = format!("blob{}", self.blobs.borrow().len());
            self.blobs.borrow_mut().insert(id.clone(), text.to_owned());
            let head = if self.plain_filter || path.as_str().starts_with("plain/") {
                text.as_bytes().to_vec()
            } else {
                CRYPT_HEADER.to_vec()
            };
            Ok(Blob { id, head })
        }

        fn place(&self, path: &RelPath, id: &str) -> Result<(), IndexError> {
            let text = self.blobs.borrow().get(id).cloned().ok_or_else(|| IndexError::Git(format!("no blob {id}")))?;
            self.index.borrow_mut().insert(path.to_string(), text);
            Ok(())
        }

        fn has_staged(&self) -> Result<bool, IndexError> {
            Ok(*self.index.borrow() != self.head)
        }

        fn commit(&self, message: &str) -> Result<Recorded, IndexError> {
            self.commits.borrow_mut().push(message.to_owned());
            Ok(Recorded { ok: true, stdout: Vec::new(), stderr: String::new() })
        }
    }
}
