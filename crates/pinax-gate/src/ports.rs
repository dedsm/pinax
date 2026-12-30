use std::collections::BTreeMap;
use std::fmt;

use pinax_kernel::relpath::RelPath;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagedTreeError(pub String);

impl fmt::Display for StagedTreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

pub use pinax_kernel::store::ObjectId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub regular: bool,
    pub id: ObjectId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Undecryptable {
    Fails,
    Twice,
    Empty,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InfoAttributes {
    pub path: String,
    pub text: Result<Option<String>, String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttributeSources {
    pub index: Result<Vec<String>, StagedTreeError>,
    pub untracked: Result<Vec<String>, StagedTreeError>,
    pub info: Result<InfoAttributes, StagedTreeError>,
    pub attr_tree: Result<Option<String>, StagedTreeError>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Written,
    Added,
    Modified,
}

pub trait StagedTree {
    fn listed(&self) -> Result<Vec<RelPath>, StagedTreeError>;

    fn changed(&self, change: Change, under: Option<&str>) -> Result<Vec<RelPath>, StagedTreeError>;

    fn texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, StagedTreeError>;

    fn at_head(&self, path: &RelPath) -> Result<Option<String>, StagedTreeError>;

    fn head_texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, StagedTreeError>;

    fn last_removed(&self, path: &RelPath) -> Result<Option<String>, StagedTreeError>;

    fn entries(&self) -> Result<BTreeMap<RelPath, Entry>, StagedTreeError>;

    fn head_ids(&self) -> Result<BTreeMap<RelPath, ObjectId>, StagedTreeError>;

    fn head(&self) -> Result<Option<BTreeMap<RelPath, Entry>>, StagedTreeError>;

    fn undecryptable(&self, blobs: &[(ObjectId, RelPath)]) -> Vec<Option<Undecryptable>>;

    fn attribute_sources(&self) -> AttributeSources;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushRangeError(pub String);

impl fmt::Display for PushRangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteRef(pub String);

impl RemoteRef {
    pub fn is_branch(&self) -> bool {
        self.0.starts_with("refs/heads/")
    }
}

impl fmt::Display for RemoteRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PushLine {
    Delete,
    Send { from: String, remote_ref: RemoteRef, local: ObjectId, remote: Option<ObjectId> },
    Unreadable { remote_ref: RemoteRef, local: String },
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RefName(String);

impl RefName {
    pub fn parse(name: &str) -> Option<RefName> {
        (name.starts_with("refs/") && name.len() > 5 && !name.contains(char::is_whitespace))
            .then(|| RefName(name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn holds_messages(&self) -> bool {
        self.0.starts_with("refs/heads/") || self.0.starts_with("refs/remotes/")
    }
}

impl fmt::Display for RefName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Range {
    Push { tip: ObjectId, known: Option<ObjectId>, remote: String },
    Reach { reference: RefName, walked: Vec<RefName> },
}

impl Range {
    pub fn tip(&self) -> String {
        match self {
            Range::Push { tip, .. } => tip.to_string(),
            Range::Reach { reference, .. } => reference.to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Introduced {
    pub blob: ObjectId,
    pub commit: ObjectId,
    pub is_of_the_first_commit: bool,
}

pub trait PushRange {
    fn refs(&self) -> Result<Vec<RefName>, PushRangeError>;

    fn blobs(&self, range: &Range) -> Result<Vec<(ObjectId, RelPath)>, PushRangeError>;

    fn blob_bytes(&self, ids: &[ObjectId]) -> Result<BTreeMap<ObjectId, Vec<u8>>, PushRangeError>;

    fn undecryptable(&self, blobs: &[(ObjectId, RelPath)]) -> Vec<Option<Undecryptable>>;

    fn introduced_by(&self, range: &Range) -> Vec<Introduced>;

    fn messages(&self, range: &Range) -> Result<Vec<(ObjectId, String)>, PushRangeError>;
}
