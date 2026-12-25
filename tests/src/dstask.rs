use std::fs;
use std::path::{Path, PathBuf};

use crate::{Sandbox, SetUp};

const STUB: &str = r#"#!/bin/sh
d=$(dirname "$0")
echo "$*" >> "$d/argv"
mode=$(cat "$d/mode" 2>/dev/null || echo json)
list=tasks.json
case " $* " in *" show-resolved "*) list=resolved.json ;; esac
case "$mode" in
  exit1) echo "dstask: simulated failure" >&2; exit 1 ;;
  badjson) echo "this is not JSON" ;;
  timeout) exec sleep 30 ;;
  context-empty)
    case " $* " in
      *" -- "*) cat "$d/$list" ;;
      *) echo "[]" ;;
    esac ;;
  *) cat "$d/$list" ;;
esac
"#;

pub fn task(uuid: &str, id: u32, tags: &[&str], project: &str) -> serde_json::Value {
    serde_json::json!({
        "uuid": uuid, "id": id, "status": "pending", "summary": "a task", "notes": "",
        "tags": tags, "project": project, "priority": "P2",
        "created": "2026-12-04T10:00:00+01:00", "resolved": "0001-01-01T00:00:00Z",
        "due": "0001-01-01T00:00:00Z",
    })
}

impl Sandbox {
    fn dstask_dir(&self) -> PathBuf {
        self.real().join("dstask-stub")
    }

    #[track_caller]
    pub fn with_dstask(self) -> Sandbox {
        let stub = self.install_dstask();
        let program = stub.to_str().set_up("the stub's path is UTF-8").to_owned();
        self.with_env("PINAX_DSTASK", &program)
    }

    #[track_caller]
    pub fn with_dstask_on_path(self) -> Sandbox {
        let stub = self.install_dstask();
        let dir = stub.parent().set_up("the stub's directory").to_str().set_up("the stub's path is UTF-8").to_owned();
        let path = match std::env::var("PATH") {
            Ok(rest) if !rest.is_empty() => format!("{dir}:{rest}"),
            _ => dir,
        };
        self.without("PINAX_DSTASK").with_env("PATH", &path)
    }

    #[track_caller]
    fn install_dstask(&self) -> PathBuf {
        let dir = self.dstask_dir();
        fs::create_dir_all(&dir).set_up("the dstask stub's directory");
        let stub = dir.join("dstask");
        fs::write(&stub, STUB).set_up("the dstask stub");
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).set_up("the dstask stub's mode");
        }
        fs::write(dir.join("tasks.json"), "[]").set_up("the dstask stub's tasks");
        fs::write(dir.join("resolved.json"), "[]").set_up("the dstask stub's resolved tasks");
        stub
    }

    #[track_caller]
    pub fn tasks(&self, json: &serde_json::Value) {
        fs::write(self.dstask_dir().join("tasks.json"), json.to_string()).set_up("the dstask stub's tasks");
    }

    #[track_caller]
    pub fn resolved(&self, json: &serde_json::Value) {
        fs::write(self.dstask_dir().join("resolved.json"), json.to_string()).set_up("the dstask stub's resolved tasks");
    }

    #[track_caller]
    pub fn dstask_mode(&self, mode: &str) {
        fs::write(self.dstask_dir().join("mode"), mode).set_up("the dstask stub's mode");
    }

    pub fn dstask_calls(&self) -> Vec<String> {
        fs::read_to_string(self.dstask_dir().join("argv"))
            .map(|log| log.lines().map(str::to_owned).collect())
            .unwrap_or_default()
    }

    pub(crate) fn forget_dstask_calls(&self) {
        let _ = fs::remove_file(self.dstask_dir().join("argv"));
    }
}

const BETWEEN: &str = r#"#!/bin/sh
d=$(dirname "$0")
if [ -f "$d/left" ]; then
  left=$(cat "$d/left")
  if [ "$left" -eq 0 ]; then
    rm "$d/left"
    kill -"$(cat "$d/signal")" "$PPID"
    [ "$(cat "$d/signal")" = KILL ] && exit 1
  fi
  [ "$left" -eq 0 ] || echo $((left - 1)) > "$d/left"
fi
for arg in "$@"; do
  if [ "$arg" = "$(cat "$d/verb" 2>/dev/null)" ] && [ -f "$d/script" ]; then
    if [ -f "$d/always" ]; then cp "$d/script" "$d/ran"; else mv "$d/script" "$d/ran"; fi
    sh "$d/ran" >&2 || exit 1
    break
  fi
done
case "$1 $*" in "git "*" restore "*) [ -f "$d/no-restore" ] && { echo "restore: simulated failure" >&2; exit 1; } ;; esac
exec dstask "$@"
"#;

impl Sandbox {
    #[track_caller]
    pub fn with_dstask_between(self) -> Sandbox {
        let dir = self.real().join("dstask-between");
        fs::create_dir_all(&dir).set_up("the wrapper's directory");
        let wrapper = dir.join("dstask-between");
        fs::write(&wrapper, BETWEEN).set_up("the wrapper");
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755)).set_up("the wrapper's mode");
        }
        let program = wrapper.to_str().set_up("the wrapper's path is UTF-8").to_owned();
        self.with_env("PINAX_DSTASK", &program)
    }

    #[track_caller]
    pub fn before_the_next(&self, verb: &str, script: &str) {
        let dir = self.real().join("dstask-between");
        fs::write(dir.join("verb"), verb).set_up("the verb to wait for");
        fs::write(dir.join("script"), script).set_up("the other program's script");
    }

    #[track_caller]
    pub fn before_every(&self, verb: &str, script: &str) {
        self.before_the_next(verb, script);
        fs::write(self.real().join("dstask-between").join("always"), "").set_up("the wrapper's flag");
    }

    #[track_caller]
    pub fn killed_after_calls(&self, calls: u32) {
        self.signalled_after_calls("KILL", calls);
    }

    #[track_caller]
    pub fn signalled_after_calls(&self, signal: &str, calls: u32) {
        let dir = self.real().join("dstask-between");
        fs::write(dir.join("signal"), signal).set_up("the signal");
        fs::write(dir.join("left"), calls.to_string()).set_up("the calls left");
    }

    pub fn outlived_its_calls(&self) -> bool {
        fs::remove_file(self.real().join("dstask-between").join("left")).is_ok()
    }

    #[track_caller]
    pub fn refuse_restores(&self) {
        fs::write(self.real().join("dstask-between").join("no-restore"), "").set_up("the wrapper's flag");
    }

    #[track_caller]
    pub fn dstask(&self, args: &[&str]) -> String {
        self.runner("dstask").run(args).set_up().stdout
    }
}

impl Sandbox {
    pub fn tasks_repository(&self) -> PathBuf {
        self.real().join("dstask")
    }

    #[track_caller]
    pub fn keep_tasks(&self) {
        let repo = self.tasks_repository();
        self.runner("git").run(&["init", "-q", repo.to_str().set_up("the repository's path is UTF-8")]).set_up();
    }

    #[track_caller]
    pub fn tasks_remote(&self) -> PathBuf {
        let far = self.real().join("far-tasks.git");
        self.runner("git").run(&["init", "-q", "--bare", far.to_str().set_up("the remote's path is UTF-8")]).set_up();
        self.sends_tasks_to(&far);
        far
    }

    #[track_caller]
    pub fn sends_tasks_to(&self, far: &Path) {
        self.sends_tasks_to_the_remote_named("origin", far);
    }

    #[track_caller]
    pub fn sends_tasks_to_the_remote_named(&self, name: &str, far: &Path) {
        self.dstask(&["git", "remote", "add", name, far.to_str().set_up("the remote's path is UTF-8")]);
    }

    #[track_caller]
    pub fn refs_of(&self, repository: &Path) -> String {
        self.runner("git").cwd(repository).run(&["for-each-ref"]).set_up().stdout
    }

    #[track_caller]
    pub fn keeps_task(&self, text: &str, tags: &[&str], created: &str) -> String {
        let tags: Vec<String> = tags.iter().map(|tag| format!("+{tag}")).collect();
        let args: Vec<&str> = ["add"].into_iter().chain(tags.iter().map(String::as_str)).chain(["--", text]).collect();
        self.dstask(&args);
        let open: Vec<serde_json::Value> =
            serde_json::from_str(&self.dstask(&["show-open", "--"])).set_up("the open tasks");
        let task = open.iter().find(|task| task["summary"] == text).set_up("the task just added");
        let uuid = task["uuid"].as_str().set_up("its permanent id").to_owned();
        self.rewrite_task(&uuid, "pending", |line| {
            line.starts_with("created: ").then(|| format!("created: {created}T10:00:00Z"))
        });
        uuid
    }

    #[track_caller]
    pub fn rewrite_task(&self, uuid: &str, status: &str, line: impl Fn(&str) -> Option<String>) {
        let file = self.tasks_repository().join(status).join(format!("{uuid}.yml"));
        let text = fs::read_to_string(&file).set_up("the task's file");
        let lines: Vec<String> = text.lines().map(|was| line(was).unwrap_or_else(|| was.to_owned())).collect();
        fs::write(&file, lines.join("\n") + "\n").set_up("the task's file");
        self.dstask(&["git", "commit", "-qam", "another program"]);
    }

    #[track_caller]
    pub fn kept_task(&self, uuid: &str) -> serde_json::Value {
        let held = ["show-open", "show-resolved"].map(|verb| {
            let tasks: Vec<serde_json::Value> = serde_json::from_str(&self.dstask(&[verb, "--"])).set_up("the tasks");
            tasks
        });
        let task = held.into_iter().flatten().find(|task| task["uuid"] == uuid);
        task.set_up("the task among those the program holds")
    }
}
