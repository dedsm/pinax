use std::fmt;
use std::path::{Path, PathBuf};

use pinax_kernel::relpath::RelPath;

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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Free,
    Empty,
    Taken,
}

pub trait RepoSetup {
    fn place(&self) -> Place;

    fn without_git(&self) -> Option<String>;

    fn create(&self, place: Place) -> Result<(), String>;

    fn clone(&self, url: &str, from: &Path, place: Place) -> Result<(), String>;

    fn signing_key(&self) -> Option<String>;

    fn remove(&self, existed: bool);
}

pub trait PersonHome {
    fn shown(&self, path: &RelPath) -> PathBuf;

    fn holds(&self, path: &RelPath) -> bool;

    fn is_free(&self, folder: &RelPath) -> bool;

    fn read(&self, path: &RelPath) -> Result<Option<Vec<u8>>, String>;

    fn write(&self, path: &RelPath, bytes: &[u8]) -> Result<(), String>;

    fn remove(&self, path: &RelPath) -> Result<(), String>;

    fn remove_empty(&self, folder: &RelPath) -> Result<(), String>;
}
