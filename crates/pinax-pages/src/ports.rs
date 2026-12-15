//! The Pages context's port: the files of the store a page may be among, as the git adapter lists them.

use pinax_kernel::relpath::RelPath;

/// The store's files that may be pages: what git sees (tracked files, and untracked ones that are not ignored), or,
/// when git cannot say (no repository, or git failing), every file a walk of the store finds. Only regular files are
/// listed; which of them are pages is `discover`'s to decide.
pub trait PageUniverse {
    /// The files, in any order.
    fn files(&self) -> Vec<RelPath>;
}

#[cfg(any(test, feature = "testing"))]
pub use memory::MemoryUniverse;

#[cfg(any(test, feature = "testing"))]
mod memory {
    use super::{PageUniverse, RelPath};

    /// A fixed list of files: the in-memory PageUniverse domain tests hold.
    #[derive(Clone, Debug, Default)]
    pub struct MemoryUniverse(pub Vec<RelPath>);

    impl PageUniverse for MemoryUniverse {
        fn files(&self) -> Vec<RelPath> {
            self.0.clone()
        }
    }
}
