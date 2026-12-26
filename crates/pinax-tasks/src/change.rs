use std::cmp::Reverse;
use std::fmt;

use pinax_kernel::message::of_tasks;
use uuid::Uuid;

use crate::edit::{Modification, NewTask};
use crate::file::{Kept, Stamp};
use crate::ports::{FileEdit, Folder, LastChange, Place, RecordError, Tasks};
use crate::read::{Settings, kept};
use crate::task::{PermanentId, Progress, ReadState, Task, TaskRead, Unread, is_named, reference, referenced};

const OPEN_ALREADY: &str = "is open already";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TaskError {
    Off,
    Unread(Unread),
    NotChanged(String),
    Taken(String),
    NoTask(String),
    Ambiguous { given: String, all: Vec<String> },
    Finished(String),
    ChangedSince { id: String, what: &'static str },
    OpenAlready(String),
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
            TaskError::NotChanged(why) => write!(f, "tasks not changed: {why}. Put that right, then try again."),
            TaskError::Taken(lock) => write!(
                f,
                "tasks not changed: another program is using git in this store: it holds `{lock}`. Let it finish, then \
                 try again. If none is running, remove that file."
            ),
            TaskError::NoTask(given) => write!(f, "no task {given}"),
            TaskError::Ambiguous { given, all } => write!(f, "ambiguous task {given}: {}", all.join(", ")),
            TaskError::Finished(id) => write!(f, "{id} is done: reopen it first"),
            TaskError::ChangedSince { id, what } => write!(f, "{id} changed since it was {what}"),
            TaskError::OpenAlready(id) => write!(f, "{id} {OPEN_ALREADY}"),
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
pub struct Made {
    pub task: Task,
    pub undo: Option<Undoing>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Undoing {
    was: Option<Kept>,
    now: Kept,
    by: LastChange,
    what: &'static str,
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

fn reopened(target: &Kept) -> Option<Kept> {
    target.is_done().then(|| {
        let mut open = target.clone();
        open.place.folder = Folder::Open;
        open.file.done = None;
        open
    })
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
        let named = referenced(given).unwrap_or(given);
        let mut found = self.meant(|id| is_named(id, named))?;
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

    fn start(&self, new: &NewTask) -> Result<Kept, TaskError> {
        self.on()?;
        let place = Place { folder: Folder::Open, id: next_id(self.now, &self.all_ids()?) };
        Ok(Kept { place, file: new.file(self.now) })
    }

    pub fn add(&self, new: &NewTask) -> Result<Task, TaskError> {
        let kept = self.start(new)?;
        self.record(&self.written(None, &kept)?, 1)?;
        Ok(kept.task())
    }

    pub fn known(&self, id: &PermanentId) -> Result<Task, TaskError> {
        self.named(id.as_str()).map(|kept| kept.task())
    }

    fn unfinished(&self, id: &PermanentId) -> Result<Kept, TaskError> {
        let kept = self.named(id.as_str())?;
        if kept.is_done() { Err(TaskError::Finished(reference(id.as_str()))) } else { Ok(kept) }
    }

    pub fn known_open(&self, id: &PermanentId) -> Result<Task, TaskError> {
        self.unfinished(id).map(|kept| kept.task())
    }

    pub fn done(&self) -> Result<Vec<Task>, TaskError> {
        let mut done = self.kept(Folder::Done, |_| true)?;
        done.sort_by_cached_key(|kept| {
            let on = kept.file.done;
            Reverse((on.and_then(|on| on.date()), on.and_then(|on| on.moment()), kept.place.id.clone()))
        });
        Ok(done.iter().map(Kept::task).collect())
    }

    fn made(&self, was: Option<Kept>, now: &Kept, what: &'static str) -> Result<Made, TaskError> {
        self.record(&self.written(was.as_ref().map(|was| &was.place), now)?, 1)?;
        let by = self.tasks.last_change(&now.place).ok();
        let undo = by.map(|by| Undoing { was, now: now.clone(), by, what });
        Ok(Made { task: now.task(), undo })
    }

    pub fn adds(&self, new: &NewTask) -> Result<Made, TaskError> {
        self.made(None, &self.start(new)?, "added")
    }

    pub fn modify(&self, id: &PermanentId, modification: &Modification) -> Result<Made, TaskError> {
        let target = self.unfinished(id)?;
        let mut changed = target.clone();
        modification.apply(&mut changed.file);
        self.made(Some(target), &changed, "changed")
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

    pub fn finish(&self, id: &PermanentId) -> Result<Option<Made>, TaskError> {
        let target = self.named(id.as_str())?;
        if target.is_done() {
            return Ok(None);
        }
        let mut finished = target.clone();
        self.is_finished(&mut finished);
        self.made(Some(target), &finished, "finished").map(Some)
    }

    pub fn reopen(&self, given: &str) -> Result<Outcome, TaskError> {
        let target = self.given(given)?;
        let Some(open) = reopened(&target) else { return Ok(Outcome::Already(target.task(), OPEN_ALREADY)) };
        self.record(&self.written(Some(&target.place), &open)?, 1)?;
        Ok(Outcome::Done(open.task()))
    }

    pub fn open_again(&self, id: &PermanentId) -> Result<Option<Made>, TaskError> {
        let target = self.named(id.as_str())?;
        let Some(open) = reopened(&target) else { return Ok(None) };
        self.made(Some(target), &open, "opened again").map(Some)
    }

    pub fn take_back(&self, undoing: &Undoing) -> Result<(), TaskError> {
        let Undoing { was, now, by, what } = undoing;
        let place = &now.place;
        let target = self.named(&place.id)?;
        if place.folder == Folder::Done && !target.is_done() {
            return Err(TaskError::OpenAlready(reference(&place.id)));
        }
        if target != *now || self.tasks.last_change(place)? != *by {
            return Err(TaskError::ChangedSince { id: reference(&place.id), what });
        }
        let edits = match was {
            Some(was) => self.written(Some(place), was)?,
            None => vec![FileEdit { place: place.clone(), text: None }],
        };
        self.record(&edits, 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit::Edit;
    use crate::ports::memory::MemoryTasks;

    const TODAY: &str = "2026-12-09";

    fn keeper(tasks: &MemoryTasks) -> Keeper<'_> {
        let now = Stamp::on(TODAY.parse().expect("a date")).expect("a stamp");
        Keeper { settings: Settings { enabled: true }, tasks, now }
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
        let id = keeper(&tasks).add(&new("a")).expect("a task").uuid.parse::<PermanentId>().expect("an id");
        let same = Change::Modify(Modification { text: Some("a".to_owned()), ..Modification::default() });
        assert!(matches!(keeper(&tasks).change(id.as_str(), &same), Ok(Outcome::Done(_))));
        assert!(matches!(keeper(&tasks).change(id.as_str(), &Change::Stop), Ok(Outcome::Already(_, "is not started"))));
        assert_eq!(tasks.messages.borrow().len(), 1);
    }

    #[test]
    fn a_finishing_is_taken_back_only_while_nothing_changed_the_task_since() {
        let tasks = MemoryTasks::default();
        let id = keeper(&tasks).add(&new("a")).expect("a task").uuid.parse::<PermanentId>().expect("an id");
        let undo = keeper(&tasks).finish(&id).expect("it finishes").expect("it was open").undo;
        let undo = undo.expect("what it did is known");
        assert_eq!(keeper(&tasks).finish(&id), Ok(None));
        let since = Undoing { by: LastChange(9), ..undo.clone() };
        assert!(matches!(keeper(&tasks).take_back(&since), Err(TaskError::ChangedSince { what: "finished", .. })));
        assert_eq!(keeper(&tasks).take_back(&undo), Ok(()));
        assert_eq!(keeper(&tasks).open().expect("the open tasks").len(), 1);
        assert!(matches!(keeper(&tasks).take_back(&undo), Err(TaskError::OpenAlready(_))));
    }

    #[test]
    fn a_finishing_is_not_taken_back_over_words_that_came_with_no_commit() {
        let tasks = MemoryTasks::default();
        let id: PermanentId = keeper(&tasks).add(&new("a")).expect("a task").uuid.parse().expect("an id");
        let undo = keeper(&tasks).finish(&id).expect("it finishes").expect("it was open").undo.expect("known");
        let place = Place { folder: Folder::Done, id: id.as_str().to_owned() };
        if let Some((text, _)) = tasks.files.borrow_mut().get_mut(&place) {
            *text = text.replace("text = \"a\"", "text = \"another\"");
        }
        assert!(matches!(keeper(&tasks).take_back(&undo), Err(TaskError::ChangedSince { what: "finished", .. })));
    }

    #[test]
    fn the_finished_ones_are_given_the_latest_first_by_the_moment_and_not_by_when_they_were_added() {
        let tasks = MemoryTasks::default();
        for (id, done) in [
            ("1", "2026-12-08T09:00:00Z"),
            ("2", "2026-12-08T18:30:00+02:00"),
            ("3", "2026-12-08"),
            ("4", "2026-12-08T17:00:00Z"),
            ("5", "2026-12-09"),
        ] {
            tasks.holds(Folder::Done, id, &format!("text = \"{id}\"\nstate = \"open\"\ndone = {done}\n"));
        }
        let done = keeper(&tasks).done().expect("the finished tasks");
        assert_eq!(done.iter().map(|task| task.summary.as_str()).collect::<Vec<_>>(), ["5", "4", "2", "1", "3"]);
    }

    #[test]
    fn what_a_change_did_is_put_back_and_one_added_is_there_no_more() {
        let tasks = MemoryTasks::default();
        let Made { task, undo } = keeper(&tasks).adds(&new("a")).expect("a task");
        let id: PermanentId = task.uuid.parse().expect("an id");
        let dated = Modification { due: Edit::To(TODAY.parse().expect("a date")), ..Modification::default() };
        let changed = keeper(&tasks).modify(&id, &dated).expect("a change");
        assert_eq!(changed.task.due.map(|due| due.to_string()).as_deref(), Some(TODAY));
        let added = undo.expect("what it did is known");
        assert!(matches!(keeper(&tasks).take_back(&added), Err(TaskError::ChangedSince { what: "added", .. })));
        assert_eq!(keeper(&tasks).take_back(&changed.undo.expect("known")), Ok(()));
        assert_eq!(keeper(&tasks).known(&id), Ok(task));
        assert_eq!(id.as_str()[..8].parse::<PermanentId>(), Err(()));
        let undo = keeper(&tasks).adds(&new("b")).expect("a task").undo.expect("known");
        assert_eq!(keeper(&tasks).take_back(&undo), Ok(()));
        assert_eq!(keeper(&tasks).open().expect("the open tasks").len(), 1);
        keeper(&tasks).finish(&id).expect("it finishes");
        assert!(matches!(keeper(&tasks).modify(&id, &dated), Err(TaskError::Finished(_))));
        assert_eq!(keeper(&tasks).done().expect("the finished tasks").len(), 1);
        assert_eq!(keeper(&tasks).open_again(&id).map(|made| made.is_some()), Ok(true));
        assert_eq!(keeper(&tasks).open_again(&id), Ok(None));
    }

    #[test]
    fn a_finishing_that_is_not_known_is_none_and_one_that_cannot_be_compared_is_not_taken_back() {
        let tasks = MemoryTasks::default();
        let [first, second] = ["a", "b"]
            .map(|text| keeper(&tasks).add(&new(text)).expect("a task").uuid.parse::<PermanentId>().expect("an id"));
        let known = keeper(&tasks).finish(&first).expect("it finishes").expect("it was open").undo.expect("known");
        tasks.forgets.set(true);
        let finished = keeper(&tasks).finish(&second).expect("it finishes").expect("it was open");
        assert_eq!(finished.undo, None);
        assert!(matches!(keeper(&tasks).take_back(&known), Err(TaskError::Unread(_))));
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
        assert_eq!(said, "tasks not changed: no key. Put that right, then try again.");
    }
}
