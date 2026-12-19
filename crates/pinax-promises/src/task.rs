//! A dstask task as Pinax reads it, and what reading the tasks came to (brain.py 6604–6612: `DstaskRead`,
//! `DSTASK_OPEN`).

/// One task, as `dstask show-open --` lists it: the parts Pinax reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    /// Its uuid: what a capture's `dstask:<uuid>` item names.
    pub uuid: String,
    /// Its id as dstask shows it (`dstask <id> modify …`): the number, or what dstask wrote in its place.
    pub id: String,
    /// Its status: `pending`, `active`, `paused`, `resolved`…
    pub status: String,
    /// Its tags.
    pub tags: Vec<String>,
    /// Its project; empty when it has none.
    pub project: String,
}

/// The statuses of an open task (brain's `DSTASK_OPEN`).
pub const OPEN: [&str; 3] = ["pending", "active", "paused"];

impl Task {
    /// Whether it is open: pending, active or paused.
    pub fn is_open(&self) -> bool {
        OPEN.contains(&self.status.as_str())
    }
}

/// What reading the open tasks came to: never "no tasks" for a dstask that could not say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TaskRead {
    /// dstask answered: its open tasks, in its order.
    Ok(Vec<Task>),
    /// dstask failed, timed out or printed what is not a list of tasks: why, in one line.
    Unavailable(String),
    /// `tasks.enabled` is false on this machine (local.toml): dstask is never run.
    Off,
    /// The command asked not to read dstask (`--no-dstask`).
    Skipped,
    /// There is no dstask here: no program, or no repository and no PINAX_DSTASK. Why, in one line.
    Absent(String),
}

impl TaskRead {
    /// The open tasks: none unless dstask answered.
    pub fn tasks(&self) -> &[Task] {
        match self {
            TaskRead::Ok(tasks) => tasks,
            _ => &[],
        }
    }
}
