//! The Commits context's ports, each implemented by the git adapter. Index: the repository's index and HEAD as a
//! commit stages and records them (brain's `_git_store` calls in `cmd_commit`, `_classify_path`, `_git_add`,
//! `_stage_text` and `_reindex_staged`); the domain tests hold a `MemoryIndex`. HooksDir: the store's hooks directory
//! and where git runs hooks from (`_hooks_dir`, `_hooks_problems`, `_install_hooks`). Remote: the branch's push to
//! `origin` and the rebase that reconciles a moved remote (`_post_commit_push`).

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

use pinax_kernel::relpath::RelPath;

/// Why the index could not be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IndexError {
    /// git failed: why, as it said.
    Git(String),
    /// A verb that records a commit, refused while the fixed clock is in force and the store has not opted in: the
    /// refusal's text, as the composition root worded it.
    FixedClock(String),
}

impl fmt::Display for IndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IndexError::Git(why) | IndexError::FixedClock(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for IndexError {}

/// A blob written to the repository: its id, and the first bytes git stored, which say whether it is ciphertext.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blob {
    pub id: String,
    pub head: Vec<u8>,
}

/// How a `git commit` ended: whether it recorded the commit, and what it printed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    pub ok: bool,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

/// The repository's index and HEAD, by paths from the store's root.
pub trait Index {
    /// Whether the index holds `path`, or a file under it when it is a directory (`ls-files --error-unmatch`).
    fn tracks(&self, path: &RelPath) -> Result<bool, IndexError>;

    /// Whether HEAD holds `path` (a file or a directory); false when there is no HEAD.
    fn in_head(&self, path: &RelPath) -> Result<bool, IndexError>;

    /// The paths whose staged content differs from HEAD's (`diff --cached --name-only -z`), a rename as its new path
    /// alone when `renames`, as both of its paths when not. git's own names, never quoted.
    fn staged(&self, renames: bool) -> Result<Vec<String>, IndexError>;

    /// Stages `paths` as they are in the working tree, a path gone from it as a deletion (`add -A`).
    fn add(&self, paths: &[RelPath]) -> Result<(), IndexError>;

    /// The text the index holds at `path`, decrypted; none when it holds no file there.
    fn staged_text(&self, path: &RelPath) -> Result<Option<String>, IndexError>;

    /// The texts the index holds at `paths`, decrypted, each it holds; read once, as the commit records them.
    fn staged_texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, IndexError>;

    /// Every path the index holds (`ls-files --cached`).
    fn listed(&self) -> Result<Vec<RelPath>, IndexError>;

    /// Writes `text` as a blob, through the filter `path` takes (`hash-object -w --path`): encrypted, for a path
    /// git-crypt encrypts. Nothing is staged.
    fn hash(&self, path: &RelPath, text: &str) -> Result<Blob, IndexError>;

    /// Stages the blob `id` at `path` (a regular file), whatever the working tree holds.
    fn place(&self, path: &RelPath, id: &str) -> Result<(), IndexError>;

    /// Whether anything is staged: the index's blobs differ from HEAD's (`diff --cached --quiet --no-textconv`).
    fn has_staged(&self) -> Result<bool, IndexError>;

    /// Records what is staged as a commit with `message`; `IndexError::FixedClock` when the fixed clock refuses it.
    fn commit(&self, message: &str) -> Result<Recorded, IndexError>;
}

/// A hook's file in the hooks directory, as the hooks check reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HookFile {
    /// No regular file there.
    Missing,
    /// A file: whether it is executable, and its text, none when it cannot be read as UTF-8 text.
    Present { executable: bool, text: Option<String> },
}

/// The store's hooks directory: its shims, and where git runs hooks from.
pub trait HooksDir {
    /// The store's hooks directory (`.git/hooks`, or in a linked worktree the common git directory's), its links
    /// resolved.
    fn location(&self) -> PathBuf;

    /// The hook file `name` in it.
    fn read(&self, name: &str) -> HookFile;

    /// Whether `path` (a word a shim runs) exists.
    fn exists(&self, path: &str) -> bool;

    /// The directory git runs the store's hooks from (`rev-parse --git-path hooks`), its links resolved; why git
    /// cannot say, when it cannot.
    fn git_runs_from(&self) -> Result<PathBuf, String>;

    /// Writes `text` as the hook `name`, making the directory, when the file does not already hold it, and gives it
    /// `mode` either way.
    fn write(&self, name: &str, text: &str, mode: u32) -> Result<(), String>;

    /// Pins the store's own `core.hooksPath` (`config --local`) to `location`; git's reason when it cannot.
    fn pin(&self) -> Result<(), String>;
}

/// Why a push or a rebase did not go through: what git said on stderr, and its one-line account.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemoteError {
    pub stderr: String,
    pub detail: String,
}

/// The store's branch and its `origin`, as the push after a commit reaches them. Every git run here passes
/// PINAX_AUTOPUSH=1 down, so the hooks git runs for the commits a rebase replays push nothing, and ssh never prompts
/// (`ssh -oBatchMode=yes` unless GIT_SSH_COMMAND names another).
pub trait Remote {
    /// Whether the store has an `origin` (`remote get-url origin`).
    fn has_origin(&self) -> bool;

    /// The branch HEAD is on (`symbolic-ref --short HEAD`); none when HEAD is detached.
    fn branch(&self) -> Option<String>;

    /// `push --quiet origin <branch>`, never forced.
    fn push(&self, branch: &str) -> Result<(), RemoteError>;

    /// Whether the working tree and the index hold no change (`diff --quiet` and `diff --cached --quiet`, on blobs).
    fn is_clean(&self) -> bool;

    /// `pull --rebase --quiet origin <branch>`.
    fn rebase(&self, branch: &str) -> Result<(), RemoteError>;

    /// The paths a stopped rebase left conflicted (`diff --name-only -z --diff-filter=U`), git's own names.
    fn conflicted(&self) -> Vec<String>;

    /// `rebase --abort`: the store as it was committed.
    fn abort(&self);

    /// `fetch --quiet origin <branch>`, killed once `limit` has passed: a fetch that fails or times out leaves the
    /// state the last one left, which is all a reader asks of it.
    fn fetch(&self, branch: &str, limit: Duration);

    /// How far HEAD is ahead of `origin/<branch>` and behind it, in one `rev-list --left-right --count`; none when
    /// there is no such branch or git fails.
    fn counts(&self, branch: &str) -> Option<(u64, u64)>;

    /// When the store last fetched: its fetch head's modification time, in seconds after the Unix epoch, the fetch
    /// head found through git (`rev-parse --git-path FETCH_HEAD`, so a linked worktree's is its common directory's);
    /// none when it never fetched.
    fn fetched(&self) -> Option<i64>;
}

#[cfg(any(test, feature = "testing"))]
pub use memory::MemoryIndex;

#[cfg(any(test, feature = "testing"))]
mod memory {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use pinax_kernel::relpath::RelPath;
    use pinax_kernel::store::{CRYPT_HEADER, StoreFiles};

    use super::{Blob, Index, IndexError, Recorded};

    /// HEAD, the index and the working tree in memory: the in-memory Index the domain tests hold. Its working tree is
    /// a `StoreFiles` it is given; a path under `plain/` hashes to plaintext, every other to ciphertext, as a store
    /// whose clean filter skips `plain/` would.
    #[derive(Debug, Default)]
    pub struct MemoryIndex<W> {
        head: BTreeMap<String, String>,
        index: RefCell<BTreeMap<String, String>>,
        blobs: RefCell<BTreeMap<String, String>>,
        working: W,
        /// Whether the clean filter passes every path through as plaintext.
        plain_filter: bool,
        /// The messages committed, in order.
        pub commits: RefCell<Vec<String>>,
    }

    impl<W: StoreFiles> MemoryIndex<W> {
        /// HEAD and the index both holding `head`, over the working tree `working`.
        pub fn new(head: &[(&str, &str)], working: W) -> MemoryIndex<W> {
            let head: BTreeMap<String, String> = head.iter().map(|(p, t)| ((*p).to_owned(), (*t).to_owned())).collect();
            MemoryIndex {
                index: RefCell::new(head.clone()),
                head,
                blobs: RefCell::default(),
                working,
                plain_filter: false,
                commits: RefCell::default(),
            }
        }

        /// The same repository, with `text` staged at `path`.
        pub fn staging(self, path: &str, text: &str) -> MemoryIndex<W> {
            self.index.borrow_mut().insert(path.to_owned(), text.to_owned());
            self
        }

        /// The same repository, whose clean filter encrypts nothing.
        pub fn with_plain_filter(mut self) -> MemoryIndex<W> {
            self.plain_filter = true;
            self
        }

        /// The text the index holds at `path`.
        pub fn indexed(&self, path: &str) -> Option<String> {
            self.index.borrow().get(path).cloned()
        }

        fn under(map: &BTreeMap<String, String>, path: &str) -> bool {
            map.keys().any(|k| k == path || k.starts_with(&format!("{path}/")))
        }
    }

    impl<W: StoreFiles> Index for MemoryIndex<W> {
        fn tracks(&self, path: &RelPath) -> Result<bool, IndexError> {
            Ok(Self::under(&self.index.borrow(), path.as_str()))
        }

        fn in_head(&self, path: &RelPath) -> Result<bool, IndexError> {
            Ok(Self::under(&self.head, path.as_str()))
        }

        fn staged(&self, _renames: bool) -> Result<Vec<String>, IndexError> {
            let index = self.index.borrow();
            let mut names: Vec<String> =
                index.iter().filter(|(p, t)| self.head.get(*p) != Some(t)).map(|(p, _)| p.clone()).collect();
            names.extend(self.head.keys().filter(|p| !index.contains_key(*p)).cloned());
            names.sort();
            Ok(names)
        }

        fn add(&self, paths: &[RelPath]) -> Result<(), IndexError> {
            let mut index = self.index.borrow_mut();
            for path in paths {
                match self.working.read_text(path) {
                    Ok(text) => {
                        index.insert(path.to_string(), text);
                    }
                    Err(_) => {
                        index.retain(|k, _| k != path.as_str() && !k.starts_with(&format!("{path}/")));
                    }
                }
            }
            Ok(())
        }

        fn staged_text(&self, path: &RelPath) -> Result<Option<String>, IndexError> {
            Ok(self.indexed(path.as_str()))
        }

        fn staged_texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, IndexError> {
            let index = self.index.borrow();
            Ok(paths.iter().filter_map(|p| index.get(p.as_str()).map(|t| (p.clone(), t.clone()))).collect())
        }

        fn listed(&self) -> Result<Vec<RelPath>, IndexError> {
            Ok(self.index.borrow().keys().filter_map(|p| RelPath::new(p).ok()).collect())
        }

        fn hash(&self, path: &RelPath, text: &str) -> Result<Blob, IndexError> {
            let id = format!("blob{}", self.blobs.borrow().len());
            self.blobs.borrow_mut().insert(id.clone(), text.to_owned());
            let head = if self.plain_filter || path.as_str().starts_with("plain/") {
                text.as_bytes().to_vec()
            } else {
                CRYPT_HEADER.to_vec()
            };
            Ok(Blob { id, head })
        }

        fn place(&self, path: &RelPath, id: &str) -> Result<(), IndexError> {
            let text = self.blobs.borrow().get(id).cloned().ok_or_else(|| IndexError::Git(format!("no blob {id}")))?;
            self.index.borrow_mut().insert(path.to_string(), text);
            Ok(())
        }

        fn has_staged(&self) -> Result<bool, IndexError> {
            Ok(*self.index.borrow() != self.head)
        }

        fn commit(&self, message: &str) -> Result<Recorded, IndexError> {
            self.commits.borrow_mut().push(message.to_owned());
            Ok(Recorded { ok: true, stdout: Vec::new(), stderr: String::new() })
        }
    }
}
