use pinax_config::resolved::Resolved;
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::Page;
use pinax_pages::resolve::RefIndex;

use crate::file::{Kept, TaskFile};
use crate::ports::{Folder, Place, Tasks};
use crate::task::{Remedy, Task, TaskRead, Unread, is_named, referenced};

const ENABLED: &str = "tasks.enabled";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub enabled: bool,
    pub waits: bool,
}

impl Settings {
    pub fn of(config: &Resolved, waits: bool) -> Settings {
        let enabled = config.value(ENABLED).as_bool().expect("the registry declares tasks.enabled a boolean");
        Settings { enabled, waits }
    }
}

// D-098
pub(crate) fn waits() -> Unread {
    let why = "a Pinax of before kept them on a branch of their own, and they wait to be moved into the store";
    Unread { why: why.to_owned(), remedy: Some(Remedy::Sync) }
}

pub(crate) fn kept(tasks: &dyn Tasks, folder: Folder, is_meant: impl Fn(&str) -> bool) -> Result<Vec<Kept>, Unread> {
    let ids = tasks.ids(folder)?;
    let meant = ids.into_iter().filter(|id| is_meant(id)).map(|id| Place { folder, id });
    let read = |place: Place| {
        let file = TaskFile::parse(&tasks.text(&place)?).map_err(|why| Unread {
            why: format!("{place}: {why}"),
            remedy: Some(Remedy::Says(tasks.put_back(&place))),
        })?;
        Ok(Kept { place, file })
    };
    meant.map(read).collect()
}

pub fn read(settings: Settings, skip: bool, tasks: &dyn Tasks) -> TaskRead {
    read_from(Folder::Open, settings, skip, tasks)
}

pub fn read_resolved(settings: Settings, skip: bool, tasks: &dyn Tasks) -> TaskRead {
    read_from(Folder::Done, settings, skip, tasks)
}

fn read_from(folder: Folder, settings: Settings, skip: bool, tasks: &dyn Tasks) -> TaskRead {
    if skip {
        return TaskRead::Skipped;
    }
    if !settings.enabled {
        return TaskRead::Off;
    }
    if settings.waits {
        return TaskRead::Unavailable(waits());
    }
    match kept(tasks, folder, |_| true) {
        Ok(kept) => {
            let mut tasks: Vec<Task> = kept.iter().map(Kept::task).collect();
            tasks.sort_by(|a, b| (a.created, &a.uuid).cmp(&(b.created, &b.uuid)));
            TaskRead::Ok(tasks)
        }
        Err(unread) => TaskRead::Unavailable(unread),
    }
}

pub fn project_page(
    item: &str,
    read: impl FnOnce() -> TaskRead,
    pages: impl FnOnce() -> Vec<(RelPath, Page)>,
) -> Option<RelPath> {
    let given = referenced(item)?;
    let read = read();
    let mut named = read.tasks().iter().filter(|t| is_named(&t.uuid, given));
    let task = named.next().filter(|_| named.next().is_none())?;
    if task.project.is_empty() {
        return None;
    }
    let pages = pages();
    RefIndex::of(&pages).resolve(&task.project).map(|(path, _)| path.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::memory::MemoryTasks;

    const ON: Settings = Settings { enabled: true, waits: false };

    #[test]
    fn off_and_skipped_read_no_task() {
        let tasks = MemoryTasks::default();
        assert_eq!(read(Settings { enabled: false, waits: true }, false, &tasks), TaskRead::Off);
        assert_eq!(read(ON, true, &tasks), TaskRead::Skipped);
        assert_eq!(tasks.reads.get(), 0);
        assert_eq!(read(ON, false, &tasks), TaskRead::Ok(Vec::new()));
        assert_eq!(Settings::of(&Resolved::defaults(), false), ON);
    }

    #[test]
    fn tasks_that_wait_to_be_moved_are_not_read_as_none() {
        let tasks = MemoryTasks::default();
        let waiting = Settings { waits: true, ..ON };
        let TaskRead::Unavailable(unread) = read(waiting, false, &tasks) else { panic!("they are read") };
        assert!(unread.why.ends_with("they wait to be moved into the store"), "{}", unread.why);
        assert_eq!((unread.remedy.as_ref().map(Remedy::as_str), tasks.reads.get()), (Some("`pinax sync`"), 0));
    }

    #[test]
    fn a_task_that_cannot_be_read_is_named_with_how_to_put_it_back() {
        let tasks = MemoryTasks::default();
        tasks.holds(Folder::Open, "a", "text = \"a\"\nstate = \"open\"\n");
        tasks.holds(Folder::Done, "b", "text = \"b\"\nstate = \"open\"\nwhim = 1\n");
        assert_eq!(read(ON, false, &tasks).tasks().len(), 1);
        let TaskRead::Unavailable(unread) = read_resolved(ON, false, &tasks) else { panic!("b is read") };
        assert!(unread.why.starts_with("done/b.toml: line 3: "), "{}", unread.why);
        assert_eq!(unread.remedy.as_ref().map(Remedy::as_str), Some("put done/b.toml back"));
    }
}
