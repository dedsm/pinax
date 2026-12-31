use std::collections::BTreeSet;

use pinax_commits::apart::{Becoming, Kept, NotKept};
use pinax_commits::post_commit::PushOwed;
use pinax_git::tasks::reason;
use pinax_kernel::message::of_tasks;
use pinax_tasks::change::{Planned, TaskError};
use pinax_tasks::ports::FileEdit;

use super::Context;
use super::apart::committed;
use super::commit::is_no_newer_store;

pub struct TasksKept {
    pub left: Option<String>,
    pub push: PushOwed,
}

// D-098
pub fn keep<T>(planned: Planned<T>, cx: &Context<'_>) -> Result<(T, Option<TasksKept>), TaskError> {
    let Planned { files, then } = planned;
    Ok((then, keep_files(files, cx)?))
}

pub fn keep_files(files: Vec<FileEdit>, cx: &Context<'_>) -> Result<Option<TasksKept>, TaskError> {
    if files.is_empty() {
        return Ok(None);
    }
    is_no_newer_store(cx).map_err(|refusal| TaskError::NotChanged(refusal.message().to_owned()))?;
    let tasks = of_tasks(tasks_in(&files));
    let files = files.into_iter().map(|FileEdit { place, text }| Becoming { path: place.path(), text }).collect();
    match committed(files, &tasks, cx) {
        Ok(Kept::Committed { past_the_index, push }) => Ok(Some(TasksKept { left: past_the_index, push })),
        Ok(Kept::InTheFile) => Ok(None),
        Err(NotKept::Taken) => {
            let lock = cx.repo.git_dir().unwrap_or_default().join("index.lock");
            Err(TaskError::Taken(lock.display().to_string()))
        }
        Err(NotKept::Failed(why)) => Err(TaskError::NotChanged(reason(&why))),
    }
}

pub fn tasks_in(files: &[FileEdit]) -> usize {
    files.iter().map(|edit| &edit.place.id).collect::<BTreeSet<_>>().len()
}
