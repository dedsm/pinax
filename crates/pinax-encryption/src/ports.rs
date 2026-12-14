//! The encryption context's ports: what it asks of the repository (the git adapter implements it). It reads a path
//! at HEAD through the kernel's Revisions and a working file through the kernel's StoreFiles.

use std::collections::BTreeMap;
use std::path::Path;

use pinax_kernel::relpath::RelPath;

/// The checkout the store is, as git sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Checkout {
    /// No `.git` at the store's root: not a git repository at all.
    NotARepository,
    /// git did not run (it is missing, cannot start, or a signal ended it).
    GitDoesNotRun {
        /// Why, in one line (`/nonexistent/git: not found`).
        detail: String,
        /// What to do, which depends on where git was found (its variable, the build, PATH).
        remedy: String,
    },
    /// git ran and could not say where the repository is (a `.git` file that points nowhere, a broken repository).
    NoGitDir,
    /// A repository; whether this checkout's own git directory holds git-crypt's key (`git-crypt/keys/default` in
    /// `--absolute-git-dir`, not the common one: a linked worktree needs its own).
    Repository { has_key: bool },
}

/// The repository behind a store, as the crypt state reads it.
pub trait RepoProbe {
    /// The checkout the store is.
    fn checkout(&self) -> Checkout;

    /// The `filter.git-crypt.*` and `diff.git-crypt.*` keys in force, from every scope git reads, their names lower
    /// case, a key set without a value holding `""`.
    fn crypt_config(&self) -> BTreeMap<String, String>;

    /// Whether `path` names an existing regular file this user may execute.
    fn is_executable(&self, path: &Path) -> bool;

    /// The paths git tracks (the index), store-relative.
    fn tracked_files(&self) -> Vec<RelPath>;
}

#[cfg(any(test, feature = "testing"))]
pub use memory::MemoryRepo;

#[cfg(any(test, feature = "testing"))]
mod memory {
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::{Path, PathBuf};

    use pinax_kernel::relpath::RelPath;

    use super::{Checkout, RepoProbe};

    /// A repository in memory: the RepoProbe the context's domain tests hold.
    #[derive(Clone, Debug)]
    pub struct MemoryRepo {
        checkout: Checkout,
        config: BTreeMap<String, String>,
        executables: BTreeSet<PathBuf>,
        tracked: Vec<RelPath>,
    }

    impl MemoryRepo {
        /// A checkout as `checkout` says, with no configuration, no executable and nothing tracked.
        pub fn new(checkout: Checkout) -> MemoryRepo {
            MemoryRepo { checkout, config: BTreeMap::new(), executables: BTreeSet::new(), tracked: Vec::new() }
        }

        /// The same repository, with `key` set to `value`.
        pub fn with_config(mut self, key: &str, value: &str) -> MemoryRepo {
            self.config.insert(key.to_lowercase(), value.to_owned());
            self
        }

        /// The same repository, with `key` unset.
        pub fn without_config(mut self, key: &str) -> MemoryRepo {
            self.config.remove(&key.to_lowercase());
            self
        }

        /// The same repository, with an executable at `path`.
        pub fn with_executable(mut self, path: &str) -> MemoryRepo {
            self.executables.insert(PathBuf::from(path));
            self
        }

        /// The same repository, tracking `path`.
        pub fn tracking(mut self, path: RelPath) -> MemoryRepo {
            self.tracked.push(path);
            self
        }
    }

    impl RepoProbe for MemoryRepo {
        fn checkout(&self) -> Checkout {
            self.checkout.clone()
        }

        fn crypt_config(&self) -> BTreeMap<String, String> {
            self.config.clone()
        }

        fn is_executable(&self, path: &Path) -> bool {
            self.executables.contains(path)
        }

        fn tracked_files(&self) -> Vec<RelPath> {
            self.tracked.clone()
        }
    }
}
