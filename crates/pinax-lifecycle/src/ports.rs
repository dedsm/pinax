use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};

use pinax_kernel::relpath::RelPath;
use semver::Version;

use crate::newest::{Looked, Release};
use crate::updates::NotPut;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Unchanged,
    Modified,
    TypeChanged,
    Added,
    Deleted,
    Renamed,
    Copied,
    Unmerged,
}

impl State {
    pub const ALL: [State; 8] = [
        State::Unchanged,
        State::Modified,
        State::TypeChanged,
        State::Added,
        State::Deleted,
        State::Renamed,
        State::Copied,
        State::Unmerged,
    ];

    pub fn letter(self) -> char {
        match self {
            State::Unchanged => ' ',
            State::Modified => 'M',
            State::TypeChanged => 'T',
            State::Added => 'A',
            State::Deleted => 'D',
            State::Renamed => 'R',
            State::Copied => 'C',
            State::Unmerged => 'U',
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub index: State,
    pub worktree: State,
    pub path: RelPath,
}

impl Change {
    pub fn is_deletion(&self) -> bool {
        matches!((self.index, self.worktree), (State::Deleted, State::Unchanged) | (State::Unchanged, State::Deleted))
    }
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{} {}", self.index.letter(), self.worktree.letter(), self.path)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Commit {
    Recorded,
    Refused(String),
}

pub trait SyncRepo {
    fn has_head(&self) -> bool;

    fn changes(&self) -> Result<Vec<Change>, String>;

    fn head_holds(&self, path: &RelPath, bytes: &[u8]) -> bool;

    fn exclude(&self, line: &str) -> Result<PathBuf, String>;

    fn tracked(&self) -> Result<Vec<RelPath>, String>;

    fn untrack_ignored(&self) -> Result<usize, String>;

    fn stage(&self, paths: &[RelPath]) -> Result<(), String>;

    fn has_staged(&self) -> Result<bool, String>;

    fn commit(&self, message: &str) -> Result<Commit, String>;

    fn index_tree(&self) -> Result<String, String>;

    fn reset_index(&self, tree: &str) -> Result<(), String>;

    fn staged(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, Vec<u8>>, String>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch {
    Here,
    OnOrigin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnOrigin {
    There,
    Gone,
    NotReached,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Joined {
    pub files: Vec<(String, Vec<u8>)>,
    pub tips: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotJoined {
    Both { files: Vec<String>, shows: String },
    Git(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Beyond {
    pub changes: usize,
    pub is_known: bool,
    pub shows: String,
}

// D-098
pub trait TasksBranch {
    fn is_here(&self) -> bool;

    fn look_at_origin(&self) -> OnOrigin;

    fn unsaved(&self) -> Result<Option<String>, String>;

    fn joined(&self) -> Result<Joined, NotJoined>;

    fn moved_in(&self, branch: Branch) -> Result<Vec<String>, String>;

    fn take_in(&self) -> Result<(), String>;

    fn beyond(&self, branches: &[Branch], moved: &[String]) -> Result<Beyond, String>;

    fn take_folder_away(&self) -> Result<(), String>;

    fn delete(&self, branch: Branch) -> Result<(), String>;

    fn forget_origin(&self) -> Result<(), String>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Free,
    Empty,
    Taken,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Before {
    pub is_there: bool,
    pub missing_above: Vec<PathBuf>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Known {
    pub name: Option<String>,
    pub address: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub login: String,
    pub name: Option<String>,
}

pub trait Fetch: Send {
    fn came(&self) -> Option<Result<(), String>>;

    fn stop(&self) -> Result<(), String>;

    fn there(&self) -> &dyn RepoSetup;
}

pub trait RepoSetup {
    fn place(&self) -> Place;

    fn before(&self) -> Before;

    fn without_git(&self) -> Option<String>;

    fn create(&self, place: Place) -> Result<(), String>;

    fn clone(&self, url: &str, from: &Path, place: Place) -> Result<(), String>;

    fn fetch(&self, url: &str, from: &Path, place: Place, tells: Box<dyn FnOnce() + Send>) -> Box<dyn Fetch>;

    fn gpg_signing_key(&self) -> Option<String>;

    fn who_commits(&self) -> Known;

    fn account(&self) -> Result<Account, String>;

    fn keep_who_commits(&self, given: &Known) -> Result<(), String>;

    fn remove(&self, before: &Before);
}

pub trait Newest: Send + Sync {
    fn asked(&self) -> Option<Release>;
}

pub trait Looks: Send + Sync {
    fn path(&self) -> PathBuf;

    fn read(&self) -> Looked;

    fn update(&self, change: &mut dyn FnMut(&mut Looked) -> bool) -> Result<(), String>;

    fn is_there(&self) -> bool;

    fn forget(&self) -> Result<(), String>;
}

// D-108
pub trait Updater {
    fn puts(&self, version: &Version, into: &Path, is_there: &dyn Fn() -> bool) -> Result<(), NotPut>;

    fn brings_along(&self, program: &Path, from: &Version) -> Result<(), String>;

    fn stops(&self);

    fn gives_way(&self, program: &Path, args: &[OsString], told: &str) -> String;
}

pub trait PersonHome {
    fn shown(&self, path: &RelPath) -> PathBuf;

    fn holds(&self, path: &RelPath) -> bool;

    fn is_free(&self, folder: &RelPath) -> bool;

    fn read(&self, path: &RelPath) -> Result<Option<Vec<u8>>, String>;

    fn write(&self, path: &RelPath, bytes: &[u8]) -> Result<(), String>;

    fn remove(&self, path: &RelPath) -> Result<(), String>;

    fn remove_empty(&self, folder: &RelPath) -> Result<(), String>;

    fn remove_all(&self, path: &RelPath) -> Result<(), String>;

    fn rename(&self, from: &RelPath, to: &RelPath) -> Result<(), String>;

    fn real(&self, path: &RelPath) -> PathBuf;
}

pub trait Electron {
    fn fetch(&self, url: &str, sha256: &str, into: &Path) -> Result<(), String>;
}

pub trait Timer {
    fn is_running(&self) -> Result<bool, String>;

    fn start(&self) -> Result<(), String>;

    fn stop(&self) -> Result<(), String>;
}

#[cfg(test)]
pub(crate) mod memory {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use super::*;

    #[derive(Default)]
    pub struct MemoryHome(pub RefCell<BTreeMap<RelPath, Vec<u8>>>);

    impl MemoryHome {
        fn is_under(&self, folder: &RelPath) -> bool {
            self.0.borrow().keys().any(|path| Path::new(path.as_str()).starts_with(folder.as_str()))
        }
    }

    impl PersonHome for MemoryHome {
        fn shown(&self, path: &RelPath) -> PathBuf {
            Path::new("/home/mara").join(path.as_str())
        }

        fn holds(&self, path: &RelPath) -> bool {
            self.is_under(path)
        }

        fn is_free(&self, folder: &RelPath) -> bool {
            !self.is_under(folder)
        }

        fn read(&self, path: &RelPath) -> Result<Option<Vec<u8>>, String> {
            Ok(self.0.borrow().get(path).cloned())
        }

        fn write(&self, path: &RelPath, bytes: &[u8]) -> Result<(), String> {
            self.0.borrow_mut().insert(path.clone(), bytes.to_vec());
            Ok(())
        }

        fn remove(&self, path: &RelPath) -> Result<(), String> {
            self.0.borrow_mut().remove(path);
            Ok(())
        }

        fn remove_empty(&self, _: &RelPath) -> Result<(), String> {
            Ok(())
        }

        fn remove_all(&self, path: &RelPath) -> Result<(), String> {
            self.0.borrow_mut().retain(|held, _| !Path::new(held.as_str()).starts_with(path.as_str()));
            Ok(())
        }

        fn rename(&self, from: &RelPath, to: &RelPath) -> Result<(), String> {
            let moved = |(path, bytes): (RelPath, Vec<u8>)| match Path::new(path.as_str()).strip_prefix(from.as_str()) {
                Ok(inside) => (RelPath::new(&format!("{to}/{}", inside.display())).expect("a path"), bytes),
                Err(_) => (path, bytes),
            };
            let held = self.0.take().into_iter().map(moved).collect();
            self.0.replace(held);
            Ok(())
        }

        fn real(&self, path: &RelPath) -> PathBuf {
            self.shown(path)
        }
    }
}
