//! Running `<dstask> show-open --` and parsing what it prints into Promises' tasks, once (brain.py 6616–6647).
//!
//! Without PINAX_DSTASK, a missing repository (DSTASK_GIT_REPO, else `~/.dstask`) is absent and dstask is not run; a
//! program that is not found is absent too. A failure, a timeout, or output that is not a JSON list is unavailable
//! with its reason. Each object of the list is a task; anything else in it is passed over.

use std::path::PathBuf;
use std::time::Duration;

use pinax_exec::run::{Command, RunOutcome};
use pinax_exec::tool::{Source, Tool};
use pinax_promises::ports::{Answer, Tasks};
use pinax_promises::task::{Task, TaskId, date_of};
use serde_json::Value;

/// dstask, as the composition root found it.
#[derive(Clone, Debug)]
pub struct Dstask {
    tool: Tool,
    repo: Option<PathBuf>,
}

impl Dstask {
    /// The dstask `tool` names, whose repository is `repo` (DSTASK_GIT_REPO, else `~/.dstask`; none with neither a
    /// variable nor a home directory).
    pub fn new(tool: Tool, repo: Option<PathBuf>) -> Dstask {
        Dstask { tool, repo }
    }
}

impl Tasks for Dstask {
    fn show_open(&self, timeout_seconds: u64) -> Answer {
        if self.tool.source() != Source::Variable {
            match &self.repo {
                None => return Answer::Absent("no dstask repository: no home directory".into()),
                Some(repo) if !repo.is_dir() => {
                    return Answer::Absent(format!("no dstask repository at {}", repo.display()));
                }
                Some(_) => {}
            }
        }
        let outcome = Command::new(self.tool.program())
            .args(["show-open", "--"])
            .timeout(Duration::from_secs(timeout_seconds))
            .run();
        match outcome {
            RunOutcome::Ok(out) => tasks(&out.stdout),
            RunOutcome::Unavailable(failure) if failure.did_not_run() && failure.detail.contains("not found") => {
                Answer::Absent(failure.detail)
            }
            other => Answer::Unavailable(other.detail().unwrap_or("dstask failed").to_owned()),
        }
    }
}

/// The tasks in `stdout`, dstask's JSON list; unavailable when it is not one.
pub fn tasks(stdout: &[u8]) -> Answer {
    let Ok(doc) = serde_json::from_slice::<Value>(stdout) else {
        return Answer::Unavailable("dstask output is not JSON".into());
    };
    let Value::Array(items) = doc else {
        return Answer::Unavailable("dstask output is not JSON (a list of tasks)".into());
    };
    Answer::Tasks(items.iter().filter_map(task).collect())
}

/// One task of the list: an object; its fields read as brain reads them (`str(t.get(…))`, absent ones empty).
fn task(item: &Value) -> Option<Task> {
    let object = item.as_object()?;
    let text = |key: &str| match object.get(key) {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    };
    let tags = match object.get("tags") {
        Some(Value::Array(tags)) => tags.iter().filter_map(|t| t.as_str().map(str::to_owned)).collect(),
        _ => Vec::new(),
    };
    let id = match object.get("id") {
        None | Some(Value::Null) => TaskId::Missing,
        Some(Value::Number(n)) if n.is_i64() => TaskId::Number(n.as_i64().unwrap_or_default()),
        Some(_) => TaskId::Text(text("id")),
    };
    Some(Task {
        uuid: text("uuid"),
        id,
        status: text("status"),
        tags,
        project: text("project"),
        summary: text("summary"),
        priority: text("priority"),
        created: date_of(&text("created")),
        due: date_of(&text("due")),
    })
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::*;

    #[test]
    fn a_list_of_objects_is_the_tasks() {
        let out = br#"[{"uuid":"u1","id":4,"status":"pending","tags":["a","b"],"project":"p","summary":"s",
            "priority":"P1","created":"2026-12-04T23:59:00-05:00","due":"0001-01-01T00:00:00Z"}, 3, {"uuid":"u2"}]"#;
        let Answer::Tasks(tasks) = tasks(out) else { panic!("tasks") };
        assert_eq!(
            tasks[0],
            Task {
                uuid: "u1".into(),
                id: TaskId::Number(4),
                status: "pending".into(),
                tags: vec!["a".into(), "b".into()],
                project: "p".into(),
                summary: "s".into(),
                priority: "P1".into(),
                created: "2026-12-04".parse().ok(),
                due: None,
            }
        );
        assert_eq!((tasks.len(), &tasks[1].id, tasks[1].project.as_str()), (2, &TaskId::Missing, ""));
    }

    #[test]
    fn what_is_not_a_json_list_is_unavailable() {
        assert_eq!(tasks(b"nope"), Answer::Unavailable("dstask output is not JSON".into()));
        assert_eq!(tasks(b"{}"), Answer::Unavailable("dstask output is not JSON (a list of tasks)".into()));
    }

    #[test]
    fn no_repository_without_the_variable_is_absent_and_never_runs() {
        let dir = tempfile::tempdir().unwrap();
        let tool = Tool::find("dstask", "PINAX_DSTASK", None, None);
        let missing = dir.path().join("none");
        let answer = Dstask::new(tool, Some(missing.clone())).show_open(1);
        assert_eq!(answer, Answer::Absent(format!("no dstask repository at {}", missing.display())));
        let tool = Tool::find("dstask", "PINAX_DSTASK", None, None);
        assert_eq!(
            Dstask::new(tool, None).show_open(1),
            Answer::Absent("no dstask repository: no home directory".into())
        );
    }

    #[test]
    fn a_program_that_is_not_there_is_absent() {
        let dir = tempfile::tempdir().unwrap();
        let program = dir.path().join("dstask");
        let tool = Tool::find("dstask", "PINAX_DSTASK", Some(OsStr::new(program.as_os_str())), None);
        let Answer::Absent(why) = Dstask::new(tool, Some(dir.path().into())).show_open(1) else { panic!("absent") };
        assert!(why.ends_with("not found"), "{why}");
    }
}
