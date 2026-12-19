//! The port the lifecycle reaches a new store's place by: `RepoSetup`, which the git adapter implements.

use std::path::Path;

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
