use crate::task::Task;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Tasks(Vec<Task>),
    Unavailable(String),
    Absent(String),
}

pub trait Tasks {
    fn show_open(&self, timeout_seconds: u64) -> Answer;

    fn show_resolved(&self, timeout_seconds: u64) -> Answer;
}
