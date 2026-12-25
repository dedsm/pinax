use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

use pinax_exec::run::{Command, RunOutcome};
use pinax_exec::tool::{Source, Tool};
use pinax_promises::ports::{
    Answer, Change, ChangeError, Finish, Finishing, Modification, NewTask, ProjectEdit, Reopening, SyncError, Tasks,
};
use pinax_promises::task::{Status, Task, TaskId, reference};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::sync::Exchange;

type LocalVars<'a> = &'a dyn Fn() -> Vec<OsString>;

#[derive(Clone)]
pub struct Dstask<'a> {
    tool: Tool,
    repo: Option<PathBuf>,
    git_local_vars: LocalVars<'a>,
}

impl<'a> Dstask<'a> {
    pub fn new(tool: Tool, repo: Option<PathBuf>, git_local_vars: LocalVars<'a>) -> Dstask<'a> {
        Dstask { tool, repo, git_local_vars }
    }
}

impl Tasks for Dstask<'_> {
    fn show_open(&self, timeout_seconds: u64) -> Answer {
        self.show("show-open", timeout_seconds)
    }

    fn show_resolved(&self, timeout_seconds: u64) -> Answer {
        self.show("show-resolved", timeout_seconds)
    }

    fn add(&self, task: &NewTask, timeout_seconds: u64) -> Result<(), String> {
        let mut args = vec!["add".to_owned()];
        args.extend(task.tags.iter().map(|tag| format!("+{tag}")));
        args.extend(task.project.iter().map(|project| format!("project:{project}")));
        args.extend(task.due.map(|due| format!("due:{due}")));
        args.extend(["--".to_owned(), guard(&task.text)]);
        self.ran(&args, &[], timeout_seconds).map(drop)
    }

    fn change(&self, uuid: &str, change: &Change, timeout_seconds: u64) -> Result<(), ChangeError> {
        self.reach(uuid, change, timeout_seconds).map(drop)
    }

    fn finish(&self, uuid: &str, timeout_seconds: u64) -> Result<Finish, ChangeError> {
        let Some(Run { since, ended }) = self.reach(uuid, &Change::Done, timeout_seconds)? else {
            return Ok(Finish::Already);
        };
        Ok(match ended {
            Ok(()) => Finish::Now(self.finishing(&since, uuid, timeout_seconds)),
            Err(said) if was_not_open(&said) => Finish::Already,
            Err(said) => Finish::Unsure(said),
        })
    }

    // D-042
    fn reopen(&self, uuid: &str, only: Option<&Finishing>, timeout_seconds: u64) -> Result<Reopening, String> {
        let file = |status: Status| format!("{status}/{uuid}.yml");
        let finished = file(Status::Resolved);
        let open: Vec<String> = [Status::Pending, Status::Active, Status::Paused].map(file).into();
        let open: Vec<&str> = open.iter().map(String::as_str).collect();
        let added = self.commit(&["--diff-filter=A"], &[&finished], timeout_seconds)?;
        let Some(commit) = added.clone() else { return Ok(Reopening::NeverOpen) };
        if added != self.commit(&["--diff-filter=D"], &open, timeout_seconds)? {
            return Ok(Reopening::NeverOpen);
        }
        if only.is_some_and(|Finishing(only)| *only != commit) {
            return Ok(Reopening::ChangedSince);
        }
        let files = format!(":(glob)*/{uuid}.yml");
        if added != self.commit(&[], &[&files], timeout_seconds)? || self.edited(&files, timeout_seconds)? {
            return Ok(Reopening::ChangedSince);
        }
        self.undo(&commit, uuid, "Reopened", timeout_seconds).map(|()| Reopening::Reopened)
    }

    fn sync(&self, limit_seconds: u64) -> Result<(), SyncError> {
        match (self.absent(), &self.repo) {
            (Some(why), _) => Err(SyncError::Absent(why)),
            (None, None) => Err(SyncError::Absent(NO_HOME.to_owned())),
            (None, Some(repo)) => Exchange::new(self.command(limit_seconds), repo, limit_seconds).run(),
        }
    }
}

const NO_HOME: &str = "no dstask repository: no home directory";

pub(crate) const ATTEMPTS: u8 = 3;

struct Run {
    since: String,
    ended: Result<(), String>,
}

// D-042
fn was_not_open(said: &str) -> bool {
    said.starts_with("no open task with ID")
}

fn gone(uuid: &str) -> ChangeError {
    ChangeError::Failed(format!("{} is no longer among the tasks as it was", reference(uuid)))
}

fn differs(before: Option<&Task>, after: &Task) -> bool {
    before.is_none_or(|b| {
        (&b.status, &b.tags, &b.project, b.due) != (&after.status, &after.tags, &after.project, after.due)
    })
}

fn said(change: &Change) -> &'static str {
    match change {
        Change::Done => "Resolved",
        Change::Start => "Started",
        Change::Stop => "Stopped",
        Change::Modify(_) => "Modified",
        Change::ClearDue => "Edited",
    }
}

// D-042
fn needs_guard(text: &str) -> bool {
    let text = text.trim_start_matches(' ');
    let lower = text.to_lowercase();
    let signed = text.len() > 1 && (text.starts_with('+') || text.starts_with('-'));
    let named = ["project:", "due:", "due.", "template:"].iter().any(|p| lower.starts_with(p));
    signed || named || matches!(text, "--" | "/" | "P0" | "P1" | "P2" | "P3")
}

fn guard(text: &str) -> String {
    if needs_guard(text) { format!(" {text}") } else { text.to_owned() }
}

fn unguard(summary: &str) -> String {
    summary.strip_prefix(' ').filter(|rest| needs_guard(rest)).unwrap_or(summary).to_owned()
}

fn modify_args(wanted: &Modification) -> Vec<String> {
    let mut args = vec!["modify".to_owned()];
    args.extend(wanted.tags.iter().map(|tag| format!("+{tag}")));
    args.extend(wanted.untags.iter().map(|tag| format!("-{tag}")));
    args.extend(wanted.project.iter().map(|project| match project {
        ProjectEdit::Set(name) => format!("project:{name}"),
        ProjectEdit::Leave(name) => format!("-project:{name}"),
    }));
    args.extend(wanted.due.map(|date| format!("due:{date}")));
    args
}

// D-042
fn cleared_due() -> Result<tempfile::NamedTempFile, String> {
    let file = tempfile::NamedTempFile::new().and_then(|file| {
        std::fs::write(file.path(), "due:\n")?;
        Ok(file)
    });
    file.map_err(|e| format!("the due date cannot be cleared: {e}"))
}

fn editor_word(path: &std::path::Path) -> Result<&str, String> {
    path.to_str()
        .filter(|p| !p.contains(char::is_whitespace))
        .ok_or_else(|| "the due date cannot be cleared: the temporary directory's path has a space".to_owned())
}

impl Dstask<'_> {
    fn reach(&self, uuid: &str, change: &Change, timeout_seconds: u64) -> Result<Option<Run>, ChangeError> {
        for _ in 0..ATTEMPTS {
            let before = self.snapshot(timeout_seconds)?;
            let target = before.iter().find(|t| t.uuid == uuid).ok_or_else(|| gone(uuid))?;
            if change.reached(target) {
                return Ok(None);
            }
            if target.is_done() {
                return Err(ChangeError::Finished);
            }
            let number = target.id.number().ok_or_else(|| gone(uuid))?;
            let head =
                self.commit(&[], &[], timeout_seconds).map_err(ChangeError::Failed)?.ok_or_else(|| gone(uuid))?;
            let ran = self.run(number, change, timeout_seconds);
            let after = self.snapshot(timeout_seconds)?;
            let mut strayed = false;
            for other in after.iter().filter(|t| t.uuid != uuid && change.reached(t)) {
                if !differs(before.iter().find(|b| b.uuid == other.uuid), other) {
                    continue;
                }
                let lost = |why| ChangeError::Strayed { other: other.uuid.clone(), why };
                let ours = self.ours(&head, change, number, other, timeout_seconds).map_err(lost)?;
                for commit in ours {
                    strayed = true;
                    self.undo(&commit, &other.uuid, "Put back", timeout_seconds).map_err(lost)?;
                }
            }
            let now = after.iter().find(|t| t.uuid == uuid);
            if strayed {
                continue;
            }
            if now.is_some_and(|now| change.reached(now)) {
                return Ok(Some(Run { since: head, ended: ran }));
            }
            if let Err(why) = ran
                && now.is_some_and(|now| now.id == target.id)
            {
                return Err(ChangeError::Failed(why));
            }
        }
        Err(ChangeError::Failed("the tasks kept changing: run it again".to_owned()))
    }

    fn absent(&self) -> Option<String> {
        if self.tool.source() == Source::Variable {
            return None;
        }
        match &self.repo {
            None => Some(NO_HOME.to_owned()),
            Some(repo) if !repo.is_dir() => Some(format!("no dstask repository at {}", repo.display())),
            Some(_) => None,
        }
    }

    fn command(&self, timeout_seconds: u64) -> Command {
        Command::new(self.tool.program())
            .env_remove((self.git_local_vars)())
            .timeout(Duration::from_secs(timeout_seconds))
    }

    fn ran(&self, args: &[String], env: &[(&str, String)], timeout_seconds: u64) -> Result<String, String> {
        if let Some(why) = self.absent() {
            return Err(why);
        }
        let command =
            env.iter().fold(self.command(timeout_seconds).args(args), |command, (key, value)| command.env(*key, value));
        match command.run() {
            RunOutcome::Ok(out) => Ok(String::from_utf8_lossy(&out.stdout).into_owned()),
            other => Err(plain(other.detail().unwrap_or("dstask failed"))),
        }
    }

    fn snapshot(&self, timeout_seconds: u64) -> Result<Vec<Task>, ChangeError> {
        let mut all = Vec::new();
        for verb in ["show-open", "show-resolved"] {
            match self.show(verb, timeout_seconds) {
                Answer::Tasks(tasks) => all.extend(tasks),
                Answer::Unavailable(why) | Answer::Absent(why) => return Err(ChangeError::Failed(why)),
            }
        }
        Ok(all)
    }

    fn run(&self, number: i64, change: &Change, timeout_seconds: u64) -> Result<(), String> {
        let step = |args: Vec<String>, env: &[(&str, String)]| {
            let mut all = vec![number.to_string()];
            all.extend(args);
            all.push("--".to_owned());
            self.ran(&all, env, timeout_seconds).map(drop)
        };
        match change {
            Change::Done => step(vec!["done".into()], &[]),
            Change::Start => step(vec!["start".into()], &[]),
            Change::Stop => step(vec!["stop".into()], &[]),
            Change::Modify(wanted) => step(modify_args(wanted), &[]),
            Change::ClearDue => {
                let cleared = cleared_due()?;
                let editor = format!("cp {}", editor_word(cleared.path())?);
                step(vec!["edit".into()], &[("EDITOR", editor)])
            }
        }
    }

    fn commit(&self, filters: &[&str], paths: &[&str], timeout_seconds: u64) -> Result<Option<String>, String> {
        let filters = [&["-n1"], filters].concat();
        Ok(self.commits(&filters, paths, timeout_seconds)?.into_iter().next())
    }

    fn commits(&self, filters: &[&str], paths: &[&str], timeout_seconds: u64) -> Result<Vec<String>, String> {
        let mut args: Vec<String> = ["git", "log", "--format=%H"].map(str::to_owned).into();
        args.extend(filters.iter().map(|f| (*f).to_owned()));
        args.push("--".to_owned());
        args.extend(paths.iter().map(|p| (*p).to_owned()));
        let out = self.ran(&args, &[], timeout_seconds)?;
        Ok(out.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_owned).collect())
    }

    fn ours(
        &self,
        head: &str,
        change: &Change,
        number: i64,
        other: &Task,
        timeout_seconds: u64,
    ) -> Result<Vec<String>, String> {
        let line = format!("{} {number}: {}", said(change), guard(&other.summary));
        let grep = format!("--grep={}", line.trim_end());
        let files = format!(":(glob)*/{}.yml", other.uuid);
        self.commits(&["-F", &grep, &format!("{head}..HEAD")], &[&files], timeout_seconds)
    }

    fn finishing(&self, head: &str, uuid: &str, timeout_seconds: u64) -> Option<Finishing> {
        let filters = ["--diff-filter=A", &format!("{head}..HEAD")];
        let added = self.commits(&filters, &[&format!("{}/{uuid}.yml", Status::Resolved)], timeout_seconds).ok()?;
        <[String; 1]>::try_from(added).ok().map(|[commit]| Finishing(commit))
    }

    fn edited(&self, files: &str, timeout_seconds: u64) -> Result<bool, String> {
        if let Some(why) = self.absent() {
            return Err(why);
        }
        match self.command(timeout_seconds).args(["git", "diff", "--quiet", "HEAD", "--", files]).run() {
            RunOutcome::Ok(_) => Ok(false),
            RunOutcome::Unavailable(failure) if failure.exit == Some(1) => Ok(true),
            other => Err(plain(other.detail().unwrap_or("dstask failed"))),
        }
    }

    // D-042
    fn undo(&self, commit: &str, uuid: &str, said: &str, timeout_seconds: u64) -> Result<(), String> {
        let files = format!(":(glob)*/{uuid}.yml");
        let git = |args: &[&str]| {
            let mut all = vec!["git".to_owned()];
            all.extend(args.iter().map(|a| (*a).to_owned()));
            all.extend(["--".to_owned(), files.clone()]);
            self.ran(&all, &[], timeout_seconds).map(drop)
        };
        let restore = |source: &str| git(&["restore", source, "--staged", "--worktree"]);
        restore(&format!("--source={commit}~1"))?;
        git(&["commit", "--no-gpg-sign", "-m", &format!("{said} {}", reference(uuid))]).inspect_err(|_| {
            let _ = restore("--source=HEAD");
        })
    }

    fn show(&self, verb: &str, timeout_seconds: u64) -> Answer {
        if let Some(why) = self.absent() {
            return Answer::Absent(why);
        }
        let outcome = self.command(timeout_seconds).args([verb, "--"]).run();
        match outcome {
            RunOutcome::Ok(out) => tasks(&out.stdout),
            RunOutcome::Unavailable(failure) if failure.did_not_run() && failure.detail.contains("not found") => {
                Answer::Absent(failure.detail)
            }
            other => Answer::Unavailable(other.detail().unwrap_or("dstask failed").to_owned()),
        }
    }
}

pub(crate) fn plain(message: &str) -> String {
    anstream::adapter::strip_str(message).to_string()
}

const NO_DATE_PREFIX: &str = "0001-";

fn date_of<D: std::str::FromStr>(timestamp: &str) -> Option<D> {
    if timestamp.starts_with(NO_DATE_PREFIX) {
        return None;
    }
    timestamp.get(..10)?.parse().ok()
}

pub fn tasks(stdout: &[u8]) -> Answer {
    let Ok(doc) = serde_json::from_slice::<Value>(stdout) else {
        return Answer::Unavailable("dstask output is not JSON".into());
    };
    let Value::Array(items) = doc else {
        return Answer::Unavailable("dstask output is not JSON (a list of tasks)".into());
    };
    let task = |item: Value| match item {
        Value::Object(_) => serde_json::from_value::<Raw>(item).ok().map(Task::from),
        _ => None,
    };
    Answer::Tasks(items.into_iter().filter_map(task).collect())
}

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

#[derive(Deserialize)]
#[serde(untagged)]
enum RawId {
    Number(i64),
    Other(Value),
}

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
            status: raw.status.into(),
            tags: raw.tags,
            project: raw.project,
            summary: unguard(&raw.summary),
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
    fn a_field_of_any_type_reads_as_text_and_only_an_object_is_a_task() {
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
        let answer = Dstask::new(tool, Some(missing.clone()), &Vec::new).show_open(1);
        assert_eq!(answer, Answer::Absent(format!("no dstask repository at {}", missing.display())));
        let tool = Tool::find("dstask", "PINAX_DSTASK", None, None);
        assert_eq!(
            Dstask::new(tool, None, &Vec::new).show_open(1),
            Answer::Absent("no dstask repository: no home directory".into())
        );
    }

    #[test]
    fn a_program_that_is_not_there_is_absent() {
        let dir = tempfile::tempdir().unwrap();
        let program = dir.path().join("dstask");
        let tool = Tool::find("dstask", "PINAX_DSTASK", Some(OsStr::new(program.as_os_str())), None);
        let Answer::Absent(why) = Dstask::new(tool, Some(dir.path().into()), &Vec::new).show_open(1) else {
            panic!("absent")
        };
        assert!(why.ends_with("not found"), "{why}");
    }
}
