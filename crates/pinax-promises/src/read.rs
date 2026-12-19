//! Reading the open tasks (brain.py 6620–6647 `_dstask_read`) and a capture item's project page (14829–14841
//! `_task_project_page`).
//!
//! The configuration decides first: `tasks.enabled = false` (local.toml) is off and dstask is never asked; then the
//! port answers (`show-open --` within `tasks.timeout_seconds`), and only its open tasks are kept. A dstask that cannot
//! say is unavailable with its reason, never "no tasks".

use pinax_config::resolved::Resolved;
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::Page;
use pinax_pages::resolve::RefIndex;

use crate::ports::{Answer, Tasks};
use crate::task::TaskRead;

/// The key that switches the task source on or off on this machine.
const ENABLED: &str = "tasks.enabled";
/// The key that bounds a dstask call.
const TIMEOUT: &str = "tasks.timeout_seconds";
/// The prefix of a capture item that names a dstask task.
const ITEM_PREFIX: &str = "dstask:";

/// What the configuration says of reading dstask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// `tasks.enabled`: whether this machine reads dstask at all.
    pub enabled: bool,
    /// `tasks.timeout_seconds`: how long a dstask call may take.
    pub timeout_seconds: u64,
}

impl Settings {
    /// The settings `config` holds.
    pub fn of(config: &Resolved) -> Settings {
        Settings {
            enabled: config.value(ENABLED).as_bool() != Some(false),
            timeout_seconds: config.value(TIMEOUT).as_int().and_then(|n| u64::try_from(n).ok()).unwrap_or(1),
        }
    }
}

/// The open tasks, as `settings` let them be read from `tasks`; `skip` when the command asked not to read dstask.
pub fn read(settings: Settings, skip: bool, tasks: &dyn Tasks) -> TaskRead {
    if skip {
        return TaskRead::Skipped;
    }
    if !settings.enabled {
        return TaskRead::Off;
    }
    match tasks.show_open(settings.timeout_seconds) {
        Answer::Tasks(all) => TaskRead::Ok(all.into_iter().filter(|t| t.is_open()).collect()),
        Answer::Unavailable(why) => TaskRead::Unavailable(why),
        Answer::Absent(why) => TaskRead::Absent(why),
    }
}

/// The page of the project the dstask task a capture's `item` names (`dstask:<uuid>`) belongs to: the one page among
/// `pages` gives (the store's pages with frontmatter) its `project` names. None when the item names no dstask task, dstask
/// cannot say (`read` is asked only for such an item), the task has no project, or no single page carries that name.
pub fn project_page(
    item: &str,
    read: impl FnOnce() -> TaskRead,
    pages: impl FnOnce() -> Vec<(RelPath, Page)>,
) -> Option<RelPath> {
    let uuid = item.strip_prefix(ITEM_PREFIX)?;
    let read = read();
    let task = read.tasks().iter().find(|t| t.uuid == uuid)?;
    if task.project.is_empty() {
        return None;
    }
    let pages = pages();
    RefIndex::of(&pages).resolve(&task.project).map(|(path, _)| path.clone())
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use pinax_pages::frontmatter::parse;

    use super::*;
    use crate::task::Task;

    /// dstask answering `answer`, counting its calls and keeping the timeout it was given.
    struct Stub {
        answer: Answer,
        calls: Cell<u32>,
        timeout: Cell<u64>,
    }

    impl Stub {
        fn new(answer: Answer) -> Stub {
            Stub { answer, calls: Cell::new(0), timeout: Cell::new(0) }
        }
    }

    impl Tasks for Stub {
        fn show_open(&self, timeout_seconds: u64) -> Answer {
            self.calls.set(self.calls.get() + 1);
            self.timeout.set(timeout_seconds);
            self.answer.clone()
        }
    }

    fn task(uuid: &str, status: &str, project: &str) -> Task {
        Task { uuid: uuid.into(), id: "1".into(), status: status.into(), tags: vec![], project: project.into() }
    }

    fn on(timeout_seconds: u64) -> Settings {
        Settings { enabled: true, timeout_seconds }
    }

    #[test]
    fn only_the_open_tasks_are_kept_and_the_timeout_is_the_key_s() {
        let stub = Stub::new(Answer::Tasks(vec![
            task("a", "pending", ""),
            task("b", "resolved", ""),
            task("c", "paused", ""),
        ]));
        let read = read(on(2), false, &stub);
        let uuids: Vec<&str> = read.tasks().iter().map(|t| t.uuid.as_str()).collect();
        assert_eq!(uuids, ["a", "c"]);
        assert_eq!(stub.timeout.get(), 2);
    }

    #[test]
    fn off_and_skipped_never_ask_dstask() {
        let stub = Stub::new(Answer::Tasks(vec![]));
        assert_eq!(read(Settings { enabled: false, timeout_seconds: 3 }, false, &stub), TaskRead::Off);
        assert_eq!(read(on(3), true, &stub), TaskRead::Skipped);
        assert_eq!(stub.calls.get(), 0);
    }

    #[test]
    fn the_defaults_read_dstask_within_three_seconds() {
        assert_eq!(Settings::of(&Resolved::defaults()), on(3));
    }

    #[test]
    fn unavailable_and_absent_carry_their_reason_and_no_tasks() {
        let gone = read(on(3), false, &Stub::new(Answer::Unavailable("boom".into())));
        assert_eq!((gone.tasks().len(), gone), (0, TaskRead::Unavailable("boom".into())));
        let absent = read(on(3), false, &Stub::new(Answer::Absent("none".into())));
        assert_eq!(absent, TaskRead::Absent("none".into()));
    }

    #[test]
    fn a_task_s_project_page_is_the_one_page_of_that_name() {
        let page = |p: &str| (RelPath::new(p).unwrap(), parse("---\ntitle: x\n---\n").unwrap());
        let pages = || vec![page("projects/x.md"), page("projects/twin.md"), page("areas/twin.md")];
        let read =
            || TaskRead::Ok(vec![task("u1", "pending", "x"), task("u2", "pending", "twin"), task("u3", "pending", "")]);
        assert_eq!(project_page("dstask:u1", read, pages), RelPath::new("projects/x.md").ok());
        for item in ["dstask:u2", "dstask:u3", "dstask:gone"] {
            assert_eq!(project_page(item, read, pages), None, "{item}");
        }
        let asked = Cell::new(false);
        let never = || {
            asked.set(true);
            TaskRead::Ok(vec![])
        };
        assert_eq!(project_page("projects/x.md", never, pages), None);
        assert!(!asked.get(), "an item that names no task reads no dstask");
    }
}
