use std::fs;
use std::path::PathBuf;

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
}

const BETWEEN: &str = r#"#!/bin/sh
d=$(dirname "$0")
for arg in "$@"; do
  if [ "$arg" = "$(cat "$d/verb" 2>/dev/null)" ] && [ -f "$d/script" ]; then
    mv "$d/script" "$d/ran"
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
    pub fn refuse_restores(&self) {
        fs::write(self.real().join("dstask-between").join("no-restore"), "").set_up("the wrapper's flag");
    }

    #[track_caller]
    pub fn dstask(&self, args: &[&str]) -> String {
        self.runner("dstask").run(args).set_up().stdout
    }
}
