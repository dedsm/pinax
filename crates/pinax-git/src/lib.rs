#![cfg_attr(test, allow(clippy::too_many_lines))]

pub mod activity_cache;
pub mod history;
pub mod hooks_dir;
pub mod index;
pub mod objects;
pub mod probe;
pub mod remote;
pub mod repo;
pub mod seen;
pub mod setup;
pub mod staged;
pub mod tasks;
pub mod tasks_branch;

mod cmd;
mod draft;
mod held;
mod listing;
mod pool;
mod smudged;
mod stands;
