//! The Gate's port: the staged tree, the index a commit would record, as the git adapter reads it (brain.py
//! 1161–1357 `_snapshot`, `_staged_texts`; 2081–2160 `_staged_added_lines`; 3438–3450 `_staged_raw_modifications`,
//! `_staged_pages`). Every read fails closed: a staged tree that cannot be read is an error, never an empty answer
//! (an empty list would judge nothing and pass).

use std::collections::{BTreeMap, BTreeSet};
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

    /// The lines the commit adds to each text page among `paths` (`diff --cached -U0 --textconv`; every line of a
    /// page HEAD does not hold). A diff git shows as binary is an error.
    fn added_lines(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, BTreeSet<usize>>, StagedTreeError>;
}
