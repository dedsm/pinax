//! The Gate's ports, both implemented by the git adapter. The staged tree (StagedTree): the index a commit would
//! record (brain.py 1161–1357 `_snapshot`, `_staged_texts`, `_index_entries`, `_head_entries`; HEAD's
//! texts, which the added lines are weighed against, 2081–2160 `_staged_added_lines`; 3438–3450 `_staged_raw_modifications`, `_staged_pages`), its raw blobs and their decrypting
//! reads (7257–7330 `_raw_blobs`, `_decrypt`), and the repository's attribute sources (2798–2855). The pushed range
//! (PushRange): the history a push would send, or each local ref reaches (2957–3049 `_object_types`,
//! `_range_objects`, `_introducing_commits`, `_message_findings`, `_has_object`; 3084–3106 `_deep_findings`). Every
//! read fails closed: what cannot be read is an error, never an empty answer (an empty list would judge nothing and
//! pass).

use std::collections::BTreeMap;
use std::fmt;

use pinax_kernel::relpath::RelPath;

/// Why the staged tree could not be read: one line naming the read that failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagedTreeError(pub String);

impl fmt::Display for StagedTreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

pub use pinax_kernel::store::ObjectId;

/// One entry of the index: whether it is a regular file (mode 100644 or 100755: not a link, nor a submodule), and
/// the object it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub regular: bool,
    pub id: ObjectId,
}

/// Why an encrypted blob is no plaintext a commit may record (G3's three reasons).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Undecryptable {
    /// The decrypting read failed: tampered, or written by a locked checkout.
    Fails,
    /// It decrypts to ciphertext: encrypted twice.
    Twice,
    /// It decrypts to nothing.
    Empty,
}

/// The `info/attributes` file of the repository: where it is, and its text (none when there is no such file), or
/// why it could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InfoAttributes {
    pub path: String,
    pub text: Result<Option<String>, String>,
}

/// Every attribute source git would read besides the root `.gitattributes`, as the repository holds them: the paths
/// of the index and the paths of the working tree git does not track (ignored ones included), `info/attributes`, and
/// `attr.tree`'s value. Each read fails on its own, and its failure is a finding of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttributeSources {
    pub index: Result<Vec<String>, StagedTreeError>,
    pub untracked: Result<Vec<String>, StagedTreeError>,
    pub info: Result<InfoAttributes, StagedTreeError>,
    pub attr_tree: Result<Option<String>, StagedTreeError>,
}

/// Which of the commit's changes a staged read lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// The paths it adds, copies or modifies (brain's `--diff-filter=ACM`), and the new path of a rename that edits
    /// the file; a file moved whole is none of them.
    Written,
    /// The paths it adds (`--diff-filter=A`).
    Added,
    /// The paths it modifies (`--diff-filter=M`), and the new path of a rename that edits the file.
    Modified,
}

/// The staged tree: what the index (the one the commit records) holds, against HEAD.
pub trait StagedTree {
    /// Every path the index holds; an unmerged one is an error.
    fn listed(&self) -> Result<Vec<RelPath>, StagedTreeError>;

    /// The paths under `under` (a directory, or the whole store) that the commit changes as `change` says, renames
    /// read as a deletion and an addition, in git's order.
    fn changed(&self, change: Change, under: Option<&str>) -> Result<Vec<RelPath>, StagedTreeError>;

    /// The text of each of `paths` as the commit records it, decrypted; a path the index does not hold is left out.
    /// A copy that does not decrypt, or that is not UTF-8, is an error.
    fn texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, StagedTreeError>;

    /// The text HEAD records at `path`, decrypted; none when HEAD has no such file (or there is no HEAD).
    fn at_head(&self, path: &RelPath) -> Result<Option<String>, StagedTreeError>;

    /// The text HEAD records at each of `paths`, decrypted, a byte that is not UTF-8 replaced; a path HEAD does not
    /// hold (or no HEAD) is left out. A copy that does not decrypt is an error. The gate weighs the lines a commit
    /// adds against it.
    fn head_texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, StagedTreeError>;

    /// Every entry of the index at stage 0, by path; an unmerged entry, or a path that is not a store path, is an
    /// error.
    fn entries(&self) -> Result<BTreeMap<RelPath, Entry>, StagedTreeError>;

    /// The object HEAD records at each of its blob paths; none before the first commit.
    fn head_ids(&self) -> Result<BTreeMap<RelPath, ObjectId>, StagedTreeError>;

    /// HEAD's blob paths as entries (whether each is a regular file, and its object), or none when there is no HEAD
    /// (before the first commit; a HEAD whose tree is empty is a HEAD).
    fn head(&self) -> Result<Option<BTreeMap<RelPath, Entry>>, StagedTreeError>;

    /// The bytes git stores for each blob of `ids` (ciphertext as it is): a missing object, or one that is not a
    /// blob, is an error.
    fn blob_bytes(&self, ids: &[ObjectId]) -> Result<BTreeMap<ObjectId, Vec<u8>>, StagedTreeError>;

    /// For each encrypted blob of `blobs` (its id and the path it is read at), why it is not a plaintext a commit may
    /// record, or none when it decrypts to text.
    fn undecryptable(&self, blobs: &[(ObjectId, RelPath)]) -> Vec<Option<Undecryptable>>;

    /// The repository's attribute sources (G5).
    fn attribute_sources(&self) -> AttributeSources;
}

/// Why the pushed range could not be read: one line naming the read that failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushRangeError(pub String);

impl fmt::Display for PushRangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The ref a push names on the remote side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteRef(pub String);

impl RemoteRef {
    /// Whether it is a branch (`refs/heads/…`), the only refs a store pushes.
    pub fn is_branch(&self) -> bool {
        self.0.starts_with("refs/heads/")
    }
}

impl fmt::Display for RemoteRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// What one of git's pre-push lines (`<local ref> <local id> <remote ref> <remote id>`) asks, parsed by the git
/// adapter; a line that is not four words asks nothing and is no line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PushLine {
    /// A ref deleted on the remote (the local id all zeros): nothing is sent.
    Delete,
    /// The commit `local` sent to `remote_ref`, which the remote holds at `remote` (none: it holds no such ref).
    Send { remote_ref: RemoteRef, local: ObjectId, remote: Option<ObjectId> },
    /// A line whose local id is no object id: what it sends cannot be told.
    Unreadable { remote_ref: RemoteRef, local: String },
}

/// A ref of the repository by its full name, as `for-each-ref` lists it: `refs/` then the rest, no whitespace.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RefName(String);

impl RefName {
    /// The ref `name` names, when it is a full ref name git would list.
    pub fn parse(name: &str) -> Option<RefName> {
        (name.starts_with("refs/") && name.len() > 5 && !name.contains(char::is_whitespace))
            .then(|| RefName(name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether it is a branch or a remote-tracking ref (`refs/heads/…`, `refs/remotes/…`): the refs whose commits'
    /// messages the deep check judges.
    pub fn holds_messages(&self) -> bool {
        self.0.starts_with("refs/heads/") || self.0.starts_with("refs/remotes/")
    }
}

impl fmt::Display for RefName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A range of the history P1 judges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Range {
    /// What a push of one branch sends: the commits from `tip` back, less `known` (the remote's id, when it is here)
    /// and what any of `remote`'s remote-tracking branches holds.
    Push { tip: ObjectId, known: Option<ObjectId>, remote: String },
    /// What `reference` reaches, less what each of `walked` reaches: one ref's share of the deep check.
    Reach { reference: RefName, walked: Vec<RefName> },
}

impl Range {
    /// How a finding names the range when git cannot say which commit brought a blob: the pushed id, or the ref.
    pub fn tip(&self) -> String {
        match self {
            Range::Push { tip, .. } => tip.to_string(),
            Range::Reach { reference, .. } => reference.to_string(),
        }
    }
}

/// The history P1 reads: what a push would send, or what each local ref reaches (the deep check).
pub trait PushRange {
    /// Every ref of the repository, in git's order (`for-each-ref`).
    fn refs(&self) -> Result<Vec<RefName>, PushRangeError>;

    /// Whether the repository holds the object `id`.
    fn has_object(&self, id: &ObjectId) -> bool;

    /// Every blob `range` brings, with the path it is brought at, in git's order (`rev-list --objects`); a blob that
    /// no tree holds (a ref naming it directly) is an error, never passed over.
    fn blobs(&self, range: &Range) -> Result<Vec<(ObjectId, RelPath)>, PushRangeError>;

    /// The bytes git stores for each blob of `ids` (ciphertext as it is).
    fn blob_bytes(&self, ids: &[ObjectId]) -> Result<BTreeMap<ObjectId, Vec<u8>>, PushRangeError>;

    /// For each encrypted blob of `blobs` (its id and its path), why it is not plaintext a commit may hold, or none.
    fn undecryptable(&self, blobs: &[(ObjectId, RelPath)]) -> Vec<Option<Undecryptable>>;

    /// Each blob a commit of `range` adds, with the first such commit, oldest first: read once for the range; empty
    /// when git cannot say.
    fn introduced_by(&self, range: &Range) -> BTreeMap<ObjectId, ObjectId>;

    /// Each commit of `range` with its message, as git stores it.
    fn messages(&self, range: &Range) -> Result<Vec<(ObjectId, String)>, PushRangeError>;
}
