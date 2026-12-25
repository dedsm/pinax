use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::{Sandbox, SetUp};

const UNTRACED: (&str, &str) = ("GIT_TRACE2_EVENT", "0");

fn argv(event: &Value) -> Vec<&str> {
    event["argv"].as_array().into_iter().flatten().filter_map(Value::as_str).collect()
}

fn is_git(program: &str) -> bool {
    Path::new(program).file_name().is_some_and(|name| name == "git")
}

fn started(event: &Value) -> Option<String> {
    let argv = argv(event);
    match event["event"].as_str()? {
        "start" => Some(argv.join(" ")),
        "child_start" if !argv.first().is_some_and(|program| is_git(program)) => Some(argv.join(" ")),
        _ => None,
    }
}

impl Sandbox {
    fn traces(&self) -> PathBuf {
        self.real().join("trace2")
    }

    #[track_caller]
    pub fn counting_programs(self) -> Sandbox {
        self.counting_crypt_runs()
    }

    #[track_caller]
    pub fn programs_started(&self) -> Vec<String> {
        assert!(self.traces().is_dir(), "the sandbox counts no program: make it with counting_programs");
        let mut said = Vec::new();
        for entry in fs::read_dir(self.traces()).set_up("the trace's directory") {
            let path = entry.set_up("a trace file").path();
            let text = fs::read_to_string(&path).set_up("a trace file");
            let events = text.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok());
            said.extend(events.filter_map(|event| started(&event)));
            fs::remove_file(&path).set_up("a trace file, read");
        }
        let tasks = self.dstask_calls();
        said.extend(tasks.into_iter().map(|call| format!("dstask {call}")));
        self.forget_dstask_calls();
        said
    }

    #[track_caller]
    pub fn commit_uncounted(&self, message: &str) {
        self.age_every_file();
        self.git_env(&[UNTRACED], &["add", "-A"]).set_up();
        let past = ["-c", "maintenance.auto=false", "-c", "core.hooksPath=/dev/null", "commit", "-q", "-m", message];
        self.git_env(&[UNTRACED], &past).set_up();
    }

    #[track_caller]
    pub fn age_every_file(&self) {
        for entry in walkdir::WalkDir::new(self.store()).into_iter().filter_entry(|at| at.file_name() != ".git") {
            let entry = entry.set_up("the store's files");
            if entry.file_type().is_file() {
                self.age(entry.path());
            }
        }
    }

    #[track_caller]
    pub fn age_file(&self, rel: &str) {
        self.age(&self.store().join(rel));
    }

    #[track_caller]
    fn age(&self, path: &Path) {
        let file = fs::File::options().write(true).open(path).set_up("a file of the store");
        let modified = file.metadata().and_then(|held| held.modified()).set_up("when it was written");
        file.set_modified(modified - std::time::Duration::from_secs(10)).set_up("an older file");
    }
}
