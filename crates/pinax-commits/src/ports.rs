use std::collections::{BTreeMap, BTreeSet};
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

    fn remove(&self, path: &RelPath) -> Result<(), IndexError>;

    fn has_staged(&self) -> Result<bool, IndexError>;

    fn commit(&self, message: &str) -> Result<Recorded, IndexError>;
}

pub type HeldVersions = (String, BTreeMap<RelPath, String>);

pub trait SeenVersions {
    fn tree(&self) -> Result<Option<String>, IndexError>;

    fn held(&self) -> Result<Option<HeldVersions>, IndexError>;

    fn texts(&self, wanted: &[(String, RelPath)], is_encrypted: bool) -> Result<Vec<Option<Vec<u8>>>, IndexError>;

    fn as_committed(&self, paths: &BTreeSet<RelPath>) -> Result<BTreeMap<RelPath, Blob>, IndexError>;

    fn replace(&self, was: Option<&str>, now: &BTreeMap<RelPath, String>) -> Result<bool, IndexError>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unfinished {
    Merge,
    CherryPick,
    Revert,
    Rebase,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HoldError {
    Taken,
    Unfinished(Unfinished),
    Git(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    Committed,
    Staged,
    Unknown,
}

pub trait HoldIndex {
    fn hold(&self) -> Result<Box<dyn HeldIndex + '_>, HoldError>;
}

pub trait HeldIndex {
    fn of_the_commit(&self) -> &dyn Index;

    fn stands(&self, path: &RelPath) -> Result<Stands, IndexError>;

    fn commit(&self, message: &str, told: (&str, &str)) -> Result<Recorded, IndexError>;

    fn is_committed(&self, path: &RelPath, id: Option<&str>) -> Result<bool, IndexError>;

    fn follow(self: Box<Self>, paths: &[RelPath]) -> Result<(), IndexError>;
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
pub use memory::{MemoryHold, MemoryIndex, MemorySeen};

#[cfg(any(test, feature = "testing"))]
mod memory {
    use std::cell::RefCell;
    use std::collections::{BTreeMap, BTreeSet};

    use pinax_kernel::relpath::RelPath;
    use pinax_kernel::store::{CRYPT_HEADER, StoreFiles};

    use super::{
        Blob, HeldIndex, HeldVersions, HoldError, HoldIndex, Index, IndexError, Recorded, SeenVersions, Stands,
    };
    use crate::post_commit::PUSH_LATER;

    #[derive(Debug, Default)]
    pub struct MemoryIndex<W> {
        head: BTreeMap<String, String>,
        index: RefCell<BTreeMap<String, String>>,
        blobs: RefCell<BTreeMap<String, String>>,
        working: W,
        plain_filter: bool,
        gate: Option<String>,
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
                gate: None,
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

        pub fn refused_by_the_gate(mut self, says: &str) -> MemoryIndex<W> {
            self.gate = Some(says.to_owned());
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

        fn remove(&self, path: &RelPath) -> Result<(), IndexError> {
            self.index.borrow_mut().remove(path.as_str());
            Ok(())
        }

        fn has_staged(&self) -> Result<bool, IndexError> {
            Ok(*self.index.borrow() != self.head)
        }

        fn commit(&self, message: &str) -> Result<Recorded, IndexError> {
            if let Some(says) = &self.gate {
                return Ok(Recorded { ok: false, stdout: Vec::new(), stderr: says.clone() });
            }
            self.commits.borrow_mut().push(message.to_owned());
            Ok(Recorded { ok: true, stdout: Vec::new(), stderr: String::new() })
        }
    }

    #[derive(Debug)]
    pub struct MemorySeen<'a, W> {
        index: &'a MemoryIndex<W>,
        held: RefCell<Option<HeldVersions>>,
    }

    impl<'a, W> MemorySeen<'a, W> {
        pub fn over(index: &'a MemoryIndex<W>) -> MemorySeen<'a, W> {
            MemorySeen { index, held: RefCell::default() }
        }

        pub fn lose(&self, path: &str) {
            if let Some((_, held)) = self.held.borrow().as_ref() {
                self.index
                    .blobs
                    .borrow_mut()
                    .retain(|id, _| held.iter().all(|(at, of)| at.as_str() != path || of != id));
            }
        }
    }

    impl<W> SeenVersions for MemorySeen<'_, W> {
        fn tree(&self) -> Result<Option<String>, IndexError> {
            Ok(self.held.borrow().as_ref().map(|(tree, _)| tree.clone()))
        }

        fn held(&self) -> Result<Option<HeldVersions>, IndexError> {
            let blobs = self.index.blobs.borrow();
            let there = |(tree, held): &HeldVersions| {
                let held = held.iter().filter(|(_, id)| blobs.contains_key(*id));
                (tree.clone(), held.map(|(path, id)| (path.clone(), id.clone())).collect())
            };
            Ok(self.held.borrow().as_ref().map(there))
        }

        fn texts(&self, wanted: &[(String, RelPath)], _: bool) -> Result<Vec<Option<Vec<u8>>>, IndexError> {
            let blobs = self.index.blobs.borrow();
            Ok(wanted.iter().map(|(id, _)| blobs.get(id).map(|text| text.clone().into_bytes())).collect())
        }

        fn as_committed(&self, _: &BTreeSet<RelPath>) -> Result<BTreeMap<RelPath, Blob>, IndexError> {
            Ok(BTreeMap::new())
        }

        fn replace(&self, was: Option<&str>, now: &BTreeMap<RelPath, String>) -> Result<bool, IndexError> {
            let mut held = self.held.borrow_mut();
            let is_as_read = held.as_ref().map(|(tree, _)| tree.as_str()) == was;
            if is_as_read {
                *held = Some((format!("{now:?}"), now.clone()));
            }
            Ok(is_as_read)
        }
    }

    #[derive(Debug)]
    pub struct MemoryHold<W> {
        pub index: MemoryIndex<W>,
        pub stands: Stands,
        pub refuses: Option<HoldError>,
        pub dies: Option<Result<bool, IndexError>>,
        pub followed: RefCell<Vec<RelPath>>,
    }

    impl<W: StoreFiles> MemoryHold<W> {
        pub fn of(index: MemoryIndex<W>) -> MemoryHold<W> {
            MemoryHold { index, stands: Stands::Committed, refuses: None, dies: None, followed: RefCell::default() }
        }
    }

    impl<W: StoreFiles> HoldIndex for MemoryHold<W> {
        fn hold(&self) -> Result<Box<dyn HeldIndex + '_>, HoldError> {
            self.refuses.clone().map_or_else(|| Ok(Box::new(self) as Box<dyn HeldIndex + '_>), Err)
        }
    }

    impl<W: StoreFiles> HeldIndex for &MemoryHold<W> {
        fn of_the_commit(&self) -> &dyn Index {
            &self.index
        }

        fn stands(&self, path: &RelPath) -> Result<Stands, IndexError> {
            let is_unknown = self.stands == Stands::Committed && self.index.indexed(path.as_str()).is_none();
            Ok(if is_unknown { Stands::Unknown } else { self.stands })
        }

        fn commit(&self, message: &str, told: (&str, &str)) -> Result<Recorded, IndexError> {
            assert_eq!(told, PUSH_LATER);
            self.index.commit(message)
        }

        fn is_committed(&self, _: &RelPath, _: Option<&str>) -> Result<bool, IndexError> {
            self.dies.clone().unwrap_or_else(|| Ok(!self.index.commits.borrow().is_empty()))
        }

        fn follow(self: Box<Self>, paths: &[RelPath]) -> Result<(), IndexError> {
            self.followed.borrow_mut().extend_from_slice(paths);
            Ok(())
        }
    }
}
