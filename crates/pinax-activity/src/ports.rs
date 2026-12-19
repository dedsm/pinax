//! The Activity context's port: the store's history, as the git adapter reads it (brain.py 7613–7645 `_parse_raw`,
//! `_clock_log`; 7326–7343 `_blobs`; 7796–7844 the repository's state and the working tree's changes). The adapter
//! parses git's output into these types, once; the clock folds them.

use std::collections::BTreeMap;

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;

/// A blob's object id, as git names it (40 or 64 hex digits).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlobId(pub String);

/// What a commit, or the working tree, did to a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Deleted,
    /// Changed in place (a change of file type too).
    Modified,
}

/// One path a commit (or the working tree) changed: the blob before (none when added, or when git does not know it,
/// as a stat-dirty working file) and after (none when deleted, or for a working file).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub kind: ChangeKind,
    pub old: Option<BlobId>,
    pub new: Option<BlobId>,
    pub path: RelPath,
}

/// A commit that is no merge: its id, its author date, its subject, the values of its mechanical trailers (Pinax's
/// and brain's), and its changes to the paths the clock reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    pub id: String,
    pub date: Date,
    pub subject: String,
    pub trailers: Vec<String>,
    pub changes: Vec<Change>,
}

/// What the store's repository holds, before its history is read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Repository {
    /// The store is no git repository.
    NotARepository,
    /// git could not say (its last words).
    Failed(String),
    /// A shallow clone: its history is incomplete.
    Shallow,
    /// A repository with no commit yet.
    Empty,
    /// A history to read.
    Ready,
}

/// A read of the history that failed: why, as one line naming the git verb (`git log: …`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryError(pub String);

/// The store's history. Every read leaves the index as it is (a concurrent `git add` must never meet index.lock).
pub trait History {
    /// What the repository holds.
    fn repository(&self) -> Repository;

    /// Every commit that is no merge, up to HEAD, oldest first, each with its changes under `paths` (directories or
    /// files of the store), renames read as a deletion and an addition.
    fn commits(&self, paths: &[&str]) -> Result<Vec<Commit>, HistoryError>;

    /// The plaintext of each blob of `wanted` (its id, and a path it was found at, which says how it decrypts).
    fn blobs(&self, wanted: &[(BlobId, RelPath)]) -> Result<BTreeMap<BlobId, Vec<u8>>, HistoryError>;

    /// The working tree's changes against HEAD under `paths`.
    fn uncommitted(&self, paths: &[&str]) -> Result<Vec<Change>, HistoryError>;

    /// The working file at `path`, when it is a file that can be read and is not ciphertext.
    fn working(&self, path: &RelPath) -> Option<Vec<u8>>;
}
