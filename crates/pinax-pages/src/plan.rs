//! What a writer will do, computed before anything is written (brain.py 4420–4466: `Plan`, `_apply_plan`,
//! `_emit_plan`): the write set, exactly the files whose text changes, each with the text it will hold; which of them
//! it creates; and the lines the verb prints once it is applied. Nothing here writes: the caller applies the write set
//! whole (the kernel's StoreWriter port, D-006), then prints the lines.

use std::collections::BTreeSet;

use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};

/// The store a writer plans in: its files, those git sees (or a walk finds), and the fields its configuration
/// declares.
#[derive(Clone, Copy)]
pub struct Store<'a> {
    pub files: &'a dyn StoreFiles,
    pub listed: &'a [RelPath],
    pub extra: &'a BTreeSet<String>,
}

/// One file to write: its path and its new text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Write {
    pub path: RelPath,
    pub text: String,
}

/// The files a writer changes, in the order it says so, each once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WriteSet {
    writes: Vec<Write>,
}

impl WriteSet {
    /// The writes, in order.
    pub fn writes(&self) -> &[Write] {
        &self.writes
    }

    /// Whether nothing changes.
    pub fn is_empty(&self) -> bool {
        self.writes.is_empty()
    }

    /// Whether the set already writes `path`.
    pub(crate) fn has(&self, path: &RelPath) -> bool {
        self.writes.iter().any(|w| &w.path == path)
    }

    /// Writes `text` at `path`: in its place when the set already writes `path`, else last.
    pub(crate) fn push(&mut self, write: Write) {
        match self.writes.iter_mut().find(|w| w.path == write.path) {
            Some(old) => old.text = write.text,
            None => self.writes.push(write),
        }
    }
}

/// A file a writer had to read and could not: still ciphertext, not text, or not readable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreadable {
    pub path: RelPath,
    pub error: ReadError,
}

/// A writer's plan: its write set, the paths of it that do not exist yet, and the lines it prints once applied.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    set: WriteSet,
    created: Vec<RelPath>,
    out: Vec<String>,
}

impl Plan {
    /// The files it writes.
    pub fn set(&self) -> &WriteSet {
        &self.set
    }

    /// The files of its write set that are not there yet, in the order it planned them.
    pub fn created(&self) -> &[RelPath] {
        &self.created
    }

    /// The lines the verb prints once the write set is applied.
    pub fn out(&self) -> &[String] {
        &self.out
    }

    /// Plans `text` for `path` in the store whose files are `files`, unless the file holds it already (brain's
    /// `Plan.put`); a file that is not there is one the plan creates.
    pub(crate) fn put(&mut self, files: &dyn StoreFiles, path: RelPath, text: String) {
        match files.read_text(&path) {
            Ok(held) if held == text => return,
            Err(ReadError::Missing) if !self.created.contains(&path) => self.created.push(path.clone()),
            _ => {}
        }
        self.set.push(Write { path, text });
    }

    /// Adds a line the verb prints.
    pub(crate) fn say(&mut self, line: impl Into<String>) {
        self.out.push(line.into());
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    #[test]
    fn a_plan_holds_exactly_the_files_whose_text_changes() {
        let files = MemoryStore::new().with(path("a.md"), "same").with(path("b.md"), "old");
        let mut plan = Plan::default();
        plan.put(&files, path("a.md"), "same".to_owned());
        plan.put(&files, path("b.md"), "new".to_owned());
        plan.put(&files, path("c.md"), "first".to_owned());
        plan.put(&files, path("c.md"), "made".to_owned());
        let writes: Vec<(&str, &str)> =
            plan.set().writes().iter().map(|w| (w.path.as_str(), w.text.as_str())).collect();
        assert_eq!(writes, [("b.md", "new"), ("c.md", "made")]);
        assert_eq!(plan.created(), [path("c.md")]);
        assert!(plan.set().has(&path("b.md")) && !plan.set().has(&path("a.md")));
    }
}
