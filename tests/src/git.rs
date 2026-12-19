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

    /// `git <args>` in the store, with `env` set beside the sandbox's environment.
    pub fn git_env(&self, env: &[(&str, &str)], args: &[&str]) -> Run {
        let mut c = self.command(Path::new("git"), &self.store());
        for (k, v) in env {
            c.env(k, v);
        }
        Run::from(c.args(args).output().expect("git runs"))
    }

    /// `git <args>` in the store, authored and committed at noon UTC on `date` (YYYY-MM-DD; GIT_AUTHOR_DATE and
    /// GIT_COMMITTER_DATE), no hook run: a merge or a commit of a history whose dates the test chooses.
    pub fn git_on(&self, date: &str, args: &[&str]) -> Run {
        let at = format!("{date}T12:00:00+00:00");
        let argv: Vec<&str> = ["-c", "core.hooksPath=/dev/null"].into_iter().chain(args.iter().copied()).collect();
        self.git_env(&[("GIT_AUTHOR_DATE", &at), ("GIT_COMMITTER_DATE", &at)], &argv)
    }

    /// Stages every change in the store and commits it with `message` on `date` (`git_on`), an empty commit
    /// allowed; the commit's id.
    #[track_caller]
    pub fn commit_on(&self, date: &str, message: &str) -> String {
        self.git(&["add", "-A"]).ok();
        self.git_on(date, &["commit", "-q", "--allow-empty", "-m", message]).ok();
        self.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned()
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
