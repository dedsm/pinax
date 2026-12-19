//! The git adapter: the one place git runs. It implements, over git's output parsed here once, the ports of the
//! contexts that read a repository: the kernel's Revisions (a path at HEAD and in the index) and encryption's
//! RepoProbe (the checkout, the filter's configuration, the tracked files), pages' PageUniverse (the files git sees,
//! or a walk of the store when it cannot say), the Gate's StagedTree (the index a commit records) and PushRange (the
//! history a push sends), the Commits context's Index (the index a commit stages and records), and Activity's History
//! (the commits, blobs and working-tree changes the activity clock folds) and ActivityCache (what it folded, kept under
//! the git directory). Every git verb that records a commit passes one place, which refuses it under the fixed clock
//! unless the store opts in.

pub mod activity_cache;
pub mod history;
pub mod index;
pub mod objects;
pub mod repo;
pub mod staged;
pub mod universe;

mod cmd;
