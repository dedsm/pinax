//! The git adapter: the one place git runs. It implements, over git's output parsed here once, the ports of the
//! contexts that read a repository.

pub mod activity_cache;
pub mod history;
pub mod hooks_dir;
pub mod index;
pub mod objects;
pub mod probe;
pub mod remote;
pub mod repo;
pub mod setup;
pub mod staged;
pub mod universe;

mod cmd;
mod listing;
mod pool;
