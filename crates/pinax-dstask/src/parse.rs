//! Running `<dstask> show-open --` or `show-resolved --` and parsing what it prints into Promises' tasks, once
//! (brain.py 6616–6647).
//!
//! Without PINAX_DSTASK, a missing repository (DSTASK_GIT_REPO, else `~/.dstask`) is absent and dstask is not run; a
//! program that is not found is absent too. A failure, a timeout, or output that is not a JSON list is unavailable
//! with its reason. Each object of the list is a task, read by serde; anything else in it is passed over.

use std::path::PathBuf;
use std::time::Duration;

use pinax_exec::run::{Command, RunOutcome};
use pinax_exec::tool::{Source, Tool};
use pinax_promises::ports::{Answer, Tasks};
use pinax_promises::task::{Task, TaskId};
use serde::{Deserialize, Deserializer};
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
        self.show("show-open", timeout_seconds)
    }

    fn show_resolved(&self, timeout_seconds: u64) -> Answer {
        self.show("show-resolved", timeout_seconds)
    }
}

impl Dstask {
    /// What `<dstask> <verb> --` lists (the `--` bypasses an active dstask context).
    fn show(&self, verb: &str, timeout_seconds: u64) -> Answer {
        if self.tool.source() != Source::Variable {
            match &self.repo {
                None => return Answer::Absent("no dstask repository: no home directory".into()),
                Some(repo) if !repo.is_dir() => {
                    return Answer::Absent(format!("no dstask repository at {}", repo.display()));
                }
                Some(_) => {}
            }
        }
        let outcome =
            Command::new(self.tool.program()).args([verb, "--"]).timeout(Duration::from_secs(timeout_seconds)).run();
        match outcome {
            RunOutcome::Ok(out) => tasks(&out.stdout),
            RunOutcome::Unavailable(failure) if failure.did_not_run() && failure.detail.contains("not found") => {
                Answer::Absent(failure.detail)
            }
            other => Answer::Unavailable(other.detail().unwrap_or("dstask failed").to_owned()),
        }
    }
}

/// What dstask writes for a date it has not set (`0001-01-01T00:00:00Z`), brain's `_NO_DATE_PREFIX`.
const NO_DATE_PREFIX: &str = "0001-";

/// The calendar date of a dstask timestamp as written (brain.py 6650–6656 `_task_date`): its own offset's, so the
/// date the person saw. None for dstask's unset date and for what is no date. Generic over the date type, which `Task`
/// names, so the adapter reads no more of the kernel than Promises hands it.
fn date_of<D: std::str::FromStr>(timestamp: &str) -> Option<D> {
    if timestamp.starts_with(NO_DATE_PREFIX) {
        return None;
    }
    timestamp.get(..10)?.parse().ok()
}

/// The tasks in `stdout`, dstask's JSON list; unavailable when it is not one.
pub fn tasks(stdout: &[u8]) -> Answer {
    let Ok(doc) = serde_json::from_slice::<Value>(stdout) else {
        return Answer::Unavailable("dstask output is not JSON".into());
    };
    let Value::Array(items) = doc else {
        return Answer::Unavailable("dstask output is not JSON (a list of tasks)".into());
    };
    // Each element alone: an object is a task, anything else is passed over (a derived struct would also take an
    // array, field by field).
    let task = |item: Value| match item {
        Value::Object(_) => serde_json::from_value::<Raw>(item).ok().map(Task::from),
        _ => None,
    };
    Answer::Tasks(items.into_iter().filter_map(task).collect())
}

/// One task of the list as dstask writes it, its fields read as brain reads them (`str(t.get(…))`, absent ones
/// empty); every field takes any JSON, so every object is a task.
#[derive(Deserialize)]
struct Raw {
    #[serde(default, deserialize_with = "text")]
    uuid: String,
    #[serde(default)]
    id: Option<RawId>,
    #[serde(default, deserialize_with = "text")]
    status: String,
    #[serde(default, deserialize_with = "tags")]
    tags: Vec<String>,
    #[serde(default, deserialize_with = "text")]
    project: String,
    #[serde(default, deserialize_with = "text")]
    summary: String,
    #[serde(default, deserialize_with = "text")]
    priority: String,
    #[serde(default, deserialize_with = "text")]
    created: String,
    #[serde(default, deserialize_with = "text")]
    due: String,
    #[serde(default, deserialize_with = "text")]
    resolved: String,
}

/// A task's id: the number dstask prints, or anything else, read as its text (null is none, `Option`'s).
#[derive(Deserialize)]
#[serde(untagged)]
enum RawId {
    Number(i64),
    Other(Value),
}

/// A field as brain's `str(…)` reads it: a string as it is, null as empty, anything else as its JSON text.
fn text<'de, D: Deserializer<'de>>(field: D) -> Result<String, D::Error> {
    Ok(text_of(Value::deserialize(field)?))
}

fn text_of(value: Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(s) => s,
        other => other.to_string(),
    }
}

/// The tags: the strings of a list, anything else none.
fn tags<'de, D: Deserializer<'de>>(field: D) -> Result<Vec<String>, D::Error> {
    Ok(match Value::deserialize(field)? {
        Value::Array(tags) => tags.into_iter().filter_map(|t| t.as_str().map(str::to_owned)).collect(),
        _ => Vec::new(),
    })
}

impl From<Raw> for Task {
    fn from(raw: Raw) -> Task {
        Task {
            uuid: raw.uuid,
            id: match raw.id {
                None => TaskId::Missing,
                Some(RawId::Number(n)) => TaskId::Number(n),
                Some(RawId::Other(other)) => TaskId::Text(text_of(other)),
            },
            status: raw.status,
            tags: raw.tags,
            project: raw.project,
            summary: raw.summary,
            priority: raw.priority,
            created: date_of(&raw.created),
            due: date_of(&raw.due),
            resolved: date_of(&raw.resolved),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::*;

    #[test]
    fn a_list_of_objects_is_the_tasks() {
        let out = br#"[{"uuid":"u1","id":4,"status":"pending","tags":["a","b"],"project":"p","summary":"s",
            "priority":"P1","created":"2026-12-04T23:59:00-05:00","due":"0001-01-01T00:00:00Z",
            "resolved":"2026-12-22T10:00:00+01:00"}, 3, {"uuid":"u2"}]"#;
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
                resolved: "2026-12-22".parse().ok(),
            }
        );
        assert_eq!((tasks.len(), &tasks[1].id, tasks[1].project.as_str()), (2, &TaskId::Missing, ""));
    }

    #[test]
    fn a_field_is_read_as_brain_s_str_reads_it_and_only_an_object_is_a_task() {
        let out = br#"[{"id":"7","project":3,"summary":null,"tags":"x"}, {"id":1.5,"tags":["a",2]}, {"id":null},
            {"id":18446744073709551615}, ["u", 1], "u", null]"#;
        let Answer::Tasks(read) = tasks(out) else { panic!("tasks") };
        let ids: Vec<&TaskId> = read.iter().map(|t| &t.id).collect();
        assert_eq!(
            ids,
            [
                &TaskId::Text("7".into()),
                &TaskId::Text("1.5".into()),
                &TaskId::Missing,
                &TaskId::Text("18446744073709551615".into())
            ]
        );
        assert_eq!((read[0].project.as_str(), read[0].summary.as_str(), read[0].tags.len()), ("3", "", 0));
        assert_eq!(read[1].tags, ["a"]);
    }

    #[test]
    fn a_timestamp_s_date_is_its_own_offset_s_and_the_unset_date_is_none() {
        let dates = |t: &str| {
            let Answer::Tasks(read) = tasks(format!(r#"[{{"created":"{t}","due":"{t}"}}]"#).as_bytes()) else {
                panic!("tasks")
            };
            (read[0].created, read[0].due)
        };
        let day = "2026-12-04".parse().ok();
        assert_eq!(dates("2026-12-04T23:59:00-05:00"), (day, day));
        assert_eq!(dates("0001-01-01T00:00:00Z"), (None, None));
        assert_eq!(dates(""), (None, None));
        assert_eq!(dates("2026-13-04T10:00:00Z"), (None, None));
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
