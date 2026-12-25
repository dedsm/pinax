use pinax_config::resolved::Resolved;
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::Page;
use pinax_pages::resolve::RefIndex;

use crate::ports::{Answer, Tasks};
use crate::task::{Task, TaskRead};

const ENABLED: &str = "tasks.enabled";
const TIMEOUT: &str = "tasks.timeout_seconds";
const ITEM_PREFIX: &str = "dstask:";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub enabled: bool,
    pub timeout_seconds: u64,
}

impl Settings {
    pub fn of(config: &Resolved) -> Settings {
        Settings {
            enabled: config.value(ENABLED).as_bool().expect("the registry declares tasks.enabled a boolean"),
            timeout_seconds: config
                .value(TIMEOUT)
                .as_int()
                .and_then(|n| u64::try_from(n).ok())
                .expect("the registry declares tasks.timeout_seconds a count of seconds"),
        }
    }
}

pub fn read(settings: Settings, skip: bool, tasks: &dyn Tasks) -> TaskRead {
    read_with(settings, skip, |timeout| tasks.show_open(timeout), Task::is_open)
}

pub fn read_resolved(settings: Settings, skip: bool, tasks: &dyn Tasks) -> TaskRead {
    read_with(settings, skip, |timeout| tasks.show_resolved(timeout), Task::is_done)
}

fn read_with(settings: Settings, skip: bool, ask: impl FnOnce(u64) -> Answer, keep: fn(&Task) -> bool) -> TaskRead {
    if skip {
        return TaskRead::Skipped;
    }
    if !settings.enabled {
        return TaskRead::Off;
    }
    match ask(settings.timeout_seconds) {
        Answer::Tasks(all) => TaskRead::Ok(all.into_iter().filter(keep).collect()),
        Answer::Unavailable(why) => TaskRead::Unavailable(why),
        Answer::Absent(why) => TaskRead::Absent(why),
    }
}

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

    use super::*;
    use crate::ports::{Change, ChangeError, Finish, Finishing, NewTask, Reopening, SyncError};
    use crate::task::Task;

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

        fn show_resolved(&self, timeout_seconds: u64) -> Answer {
            self.timeout.set(timeout_seconds);
            self.answer.clone()
        }

        fn add(&self, _: &NewTask, _: u64) -> Result<(), String> {
            Ok(())
        }

        fn change(&self, _: &str, _: &Change, _: u64) -> Result<(), ChangeError> {
            Ok(())
        }

        fn finish(&self, _: &str, _: u64) -> Result<Finish, ChangeError> {
            Ok(Finish::Already)
        }

        fn reopen(&self, _: &str, _: Option<&Finishing>, _: u64) -> Result<Reopening, String> {
            Ok(Reopening::Reopened)
        }

        fn sync(&self, _: u64) -> Result<(), SyncError> {
            Ok(())
        }
    }

    fn task(uuid: &str, status: &str, project: &str) -> Task {
        Task { status: status.into(), project: project.into(), ..Task::bare(uuid) }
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
    fn only_the_tasks_whose_status_is_resolved_are_kept() {
        let stub = Stub::new(Answer::Tasks(vec![task("a", "resolved", ""), task("b", "pending", "")]));
        let read = read_resolved(on(4), false, &stub);
        assert_eq!(read.tasks().iter().map(|t| t.uuid.as_str()).collect::<Vec<_>>(), ["a"]);
        assert_eq!(stub.timeout.get(), 4);
        assert_eq!(read_resolved(on(4), true, &stub), TaskRead::Skipped);
        assert_eq!(read_resolved(Settings { enabled: false, timeout_seconds: 4 }, false, &stub), TaskRead::Off);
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
}
