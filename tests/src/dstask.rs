//! A stand-in for dstask (brain's `tests/fake_dstask.py`), for tests that must not depend on dstask: a shell script
//! the sandbox installs and names in PINAX_DSTASK (`Sandbox::with_dstask`) or puts on PATH (`Sandbox::with_dstask_on_path`). It appends each call's arguments, one line
//! each, to a log (`Sandbox::dstask_calls`), and answers as its mode says (`Sandbox::dstask_mode`): `json` (the
//! default) prints the tasks `Sandbox::tasks` wrote, `exit1` fails with `dstask: simulated failure` on stderr,
//! `badjson` prints something that is not JSON, `timeout` sleeps far past any timeout pinax allows, and
//! `context-empty` behaves as a dstask with a context active: `[]` unless its arguments carry `--`, which bypasses it.
//! Asked `show-resolved`, a mode that lists tasks prints the resolved ones (`Sandbox::resolved`) in place of the open
//! ones.

use std::fs;
use std::path::PathBuf;

use crate::{Sandbox, SetUp};

/// The stub: its mode, its tasks and its log sit beside it, so one script serves every mode.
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

/// One open dstask task as `dstask show-open --` prints it (brain's `task` in tests/workload.py): its uuid, its id,
/// its tags and its project, pending, created on 2026-12-04, with no due date.
pub fn task(uuid: &str, id: u32, tags: &[&str], project: &str) -> serde_json::Value {
    serde_json::json!({
        "uuid": uuid, "id": id, "status": "pending", "summary": "a task", "notes": "",
        "tags": tags, "project": project, "priority": "P2",
        "created": "2026-12-04T10:00:00+01:00", "resolved": "0001-01-01T00:00:00Z",
        "due": "0001-01-01T00:00:00Z",
    })
}

impl Sandbox {
    /// The directory the stub sits in, with its mode, tasks and log.
    fn dstask_dir(&self) -> PathBuf {
        self.real().join("dstask-stub")
    }

    /// The same sandbox, with the stub installed (in `json` mode, holding no task) and named in PINAX_DSTASK.
    #[track_caller]
    pub fn with_dstask(self) -> Sandbox {
        let stub = self.install_dstask();
        let program = stub.to_str().set_up("the stub's path is UTF-8").to_owned();
        self.with_env("PINAX_DSTASK", &program)
    }

    /// The same sandbox, with the stub installed (in `json` mode, holding no task) as `dstask` on PATH, ahead of the
    /// caller's PATH, and PINAX_DSTASK unset.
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

    /// Installs the stub, in `json` mode and holding no task; its path.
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

    /// The stub's tasks, as it prints them: `json`, any JSON (a list of tasks, or not).
    #[track_caller]
    pub fn tasks(&self, json: &serde_json::Value) {
        fs::write(self.dstask_dir().join("tasks.json"), json.to_string()).set_up("the dstask stub's tasks");
    }

    /// The stub's resolved tasks, as `dstask show-resolved --` prints them: any JSON, as `tasks`.
    #[track_caller]
    pub fn resolved(&self, json: &serde_json::Value) {
        fs::write(self.dstask_dir().join("resolved.json"), json.to_string()).set_up("the dstask stub's resolved tasks");
    }

    /// How the stub answers from now on: `json`, `exit1`, `badjson`, `timeout` or `context-empty`.
    #[track_caller]
    pub fn dstask_mode(&self, mode: &str) {
        fs::write(self.dstask_dir().join("mode"), mode).set_up("the dstask stub's mode");
    }

    /// The stub's calls so far, each its arguments joined by spaces; none when it never ran.
    pub fn dstask_calls(&self) -> Vec<String> {
        fs::read_to_string(self.dstask_dir().join("argv"))
            .map(|log| log.lines().map(str::to_owned).collect())
            .unwrap_or_default()
    }
}
