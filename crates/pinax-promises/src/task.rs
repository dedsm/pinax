use std::fmt;

use pinax_kernel::date::Date;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TaskId {
    Number(i64),
    Text(String),
    Missing,
}

impl TaskId {
    pub fn number(&self) -> Option<i64> {
        match self {
            TaskId::Number(n) => Some(*n),
            _ => None,
        }
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            TaskId::Text(t) => Some(t),
            _ => None,
        }
    }
}

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskId::Number(n) => write!(f, "{n}"),
            TaskId::Text(t) => f.write_str(t),
            TaskId::Missing => f.write_str("None"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub uuid: String,
    pub id: TaskId,
    pub status: String,
    pub tags: Vec<String>,
    pub project: String,
    pub summary: String,
    pub priority: String,
    pub created: Option<Date>,
    pub due: Option<Date>,
    pub resolved: Option<Date>,
}

pub const OPEN: [&str; 3] = ["pending", "active", "paused"];

impl Task {
    pub fn age(&self, today: Date) -> Option<i64> {
        self.created.map(|c| today.days_since(c))
    }

    pub fn is_open(&self) -> bool {
        OPEN.contains(&self.status.as_str())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TaskRead {
    Ok(Vec<Task>),
    Unavailable(String),
    Off,
    Skipped,
    Absent(String),
}

#[cfg(test)]
impl Task {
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
    pub fn state(&self) -> ReadState {
        match self {
            TaskRead::Ok(_) => ReadState::Ok,
            TaskRead::Unavailable(_) => ReadState::Unavailable,
            TaskRead::Off => ReadState::Off,
            TaskRead::Skipped => ReadState::Skipped,
            TaskRead::Absent(_) => ReadState::Absent,
        }
    }

    pub fn detail(&self) -> Option<String> {
        match self {
            TaskRead::Ok(_) => None,
            TaskRead::Unavailable(why) | TaskRead::Absent(why) => Some(why.clone()),
            TaskRead::Off => Some("local.toml".to_owned()),
            TaskRead::Skipped => Some("--no-dstask".to_owned()),
        }
    }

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
