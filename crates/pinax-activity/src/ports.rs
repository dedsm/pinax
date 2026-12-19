//! The Activity context's ports: the store's history, as the git adapter reads it (brain.py 7613–7645 `_parse_raw`,
//! `_clock_log`; 7326–7343 `_blobs`; 7796–7844 the repository's state and the working tree's changes), and the cache of
//! what the clock folded from it (7757–7794 `_cache_read`, `_cache_write`). The adapter parses git's output into these
//! types, once; the clock folds them. Each read of the history is given the time left of the clock's budget (none:
//! no limit), and a read that runs past it is stopped: `Overrun`.

use std::collections::BTreeMap;
use std::time::Duration;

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
    /// A history to read, up to the commit HEAD names (its full id).
    Ready { head: String },
}

/// A read of the history ran past the time it was given, and was stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Overrun;

/// A read of the history that failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryError {
    /// Why, as one line naming the git verb (`git log: …`), or a blob that does not decrypt.
    Failed(String),
    /// It ran past the time it was given.
    Overrun,
}

impl From<Overrun> for HistoryError {
    fn from(_: Overrun) -> HistoryError {
        HistoryError::Overrun
    }
}

/// The store's history. Every read leaves the index as it is (a concurrent `git add` must never meet index.lock), and
/// one given `within` (none: no limit) is stopped once that has passed.
pub trait History {
    /// What the repository holds.
    fn repository(&self, within: Option<Duration>) -> Result<Repository, Overrun>;

    /// Every commit that is no merge, after `since` (a commit id; none: from the first) up to HEAD, oldest first,
    /// each with its changes under `paths` (directories or files of the store), renames read as a deletion and an
    /// addition.
    fn commits(
        &self,
        since: Option<&str>,
        paths: &[&str],
        within: Option<Duration>,
    ) -> Result<Vec<Commit>, HistoryError>;

    /// Whether the commit `ancestor` is an ancestor of (or is) the commit `head`: false when git says no, or cannot
    /// say (a commit it does not have).
    fn is_ancestor(&self, ancestor: &str, head: &str, within: Option<Duration>) -> Result<bool, Overrun>;

    /// The plaintext of each blob of `wanted` (its id, and a path it was found at, which says how it decrypts). The
    /// one read not stopped on time: the blobs are the gate's reads too, and the clock checks its budget around it.
    fn blobs(&self, wanted: &[(BlobId, RelPath)]) -> Result<BTreeMap<BlobId, Vec<u8>>, HistoryError>;

    /// The working tree's changes against HEAD under `paths`.
    fn uncommitted(&self, paths: &[&str], within: Option<Duration>) -> Result<Vec<Change>, HistoryError>;

    /// The working file at `path`, when it is a file that can be read and is not ciphertext.
    fn working(&self, path: &RelPath) -> Option<Vec<u8>>;
}

/// Where the clock keeps what it folded from the history, between runs: one file per version of its rules, outside
/// the store's commits (the git adapter keeps it under the repository's git directory).
pub trait ActivityCache {
    /// The bytes of the cache file `name`, when there is one that can be read.
    fn read(&self, name: &str) -> Option<Vec<u8>>;

    /// Replaces the cache file `name` with `bytes`, whole: a reader never sees half a file. A cache that cannot be
    /// written (a read-only store, a full disk) is gone without.
    fn write(&self, name: &str, bytes: &[u8]);
}
