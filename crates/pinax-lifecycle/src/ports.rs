//! The ports the lifecycle reaches a repository by, which the git adapter implements: `RepoSetup`, a new store's
//! place, and `SyncRepo`, the store's repository as a sync changes it (D-032).

use std::fmt;
use std::path::{Path, PathBuf};

use pinax_kernel::relpath::RelPath;

/// What a change did to a path on one side, the index's against HEAD or the working tree's against the index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Nothing.
    Unchanged,
    /// Its content changed.
    Modified,
    /// Its type changed (a file became a link, or the reverse).
    TypeChanged,
    /// It was added.
    Added,
    /// It was deleted.
    Deleted,
    /// It was renamed.
    Renamed,
    /// It was copied.
    Copied,
    /// It is unmerged.
    Unmerged,
}

impl State {
    /// Every state.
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

    /// Its letter in `git status --porcelain`, which a dirty tree's refusal names it by.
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

/// A change to a tracked path of a store, as git's status reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The index's change against HEAD.
    pub index: State,
    /// The working tree's change against the index.
    pub worktree: State,
    /// The path, from the store's root.
    pub path: RelPath,
}

impl Change {
    /// Whether the change is the path's deletion alone, staged or not.
    pub fn is_deletion(&self) -> bool {
        matches!((self.index, self.worktree), (State::Deleted, State::Unchanged) | (State::Unchanged, State::Deleted))
    }
}

/// `XY path`, as `git status --porcelain` names it, the path unquoted.
impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{} {}", self.index.letter(), self.worktree.letter(), self.path)
    }
}

/// What git did with a commit it was asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Commit {
    /// It recorded it.
    Recorded,
    /// It recorded none (the pre-commit gate's refusal, most often): what it said.
    Refused(String),
}

/// The store's repository as a sync reads and changes it. Each failure is git's reason, in a line.
pub trait SyncRepo {
    /// Whether the repository has a commit.
    fn has_head(&self) -> bool;

    /// git's status of the index and the working tree, untracked files left out and a rename read as its removal and
    /// its addition. A record that is no change git documents is an error, never a clean tree.
    fn changes(&self) -> Result<Vec<Change>, String>;

    /// Whether HEAD's blob at `path` is the one git stores for `bytes` there, through the path's filters (an encrypted
    /// path's ciphertext is the same for the same text). Any doubt is no.
    fn head_holds(&self, path: &RelPath, bytes: &[u8]) -> bool;

    /// Adds `line` to the repository's info/exclude (where git says it is, so a linked worktree's is the common one)
    /// unless a line of it is that already: the file's path.
    fn exclude(&self, line: &str) -> Result<PathBuf, String>;

    /// The paths the index holds.
    fn tracked(&self) -> Result<Vec<RelPath>, String>;

    /// Untracks every tracked file the ignore rules now cover, each left on disk: how many.
    fn untrack_ignored(&self) -> Result<usize, String>;

    /// Stages `paths` as the working tree holds them, a removed one as removed; no path stages nothing.
    fn stage(&self, paths: &[RelPath]) -> Result<(), String>;

    /// Whether the index differs from HEAD, on the blobs.
    fn has_staged(&self) -> Result<bool, String>;

    /// Commits the index with `message`, its hooks run.
    fn commit(&self, message: &str) -> Result<Commit, String>;

    /// The index as it is now, kept as a tree: its id, which `reset_index` puts it back to.
    fn index_tree(&self) -> Result<String, String>;

    /// Puts the index back to the tree `index_tree` kept, the working tree left as it is.
    fn reset_index(&self, tree: &str) -> Result<(), String>;
}

/// What is at the path a new store is made at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Nothing: init makes the directory.
    Free,
    /// An empty directory, no link: init or clone fills it, and leaves it empty if it fails.
    Empty,
    /// A directory with something in it, something that is no directory, or a link: init and clone refuse it.
    Taken,
}

/// The place a new store is made at, and its repository.
pub trait RepoSetup {
    /// What is there.
    fn place(&self) -> Place;

    /// Makes a git repository on `main` there, whatever init.defaultBranch says (`git init -b main`), in the
    /// directory it makes when the place was `Free` (those above it too), or in the empty directory that was there,
    /// still empty and no link. What failed, in a line, with whatever it made removed: when the place is no longer as
    /// `place` found it, nothing there is touched.
    fn create(&self, place: Place) -> Result<(), String>;

    /// Clones the repository at `url` there (`git clone -q`; a URL as git reads it, a path read from the working
    /// directory `from`, since git runs in the new store), into the directory it makes when the place was `Free`
    /// (those above it too), or into the empty directory that was there, still empty and no link. What git said when
    /// it failed, in a line, with whatever it made removed, as `create` removes it.
    fn clone(&self, url: &str, from: &Path, place: Place) -> Result<(), String>;

    /// git's `user.signingkey` as the new repository reads it (its own configuration, then the person's and the
    /// system's); none when it is unset.
    fn signing_key(&self) -> Option<String>;

    /// Removes what init made once `create` succeeded: the directory, or only what it holds when it was there, empty,
    /// before (`existed`), never through a link. Whatever cannot be removed stays.
    fn remove(&self, existed: bool);
}
