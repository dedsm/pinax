//! The port Promises reaches dstask through. The dstask adapter implements it: it runs `<dstask> show-open --` (or
//! `show-resolved --`) and parses what it prints, once; the domain's tests hold an in-memory one.

use crate::task::Task;

/// What dstask said when asked for its tasks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Its list of tasks, as it printed them (any status; the domain keeps the open ones).
    Tasks(Vec<Task>),
    /// It failed, timed out, or printed what is not a list of tasks: why, in one line.
    Unavailable(String),
    /// There is no dstask to ask: why, in one line.
    Absent(String),
}

/// dstask's tasks (brain's `_dstask_read` less its configuration, which the domain applies).
pub trait Tasks {
    /// The tasks `show-open --` lists (the `--` bypasses an active dstask context), the call given `timeout_seconds`.
    fn show_open(&self, timeout_seconds: u64) -> Answer;

    /// The tasks `show-resolved --` lists, the call given `timeout_seconds`.
    fn show_resolved(&self, timeout_seconds: u64) -> Answer;
}
