use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

use pinax_kernel::relpath::RelPath;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IndexError {
    Git(String),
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blob {
    pub id: String,
    pub head: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    pub ok: bool,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

pub trait Index {
    fn tracks(&self, path: &RelPath) -> Result<bool, IndexError>;

    fn in_head(&self, path: &RelPath) -> Result<bool, IndexError>;

    fn staged(&self, renames: bool) -> Result<Vec<String>, IndexError>;

    fn add(&self, paths: &[RelPath]) -> Result<(), IndexError>;

    fn staged_text(&self, path: &RelPath) -> Result<Option<String>, IndexError>;

    fn staged_texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, IndexError>;

    fn listed(&self) -> Result<Vec<RelPath>, IndexError>;

    fn hash(&self, path: &RelPath, text: &str) -> Result<Blob, IndexError>;

    fn place(&self, path: &RelPath, id: &str) -> Result<(), IndexError>;

    fn has_staged(&self) -> Result<bool, IndexError>;

    fn commit(&self, message: &str) -> Result<Recorded, IndexError>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HookFile {
    Missing,
    Present { executable: bool, text: Option<String> },
}

pub trait HooksDir {
    fn location(&self) -> PathBuf;

    fn read(&self, name: &str) -> HookFile;

    fn exists(&self, path: &str) -> bool;

    fn git_runs_from(&self) -> Result<PathBuf, String>;

    fn write(&self, name: &str, text: &str, mode: u32) -> Result<(), String>;

    fn pin(&self) -> Result<(), String>;
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemoteError {
    pub stderr: String,
    pub detail: String,
}

pub trait Remote {
    fn has_origin(&self) -> bool;

    fn branch(&self) -> Option<String>;

    fn push(&self, branch: &str) -> Result<(), RemoteError>;

    fn is_clean(&self) -> bool;

    fn rebase(&self, branch: &str) -> Result<(), RemoteError>;

    fn conflicted(&self) -> Vec<String>;

    fn abort(&self);

    fn fetch(&self, branch: &str, limit: Duration);

    fn counts(&self, branch: &str) -> Option<(u64, u64)>;

    fn fetched(&self) -> Option<i64>;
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

    #[derive(Debug, Default)]
    pub struct MemoryIndex<W> {
        head: BTreeMap<String, String>,
        index: RefCell<BTreeMap<String, String>>,
        blobs: RefCell<BTreeMap<String, String>>,
        working: W,
        plain_filter: bool,
        pub commits: RefCell<Vec<String>>,
    }

    impl<W: StoreFiles> MemoryIndex<W> {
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

        pub fn staging(self, path: &str, text: &str) -> MemoryIndex<W> {
            self.index.borrow_mut().insert(path.to_owned(), text.to_owned());
            self
        }

        pub fn with_plain_filter(mut self) -> MemoryIndex<W> {
            self.plain_filter = true;
            self
        }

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
