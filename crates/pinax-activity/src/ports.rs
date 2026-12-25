use std::collections::BTreeMap;
use std::time::Duration;

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlobId(pub String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Deleted,
    Modified,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub kind: ChangeKind,
    pub old: Option<BlobId>,
    pub new: Option<BlobId>,
    pub path: RelPath,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    pub id: String,
    pub date: Date,
    pub subject: String,
    pub trailers: Vec<String>,
    pub changes: Vec<Change>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Repository {
    NotARepository,
    Failed(String),
    Shallow,
    Empty,
    Ready { head: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Overrun;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryError {
    Failed(String),
    Overrun,
}

impl From<Overrun> for HistoryError {
    fn from(_: Overrun) -> HistoryError {
        HistoryError::Overrun
    }
}

pub trait History {
    fn repository(&self, within: Option<Duration>) -> Result<Repository, Overrun>;

    fn commits(
        &self,
        since: Option<&str>,
        paths: &[&str],
        within: Option<Duration>,
    ) -> Result<Vec<Commit>, HistoryError>;

    fn is_ancestor(&self, ancestor: &str, head: &str, within: Option<Duration>) -> Result<bool, Overrun>;

    fn blobs(
        &self,
        wanted: &[(BlobId, RelPath)],
        within: Option<Duration>,
    ) -> Result<BTreeMap<BlobId, Vec<u8>>, HistoryError>;

    fn uncommitted(&self, paths: &[&str], within: Option<Duration>) -> Result<Vec<Change>, HistoryError>;

    fn working(&self, path: &RelPath) -> Option<Vec<u8>>;
}

pub trait Landings {
    fn landed(&self, paths: &[&str]) -> Result<Vec<Landed>, HistoryError>;

    fn one_by_one(&self) -> Result<Box<dyn OneByOne + '_>, HistoryError>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Landed {
    pub author: i64,
    pub changes: Vec<Change>,
}

pub trait OneByOne {
    fn read(&mut self, id: &BlobId, path: &RelPath) -> Option<Vec<u8>>;
}

pub trait ActivityCache {
    fn read(&self, name: &str) -> Option<Vec<u8>>;

    fn write(&self, name: &str, bytes: &[u8]);
}
