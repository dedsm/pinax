use pinax_kernel::date::Date;

use crate::people::carries;
use crate::task::{Progress, Task};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Tasks(Vec<Task>),
    Unavailable(String),
    Absent(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewTask {
    pub text: String,
    pub tags: Vec<String>,
    pub project: Option<String>,
    pub due: Option<Date>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectEdit {
    Set(String),
    Leave(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Modification {
    pub tags: Vec<String>,
    pub untags: Vec<String>,
    pub project: Option<ProjectEdit>,
    pub due: Option<Date>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Done,
    Start,
    Stop,
    Modify(Modification),
    ClearDue,
}

impl Change {
    pub fn reached(&self, task: &Task) -> bool {
        match self {
            Change::Done => task.is_done(),
            Change::Start => task.progress() == Some(Progress::Started),
            Change::Stop => task.progress() == Some(Progress::Stopped),
            Change::Modify(wanted) => wanted.holds(task),
            Change::ClearDue => task.due.is_none(),
        }
    }
}

impl Modification {
    fn holds(&self, task: &Task) -> bool {
        let has = |tag: &String| carries(&task.tags, tag);
        let project = match &self.project {
            Some(ProjectEdit::Set(name)) => task.project.eq_ignore_ascii_case(name),
            Some(ProjectEdit::Leave(name)) => !task.project.eq_ignore_ascii_case(name),
            None => true,
        };
        let due = self.due.is_none_or(|date| task.due == Some(date));
        self.tags.iter().all(has) && !self.untags.iter().any(has) && project && due
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChangeError {
    Failed(String),
    Finished,
    Strayed { other: String, why: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finishing(pub String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Finish {
    Already,
    Now(Option<Finishing>),
    Unsure(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reopening {
    Reopened,
    ChangedSince,
    NeverOpen,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SyncError {
    Absent(String),
    TimedOut,
    Refused(String),
}

pub trait Tasks {
    fn show_open(&self, timeout_seconds: u64) -> Answer;

    fn show_resolved(&self, timeout_seconds: u64) -> Answer;

    fn add(&self, task: &NewTask, timeout_seconds: u64) -> Result<(), String>;

    fn change(&self, uuid: &str, change: &Change, timeout_seconds: u64) -> Result<(), ChangeError>;

    fn finish(&self, uuid: &str, timeout_seconds: u64) -> Result<Finish, ChangeError>;

    fn reopen(&self, uuid: &str, only: Option<&Finishing>, timeout_seconds: u64) -> Result<Reopening, String>;

    fn sync(&self, limit_seconds: u64) -> Result<(), SyncError>;
}
