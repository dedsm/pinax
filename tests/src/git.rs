//! git repositories in the sandbox: the store made one, and its changes committed, with the sandbox's identity and
//! configuration (`gitconfig` under its root).

use std::fs;
use std::path::Path;

use crate::{Run, Sandbox};

impl Sandbox {
    /// `git <args>` from `cwd`, with the sandbox's environment.
    pub fn git_in(&self, cwd: &Path, args: &[&str]) -> Run {
        let out = self.command(Path::new("git"), cwd).args(args).output().expect("git runs");
        Run::from(out)
    }

    /// Makes `dir` (and its parents) a new git repository on `main`.
    #[track_caller]
    pub fn git_init_at(&self, dir: &Path) {
        fs::create_dir_all(dir).unwrap_or_else(|e| panic!("making {}: {e}", dir.display()));
        self.git_in(dir, &["init", "-q"]).ok();
    }

    /// Makes the store's path a new git repository.
    #[track_caller]
    pub fn git_init(&self) {
        self.git_init_at(&self.store());
    }

    /// Stages every change in the repository at `dir` and commits it with `message`.
    #[track_caller]
    pub fn commit_all_at(&self, dir: &Path, message: &str) {
        self.git_in(dir, &["add", "-A"]).ok();
        self.git_in(dir, &["commit", "-q", "-m", message]).ok();
    }

    /// Stages every change in the store and commits it with `message`.
    #[track_caller]
    pub fn commit_all(&self, message: &str) {
        self.commit_all_at(&self.store(), message);
    }

    /// Writes `text` at `rel` under the store and stages it.
    #[track_caller]
    pub fn stage(&self, rel: &str, text: &str) {
        self.write(rel, text);
        self.git(&["add", "--", rel]).ok();
    }

    /// Writes and stages each of `files` (a path under the store and its text) as another session would: staged
    /// paths a commit given other paths does not own.
    #[track_caller]
    pub fn stage_foreign(&self, files: &[(&str, &str)]) {
        for (rel, text) in files {
            self.stage(rel, text);
        }
    }
}
