//! The git adapter: the one place git runs. It implements, over git's output parsed here once, the ports of the
//! contexts that read a repository: the kernel's Revisions (a path at HEAD and in the index) and encryption's
//! RepoProbe (the checkout, the filter's configuration, the tracked files), pages' PageUniverse (the files git sees,
//! or a walk of the store when it cannot say), and the Gate's StagedTree (the index a commit records).

pub mod repo;
pub mod staged;
pub mod universe;

mod cmd;
