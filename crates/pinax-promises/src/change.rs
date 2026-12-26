use std::fmt;

use pinax_kernel::message::of_tasks;
use uuid::Uuid;

use crate::edit::{Modification, NewTask};
use crate::file::{Kept, Stamp};
use crate::ports::{FileEdit, Finishing, Folder, Imported, Place, RecordError, Tasks, Unread};
use crate::read::{Settings, kept};
use crate::task::{Progress, ReadState, Task, TaskRead, reference, unreferenced};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TaskError {
    Off,
    Unread(Unread),
    NotChanged(String),
    Taken(String),
    NoTask(String),
    Ambiguous { given: String, all: Vec<String> },
    Finished(String),
    ChangedSince(String),
    NeedsWith(&'static str),
    NotSet(&'static str),
    NotOneLine,
    NotATag(String),
    NotAPerson(String),
    Capitals(String),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskError::Off => {
                write!(f, "tasks {}: {}", ReadState::Off.name(), TaskRead::Off.detail().unwrap_or_default())
            }
            TaskError::Unread(unread) => write!(f, "tasks {}: {}", ReadState::Unavailable.name(), unread.why),
            TaskError::NotChanged(why) => write!(f, "tasks not changed: {why}"),
            TaskError::Taken(lock) => write!(
                f,
                "tasks not changed: another program is using git in this store: it holds `{lock}`. Let it finish, then \
                 try again. If none is running, remove that file."
            ),
            TaskError::NoTask(given) => write!(f, "no task {given}"),
            TaskError::Ambiguous { given, all } => write!(f, "ambiguous task {given}: {}", all.join(", ")),
            TaskError::Finished(id) => write!(f, "{id} is done: reopen it first"),
            TaskError::ChangedSince(id) => write!(f, "{id} changed since it was finished"),
            TaskError::NeedsWith(flag) => write!(f, "{flag} needs --with <person>"),
            TaskError::NotSet(key) => write!(f, "{key} is not set in pinax.toml: name the tag it puts"),
            TaskError::NotOneLine => f.write_str("a task's text is one line, and not empty"),
            TaskError::NotATag(text) => write!(f, "'{text}' is not a tag: one word, not starting with project:"),
            TaskError::NotAPerson(path) => write!(f, "{path} is not a person page (tag person)"),
            TaskError::Capitals(path) => {
                write!(f, "{path}: a task cannot be tied to a page whose name has capitals")
            }
        }
    }
}

impl From<Unread> for TaskError {
    fn from(unread: Unread) -> TaskError {
        TaskError::Unread(unread)
    }
}

impl From<RecordError> for TaskError {
    fn from(error: RecordError) -> TaskError {
        match error {
            RecordError::Taken(lock) => TaskError::Taken(lock),
            RecordError::Failed(why) => TaskError::NotChanged(why),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Done,
    Start,
    Stop,
    Modify(Modification),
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImportCounts {
    pub imported: usize,
    pub here: usize,
}

fn refused_or_already(change: &Change, task: &Task) -> Result<Option<&'static str>, TaskError> {
    let started = task.progress() == Some(Progress::Started);
    match change {
        Change::Done => Ok(task.is_done().then_some("is done already")),
        _ if task.is_done() => Err(TaskError::Finished(task.reference())),
        Change::Start => Ok(started.then_some("is started already")),
        Change::Stop => Ok((!started).then_some("is not started")),
        Change::Modify(_) => Ok(None),
    }
}

fn next_id(now: Stamp, taken: &[String]) -> String {
    let mut name = format!("{now} {}", taken.join(" "));
    loop {
        let id = Uuid::new_v5(&Uuid::NAMESPACE_OID, name.as_bytes()).to_string();
        if !taken.contains(&id) {
            return id;
        }
        name.push('+');
    }
}

#[derive(Clone, Copy)]
pub struct Keeper<'a> {
    pub settings: Settings,
    pub tasks: &'a dyn Tasks,
    pub now: Stamp,
}

impl Keeper<'_> {
    fn on(&self) -> Result<(), TaskError> {
        if self.settings.enabled { Ok(()) } else { Err(TaskError::Off) }
    }

    fn kept(&self, folder: Folder, is_meant: impl Fn(&str) -> bool) -> Result<Vec<Kept>, TaskError> {
        self.on()?;
        Ok(kept(self.tasks, folder, is_meant)?)
    }

    pub fn open(&self) -> Result<Vec<Task>, TaskError> {
        Ok(self.kept(Folder::Open, |_| true)?.iter().map(Kept::task).collect())
    }

    fn meant(&self, is_meant: impl Fn(&str) -> bool) -> Result<Vec<Kept>, TaskError> {
        let mut found = self.kept(Folder::Open, &is_meant)?;
        found.extend(self.kept(Folder::Done, &is_meant)?);
        Ok(found)
    }

    fn given(&self, given: &str) -> Result<Kept, TaskError> {
        let start = unreferenced(given).to_ascii_lowercase();
        let mut found = self.meant(|id| start.len() >= 8 && id.to_ascii_lowercase().starts_with(&start))?;
        match (found.pop(), found.is_empty()) {
            (None, _) => Err(TaskError::NoTask(given.to_owned())),
            (Some(one), true) => Ok(one),
            (Some(last), false) => {
                found.push(last);
                let all = found.into_iter().map(|kept| kept.place.id).collect();
                Err(TaskError::Ambiguous { given: given.to_owned(), all })
            }
        }
    }

    fn named(&self, uuid: &str) -> Result<Kept, TaskError> {
        self.meant(|id| id == uuid)?.pop().ok_or_else(|| TaskError::NoTask(reference(uuid)))
    }

    pub fn find(&self, given: &str) -> Result<Task, TaskError> {
        self.given(given).map(|kept| kept.task())
    }

    fn record(&self, edits: &[FileEdit], tasks: usize) -> Result<(), TaskError> {
        Ok(self.tasks.record(edits, &of_tasks(tasks))?)
    }

    fn written(&self, was: Option<&Place>, now: &Kept) -> Result<Vec<FileEdit>, TaskError> {
        let text = now.file.written().map_err(TaskError::NotChanged)?;
        let left = was.filter(|was| **was != now.place).map(|was| FileEdit { place: was.clone(), text: None });
        let edit = FileEdit { place: now.place.clone(), text: Some(text) };
        Ok(left.into_iter().chain([edit]).collect())
    }

    fn all_ids(&self) -> Result<Vec<String>, TaskError> {
        let mut ids = self.tasks.ids(Folder::Open)?;
        ids.extend(self.tasks.ids(Folder::Done)?);
        ids.sort();
        Ok(ids)
    }

    pub fn add(&self, new: &NewTask) -> Result<Task, TaskError> {
        self.on()?;
        let place = Place { folder: Folder::Open, id: next_id(self.now, &self.all_ids()?) };
        let kept = Kept { place, file: new.file(self.now) };
        self.record(&self.written(None, &kept)?, 1)?;
        Ok(kept.task())
    }

    pub fn change(&self, given: &str, change: &Change) -> Result<Outcome, TaskError> {
        let target = self.given(given)?;
        let task = target.task();
        if let Some(already) = refused_or_already(change, &task)? {
            return Ok(Outcome::Already(task, already));
        }
        let mut changed = target.clone();
        match change {
            Change::Done => self.is_finished(&mut changed),
            Change::Start => changed.file.state = Progress::Started,
            Change::Stop => changed.file.state = Progress::Stopped,
            Change::Modify(modification) => modification.apply(&mut changed.file),
        }
        if changed != target {
            self.record(&self.written(Some(&target.place), &changed)?, 1)?;
        }
        let said = if matches!(change, Change::Modify(_)) { changed.task() } else { task };
        Ok(Outcome::Done(said))
    }

    pub(crate) fn change_each(&self, tasks: &[Task], modification: &Modification) -> Result<(), TaskError> {
        let mut edits = Vec::new();
        for task in tasks {
            let mut kept = self.named(&task.uuid)?;
            modification.apply(&mut kept.file);
            edits.extend(self.written(None, &kept)?);
        }
        self.record(&edits, tasks.len()).map(drop)
    }

    fn is_finished(&self, kept: &mut Kept) {
        kept.place.folder = Folder::Done;
        kept.file.done = Some(self.now);
    }

    pub fn finish(&self, uuid: &str) -> Result<Option<Finished>, TaskError> {
        let target = self.named(uuid)?;
        if target.is_done() {
            return Ok(None);
        }
        let mut finished = target.clone();
        self.is_finished(&mut finished);
        self.record(&self.written(Some(&target.place), &finished)?, 1)?;
        Ok(Some(Finished { task: target.task(), finishing: self.tasks.last_change(&finished.place).ok() }))
    }

    pub fn reopen(&self, given: &str) -> Result<Outcome, TaskError> {
        self.reopened(self.given(given)?)
    }

    pub fn take_back(&self, uuid: &str, finishing: &Finishing) -> Result<Outcome, TaskError> {
        let target = self.named(uuid)?;
        if target.is_done() && self.tasks.last_change(&target.place)? != *finishing {
            return Err(TaskError::ChangedSince(reference(uuid)));
        }
        self.reopened(target)
    }

    fn reopened(&self, target: Kept) -> Result<Outcome, TaskError> {
        if !target.is_done() {
            return Ok(Outcome::Already(target.task(), "is open already"));
        }
        let mut open = target.clone();
        open.place.folder = Folder::Open;
        open.file.done = None;
        self.record(&self.written(Some(&target.place), &open)?, 1)?;
        Ok(Outcome::Done(open.task()))
    }

    pub fn import(&self, tasks: Vec<Imported>) -> Result<ImportCounts, TaskError> {
        self.on()?;
        let here = self.all_ids()?;
        let all = tasks.len();
        let mut edits = Vec::new();
        for Imported { id, is_done, file } in tasks.into_iter().filter(|task| !here.contains(&task.id)) {
            let folder = if is_done { Folder::Done } else { Folder::Open };
            edits.extend(self.written(None, &Kept { place: Place { folder, id }, file })?);
        }
        let imported = edits.len();
        if imported > 0 {
            self.record(&edits, imported)?;
        }
        Ok(ImportCounts { imported, here: all - imported })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::memory::MemoryTasks;

    const NOW: &str = "2026-12-09T12:00:00+00:00";

    fn keeper(tasks: &MemoryTasks) -> Keeper<'_> {
        Keeper { settings: Settings { enabled: true }, tasks, now: NOW.parse().expect("a time") }
    }

    fn new(text: &str) -> NewTask {
        NewTask { text: text.to_owned(), ..NewTask::default() }
    }

    #[test]
    fn two_tasks_made_at_one_time_have_ids_of_their_own_that_say_nothing_of_them() {
        let (one, other) = (MemoryTasks::default(), MemoryTasks::default());
        let [first, second] = ["a", "a"].map(|text| keeper(&one).add(&new(text)).expect("a task").uuid);
        assert_ne!(first, second);
        assert_eq!(keeper(&other).add(&new("another text")).expect("a task").uuid, first);
        assert_eq!(*one.messages.borrow(), ["tasks: 1 file", "tasks: 1 file"]);
    }

    #[test]
    fn a_change_that_changes_nothing_is_no_commit() {
        let tasks = MemoryTasks::default();
        let id = keeper(&tasks).add(&new("a")).expect("a task").uuid;
        let same = Change::Modify(Modification { text: Some("a".to_owned()), ..Modification::default() });
        assert!(matches!(keeper(&tasks).change(&id, &same), Ok(Outcome::Done(_))));
        assert!(matches!(keeper(&tasks).change(&id, &Change::Stop), Ok(Outcome::Already(_, "is not started"))));
        assert_eq!(tasks.messages.borrow().len(), 1);
    }

    #[test]
    fn a_finishing_is_taken_back_only_while_nothing_changed_the_task_since() {
        let tasks = MemoryTasks::default();
        let id = keeper(&tasks).add(&new("a")).expect("a task").uuid;
        let Finished { finishing, .. } = keeper(&tasks).finish(&id).expect("it finishes").expect("it was open");
        let finishing = finishing.expect("what it did is known");
        assert_eq!(keeper(&tasks).finish(&id), Ok(None));
        let since = Finishing(9);
        assert!(matches!(keeper(&tasks).take_back(&id, &since), Err(TaskError::ChangedSince(_))));
        assert!(matches!(keeper(&tasks).take_back(&id, &finishing), Ok(Outcome::Done(_))));
        assert_eq!(keeper(&tasks).open().expect("the open tasks").len(), 1);
    }

    #[test]
    fn a_finishing_that_is_not_known_is_none_and_one_that_cannot_be_compared_is_not_taken_back() {
        let tasks = MemoryTasks::default();
        let [first, second] = ["a", "b"].map(|text| keeper(&tasks).add(&new(text)).expect("a task").uuid);
        let known = keeper(&tasks).finish(&first).expect("it finishes").expect("it was open").finishing.expect("known");
        tasks.forgets.set(true);
        let finished = keeper(&tasks).finish(&second).expect("it finishes").expect("it was open");
        assert_eq!(finished.finishing, None);
        assert!(matches!(keeper(&tasks).take_back(&first, &known), Err(TaskError::Unread(_))));
        assert_eq!(keeper(&tasks).open().expect("the open tasks").len(), 0);
    }

    #[test]
    fn a_start_of_an_id_that_two_tasks_have_names_both_and_a_short_one_names_none() {
        let tasks = MemoryTasks::default();
        for (folder, id) in [(Folder::Open, "aaaaaaaa-1"), (Folder::Done, "aaaaaaaa-2")] {
            tasks.holds(folder, id, "text = \"a\"\nstate = \"open\"\n");
        }
        let all = vec!["aaaaaaaa-1".to_owned(), "aaaaaaaa-2".to_owned()];
        assert_eq!(
            keeper(&tasks).find("task:AAAAAAAA"),
            Err(TaskError::Ambiguous { given: "task:AAAAAAAA".into(), all })
        );
        assert_eq!(keeper(&tasks).find("aaaaaaa"), Err(TaskError::NoTask("aaaaaaa".into())));
    }

    #[test]
    fn a_commit_that_fails_says_no_task_changed() {
        let tasks = MemoryTasks { refuses: Some(RecordError::Failed("no key".into())), ..MemoryTasks::default() };
        let said = keeper(&tasks).add(&new("a")).expect_err("refused").to_string();
        assert_eq!(said, "tasks not changed: no key");
    }
}
