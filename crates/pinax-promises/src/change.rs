use std::fmt;

use crate::ports::{Change, ChangeError, Finish, Finishing, NewTask, Reopening, SyncError, Tasks};
use crate::read::{Settings, read, read_resolved};
use crate::task::{Progress, ReadState, Task, TaskRead, reference, unreferenced};

pub const SYNC_TIMEOUT_VAR: &str = "PINAX_TASK_SYNC_TIMEOUT";

const SYNC_TIMEOUT_SECONDS: u64 = 120;

pub fn sync_timeout_seconds(given: Option<&str>) -> u64 {
    given.and_then(|text| text.trim().parse().ok()).unwrap_or(SYNC_TIMEOUT_SECONDS)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TaskError {
    Unreached { state: ReadState, why: String },
    NoTask(String),
    Ambiguous { given: String, all: Vec<String> },
    Finished(String),
    Strayed { other: String, id: String, why: String },
    ChangedSince(String),
    NeverOpen(String),
    NeedsWith(&'static str),
    NotSet(&'static str),
    NotOneLine,
    NotATag(String),
    NotAPerson(String),
    Capitals(String),
    NotSynced(String),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskError::Unreached { state, why } => write!(f, "tasks {}: {why}", state.name()),
            TaskError::NoTask(given) => write!(f, "no task {given}"),
            TaskError::Ambiguous { given, all } => write!(f, "ambiguous task {given}: {}", all.join(", ")),
            TaskError::Finished(id) => write!(f, "{id} is done: reopen it first"),
            TaskError::Strayed { other, id, why } => {
                write!(f, "{other} was changed instead of {id}, and could not be put back ({why})")
            }
            TaskError::ChangedSince(id) => write!(f, "{id} changed since it was finished"),
            TaskError::NeverOpen(id) => write!(f, "{id} was recorded finished and was never open"),
            TaskError::NeedsWith(flag) => write!(f, "{flag} needs --with <person>"),
            TaskError::NotSet(key) => write!(f, "{key} is not set in pinax.toml: name the tag it puts"),
            TaskError::NotOneLine => f.write_str("a task's text is one line, and not empty"),
            TaskError::NotATag(text) => write!(f, "'{text}' is not a tag: one word, not starting with project:"),
            TaskError::NotAPerson(path) => write!(f, "{path} is not a person page (tag person)"),
            TaskError::NotSynced(why) => write!(f, "tasks not synced: {why}"),
            TaskError::Capitals(path) => {
                write!(f, "{path}: a task cannot be tied to a page whose name has capitals")
            }
        }
    }
}

impl TaskError {
    fn of_sync(error: SyncError, limit_seconds: u64) -> TaskError {
        match error {
            SyncError::Absent(why) => TaskError::Unreached { state: ReadState::Absent, why },
            SyncError::TimedOut => {
                TaskError::NotSynced(format!("the remote took more than {limit_seconds} s: run it again"))
            }
            SyncError::Refused(why) => TaskError::NotSynced(why),
        }
    }

    pub(crate) fn of(error: ChangeError, target: &Task) -> TaskError {
        match error {
            ChangeError::Failed(why) => failed(why),
            ChangeError::Finished => TaskError::Finished(target.reference()),
            ChangeError::Strayed { other, why } => {
                TaskError::Strayed { other: reference(&other), id: target.reference(), why }
            }
        }
    }

    pub fn leaves_unsure(&self) -> bool {
        matches!(self, TaskError::Unreached { state: ReadState::Unavailable, .. } | TaskError::Strayed { .. })
    }
}

fn failed(why: impl Into<String>) -> TaskError {
    TaskError::Unreached { state: ReadState::Unavailable, why: why.into() }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Done(Task),
    Already(Task, &'static str),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finished {
    pub task: Task,
    pub finishing: Option<Finishing>,
}

fn tasks_of(read: TaskRead) -> Result<Vec<Task>, TaskError> {
    match read {
        TaskRead::Ok(tasks) => Ok(tasks),
        other => Err(TaskError::Unreached { state: other.state(), why: other.detail().unwrap_or_default() }),
    }
}

fn find<'a>(all: &'a [Task], given: &str) -> Result<&'a Task, TaskError> {
    let start = unreferenced(given).to_ascii_lowercase();
    let found: Vec<&Task> =
        all.iter().filter(|t| start.len() >= 8 && t.uuid.to_ascii_lowercase().starts_with(&start)).collect();
    match found.as_slice() {
        [one] => Ok(one),
        [] => Err(TaskError::NoTask(given.to_owned())),
        many => {
            Err(TaskError::Ambiguous { given: given.to_owned(), all: many.iter().map(|t| t.uuid.clone()).collect() })
        }
    }
}

fn refused_or_already(change: &Change, task: &Task) -> Result<Option<&'static str>, TaskError> {
    let started = task.progress() == Some(Progress::Started);
    match change {
        Change::Done => Ok(task.is_done().then_some("is done already")),
        _ if task.is_done() => Err(TaskError::Finished(task.reference())),
        Change::Start => Ok(started.then_some("is started already")),
        Change::Stop => Ok((!started).then_some("is not started")),
        Change::Modify(_) | Change::ClearDue => Ok(None),
    }
}

#[derive(Clone, Copy)]
pub struct Keeper<'a> {
    pub settings: Settings,
    pub tasks: &'a dyn Tasks,
}

impl Keeper<'_> {
    pub fn open(&self) -> Result<Vec<Task>, TaskError> {
        tasks_of(read(self.settings, false, self.tasks))
    }

    fn all(&self) -> Result<Vec<Task>, TaskError> {
        let mut all = self.open()?;
        all.extend(tasks_of(read_resolved(self.settings, false, self.tasks))?);
        Ok(all)
    }

    pub fn find(&self, given: &str) -> Result<Task, TaskError> {
        find(&self.all()?, given).cloned()
    }

    pub fn named(&self, uuid: &str) -> Result<Task, TaskError> {
        self.all()?.into_iter().find(|task| task.uuid == uuid).ok_or_else(|| TaskError::NoTask(reference(uuid)))
    }

    pub fn add(&self, new: &NewTask) -> Result<Task, TaskError> {
        let before = self.open()?;
        self.tasks.add(new, self.settings.timeout_seconds).map_err(failed)?;
        self.open()?
            .into_iter()
            .rfind(|t| t.summary == new.text && !before.iter().any(|b| b.uuid == t.uuid))
            .ok_or_else(|| failed("the task just added is not among the open ones"))
    }

    pub fn change(&self, given: &str, change: &Change) -> Result<Outcome, TaskError> {
        let target = self.find(given)?;
        if let Some(already) = refused_or_already(change, &target)? {
            return Ok(Outcome::Already(target, already));
        }
        let changed = self.tasks.change(&target.uuid, change, self.settings.timeout_seconds);
        changed.map_err(|error| TaskError::of(error, &target))?;
        Ok(Outcome::Done(target))
    }

    pub fn finish(&self, uuid: &str) -> Result<Option<Finished>, TaskError> {
        let target = self.named(uuid)?;
        if target.is_done() {
            return Ok(None);
        }
        let finish = self.tasks.finish(&target.uuid, self.settings.timeout_seconds);
        match finish.map_err(|error| TaskError::of(error, &target))? {
            Finish::Already => Ok(None),
            Finish::Now(finishing) => Ok(Some(Finished { task: target, finishing })),
            Finish::Unsure(why) => Err(failed(why)),
        }
    }

    pub fn sync(&self, limit_seconds: u64) -> Result<(), TaskError> {
        if !self.settings.enabled {
            return tasks_of(TaskRead::Off).map(drop);
        }
        self.tasks.sync(limit_seconds).map_err(|error| TaskError::of_sync(error, limit_seconds))
    }

    pub fn reopen(&self, given: &str) -> Result<Outcome, TaskError> {
        self.reopened(self.find(given)?, None)
    }

    pub fn take_back(&self, uuid: &str, finishing: &Finishing) -> Result<Outcome, TaskError> {
        self.reopened(self.named(uuid)?, Some(finishing))
    }

    fn reopened(&self, target: Task, only: Option<&Finishing>) -> Result<Outcome, TaskError> {
        if !target.is_done() {
            return Ok(Outcome::Already(target, "is open already"));
        }
        let id = target.reference();
        match self.tasks.reopen(&target.uuid, only, self.settings.timeout_seconds).map_err(failed)? {
            Reopening::Reopened => Ok(Outcome::Done(target)),
            Reopening::ChangedSince => Err(TaskError::ChangedSince(id)),
            Reopening::NeverOpen => Err(TaskError::NeverOpen(id)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sync_is_stopped_after_two_minutes_unless_told_otherwise() {
        assert_eq!([None, Some(""), Some("soon"), Some("-1")].map(sync_timeout_seconds), [120; 4]);
        assert_eq!(sync_timeout_seconds(Some("5")), 5);
        assert_eq!(
            TaskError::of_sync(SyncError::TimedOut, sync_timeout_seconds(None)).to_string(),
            "tasks not synced: the remote took more than 120 s: run it again"
        );
    }
}
