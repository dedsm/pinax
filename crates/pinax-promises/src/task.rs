//! A dstask task as Pinax reads it, and what reading the tasks came to (brain.py 6604–6612: `DstaskRead`,
//! `DSTASK_OPEN`; 6650–6656 `_task_date`).

use std::fmt;

use pinax_kernel::date::Date;

/// What dstask writes for a date it has not set (`0001-01-01T00:00:00Z`), brain's `_NO_DATE_PREFIX`.
const NO_DATE_PREFIX: &str = "0001-";

/// The calendar date of a dstask timestamp as written: its own offset, so the date the person saw. None for dstask's
/// unset date and for what is no date.
pub fn date_of(timestamp: &str) -> Option<Date> {
    if timestamp.starts_with(NO_DATE_PREFIX) {
        return None;
    }
    timestamp.get(..10)?.parse().ok()
}

/// A task's id as dstask printed it: a number, other text, or none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TaskId {
    Number(i64),
    Text(String),
    Missing,
}

impl TaskId {
    /// Its number, when dstask printed one.
    pub fn number(&self) -> Option<i64> {
        match self {
            TaskId::Number(n) => Some(*n),
            _ => None,
        }
    }

    /// The text dstask printed in place of a number, when it did.
    pub fn text(&self) -> Option<&str> {
        match self {
            TaskId::Text(t) => Some(t),
            _ => None,
        }
    }
}

/// As `dstask <id> modify …` names it (brain's `str()`: `None` when dstask printed none).
impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskId::Number(n) => write!(f, "{n}"),
            TaskId::Text(t) => f.write_str(t),
            TaskId::Missing => f.write_str("None"),
        }
    }
}

/// One task, as `dstask show-open --` lists it: the parts Pinax reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    /// Its uuid: what a capture's `dstask:<uuid>` item names.
    pub uuid: String,
    /// Its id as dstask shows it (`dstask <id> modify …`).
    pub id: TaskId,
    /// Its status: `pending`, `active`, `paused`, `resolved`…
    pub status: String,
    /// Its tags.
    pub tags: Vec<String>,
    /// Its project; empty when it has none.
    pub project: String,
    /// Its summary: what the day names it by.
    pub summary: String,
    /// Its priority as dstask writes it (`P2`…); empty when it has none.
    pub priority: String,
    /// The date it was created, as written (`date_of`).
    pub created: Option<Date>,
    /// The date it is due, as written; none when dstask has it unset.
    pub due: Option<Date>,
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

#[cfg(test)]
impl Task {
    /// A pending task `uuid` with no tags, project or dates: what a test of the domain starts from.
    pub(crate) fn bare(uuid: &str) -> Task {
        Task {
            uuid: uuid.into(),
            id: TaskId::Number(1),
            status: "pending".into(),
            tags: vec![],
            project: String::new(),
            summary: String::new(),
            priority: String::new(),
            created: None,
            due: None,
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timestamp_s_date_is_its_own_offset_s_and_the_unset_date_is_none() {
        assert_eq!(date_of("2026-12-04T23:59:00-05:00"), "2026-12-04".parse().ok());
        assert_eq!(date_of("0001-01-01T00:00:00Z"), None);
        assert_eq!(date_of(""), None);
        assert_eq!(date_of("2026-13-04T10:00:00Z"), None);
    }

    #[test]
    fn an_id_reads_as_dstask_wrote_it() {
        assert_eq!(
            [TaskId::Number(7), TaskId::Text("x".into()), TaskId::Missing].map(|i| i.to_string()),
            ["7", "x", "None"]
        );
    }
}
