use std::any::Any;
use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

use pinax_gate::ports::StagedTree;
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
pub struct Recorded {
    pub ok: bool,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

impl Recorded {
    pub fn what_it_said(&self) -> String {
        let stdout = String::from_utf8_lossy(&self.stdout);
        let said = [self.stderr.trim(), stdout.trim()].into_iter().find(|said| !said.is_empty());
        said.unwrap_or("The commit failed.").to_owned()
    }
}

pub trait Index {
    fn tracks(&self, path: &RelPath) -> Result<bool, IndexError>;

    fn in_head(&self, path: &RelPath) -> Result<bool, IndexError>;

    fn staged(&self, renames: bool) -> Result<Vec<String>, IndexError>;

    fn add(&self, paths: &[RelPath]) -> Result<(), IndexError>;

    fn staged_text(&self, path: &RelPath) -> Result<Option<String>, IndexError>;

    fn staged_texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, IndexError>;

    fn head_texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, IndexError>;

    fn listed(&self) -> Result<Vec<RelPath>, IndexError>;

    fn place(&self, texts: &[(RelPath, String)]) -> Result<(), IndexError>;

    fn remove(&self, path: &RelPath) -> Result<(), IndexError>;

    fn has_staged(&self) -> Result<bool, IndexError>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judged {
    pub is_right: bool,
    pub said: String,
}

pub type Judge<'a> = &'a dyn Fn(&dyn StagedTree) -> Judged;

pub trait SeenNote {
    fn read(&self) -> Result<Option<Vec<u8>>, String>;

    fn replace(&self, bytes: &[u8]) -> Result<(), String>;

    fn held(&self) -> Option<Box<dyn Any>>;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holds {
    WhatIsStaged,
    TheLastCommit,
}

pub trait HoldIndex {
    fn hold(&self, holds: Holds) -> Result<Box<dyn HeldIndex + '_>, HoldError>;
}

pub trait HeldIndex {
    fn of_the_commit(&self) -> &dyn Index;

    fn stands(&self, path: &RelPath) -> Result<Stands, IndexError>;

    fn judged(&self, judge: Judge<'_>) -> Judged;

    fn commit(&self, message: &str) -> Result<Recorded, IndexError>;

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

    fn remove(&self, name: &str) -> Result<(), String>;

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
pub use memory::{MemoryHold, MemoryIndex};

#[cfg(any(test, feature = "testing"))]
mod memory {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use pinax_kernel::relpath::RelPath;
    use pinax_kernel::store::StoreFiles;

    use super::{HeldIndex, HoldError, HoldIndex, Holds, Index, IndexError, Judge, Judged, Recorded, Stands};

    #[derive(Debug, Default)]
    pub struct MemoryIndex<W> {
        head: BTreeMap<String, String>,
        index: RefCell<BTreeMap<String, String>>,
        working: W,
        gate: Option<String>,
        git: Option<String>,
        pub commits: RefCell<Vec<String>>,
    }

    impl<W: StoreFiles> MemoryIndex<W> {
        pub fn new(head: &[(&str, &str)], working: W) -> MemoryIndex<W> {
            let head: BTreeMap<String, String> = head.iter().map(|(p, t)| ((*p).to_owned(), (*t).to_owned())).collect();
            MemoryIndex {
                index: RefCell::new(head.clone()),
                head,
                working,
                gate: None,
                git: None,
                commits: RefCell::default(),
            }
        }

        pub fn staging(self, path: &str, text: &str) -> MemoryIndex<W> {
            self.index.borrow_mut().insert(path.to_owned(), text.to_owned());
            self
        }

        pub fn refused_by_git(mut self, says: &str) -> MemoryIndex<W> {
            self.git = Some(says.to_owned());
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

        fn head_texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, IndexError> {
            Ok(paths.iter().filter_map(|p| self.head.get(p.as_str()).map(|t| (p.clone(), t.clone()))).collect())
        }

        fn listed(&self) -> Result<Vec<RelPath>, IndexError> {
            Ok(self.index.borrow().keys().filter_map(|p| RelPath::new(p).ok()).collect())
        }

        fn place(&self, texts: &[(RelPath, String)]) -> Result<(), IndexError> {
            self.index.borrow_mut().extend(texts.iter().map(|(path, text)| (path.to_string(), text.clone())));
            Ok(())
        }

        fn remove(&self, path: &RelPath) -> Result<(), IndexError> {
            self.index.borrow_mut().remove(path.as_str());
            Ok(())
        }

        fn has_staged(&self) -> Result<bool, IndexError> {
            Ok(*self.index.borrow() != self.head)
        }
    }

    #[derive(Debug)]
    pub struct MemoryHold<W> {
        pub index: MemoryIndex<W>,
        pub stands: Stands,
        pub refuses: Option<HoldError>,
        pub followed: RefCell<Vec<RelPath>>,
    }

    impl<W: StoreFiles> MemoryHold<W> {
        pub fn of(index: MemoryIndex<W>) -> MemoryHold<W> {
            MemoryHold { index, stands: Stands::Committed, refuses: None, followed: RefCell::default() }
        }
    }

    impl<W: StoreFiles> HoldIndex for MemoryHold<W> {
        fn hold(&self, _: Holds) -> Result<Box<dyn HeldIndex + '_>, HoldError> {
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

        fn judged(&self, _: Judge<'_>) -> Judged {
            Judged { is_right: self.index.gate.is_none(), said: self.index.gate.clone().unwrap_or_default() }
        }

        fn commit(&self, message: &str) -> Result<Recorded, IndexError> {
            if let Some(says) = &self.index.git {
                return Ok(Recorded { ok: false, stdout: Vec::new(), stderr: says.clone() });
            }
            self.index.commits.borrow_mut().push(message.to_owned());
            Ok(Recorded { ok: true, stdout: Vec::new(), stderr: String::new() })
        }

        fn follow(self: Box<Self>, paths: &[RelPath]) -> Result<(), IndexError> {
            self.followed.borrow_mut().extend_from_slice(paths);
            Ok(())
        }
    }
}
