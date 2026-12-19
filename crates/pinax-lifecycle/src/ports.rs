//! The port the lifecycle reaches a new store's place by: `RepoSetup`, which the git adapter implements.

/// What is at the path a new store is made at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Nothing: init makes the directory.
    Free,
    /// An empty directory: init fills it, and leaves it empty if it fails.
    Empty,
    /// A directory with something in it, or something that is no directory: init refuses it.
    Taken,
}

/// The place a new store is made at, and its repository.
pub trait RepoSetup {
    /// What is there.
    fn place(&self) -> Place;

    /// Makes the directory (and those above it) and a git repository in it on `main`, whatever init.defaultBranch
    /// says (`git init -b main`); what failed, in a line.
    fn create(&self) -> Result<(), String>;

    /// git's `user.signingkey` as the new repository reads it (its own configuration, then the person's and the
    /// system's); none when it is unset.
    fn signing_key(&self) -> Option<String>;

    /// Removes what init made: the directory, or only what it holds when it was there, empty, before (`existed`).
    /// Whatever cannot be removed stays.
    fn remove(&self, existed: bool);
}
