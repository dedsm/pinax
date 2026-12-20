//! A dstask task as Pinax reads it, and what reading the tasks came to (brain.py 6604–6612: `DstaskRead`,
//! `DSTASK_OPEN`).

use std::fmt;

use pinax_kernel::date::Date;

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

/// One task, as `dstask show-open --` or `show-resolved --` lists it: the parts Pinax reads.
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
    /// The date it was created, as written: its own offset's, the date the person saw.
    pub created: Option<Date>,
    /// The date it is due, as written; none when dstask has it unset.
    pub due: Option<Date>,
    /// The date it was resolved, as written (`show-resolved` lists it); none when dstask has it unset.
    pub resolved: Option<Date>,
}

/// The statuses of an open task (brain's `DSTASK_OPEN`).
pub const OPEN: [&str; 3] = ["pending", "active", "paused"];

impl Task {
    /// Its age on `today` (brain's `_task_age`): the days since the date it was created; none when it has none.
    pub fn age(&self, today: Date) -> Option<i64> {
        self.created.map(|c| today.days_since(c))
    }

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
            resolved: None,
        }
    }
}

/// How reading the open tasks went, as the documents name it (`sources.dstask.state`, `tasks_state`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::IntoStaticStr, strum::VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum ReadState {
    Ok,
    Unavailable,
    Off,
    Skipped,
    Absent,
}

impl ReadState {
    pub fn name(self) -> &'static str {
        self.into()
    }
}

impl TaskRead {
    /// How the read went.
    pub fn state(&self) -> ReadState {
        match self {
            TaskRead::Ok(_) => ReadState::Ok,
            TaskRead::Unavailable(_) => ReadState::Unavailable,
            TaskRead::Off => ReadState::Off,
            TaskRead::Skipped => ReadState::Skipped,
            TaskRead::Absent(_) => ReadState::Absent,
        }
    }

    /// Why dstask gave no tasks, in a few words: its own reason, or what turned it off (`local.toml`) or skipped it
    /// (`--no-dstask`); none when it answered.
    pub fn detail(&self) -> Option<String> {
        match self {
            TaskRead::Ok(_) => None,
            TaskRead::Unavailable(why) | TaskRead::Absent(why) => Some(why.clone()),
            TaskRead::Off => Some("local.toml".to_owned()),
            TaskRead::Skipped => Some("--no-dstask".to_owned()),
        }
    }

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
    fn an_id_reads_as_dstask_wrote_it() {
        assert_eq!(
            [TaskId::Number(7), TaskId::Text("x".into()), TaskId::Missing].map(|i| i.to_string()),
            ["7", "x", "None"]
        );
    }
}
