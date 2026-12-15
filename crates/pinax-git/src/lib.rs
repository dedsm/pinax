//! The git adapter: the one place git runs. It implements, over git's output parsed here once, the ports of the
//! contexts that read a repository: the kernel's Revisions (a path at HEAD and in the index) and encryption's
//! RepoProbe (the checkout, the filter's configuration, the tracked files), and pages' PageUniverse (the files git
//! sees, or a walk of the store when it cannot say).

pub mod repo;
pub mod universe;

mod cmd;
