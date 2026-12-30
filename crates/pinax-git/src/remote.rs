use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use pinax_commits::ports::{Remote, RemoteError};
use pinax_exec::run::RunOutcome;

use crate::cmd::Refused;
use crate::index::why;
use crate::listing::names;
use crate::repo::{Repo, config_records};

pub(crate) const ORIGIN: &str = "origin";

impl Repo {
    pub fn with_remote_env(mut self, vars: Vec<(OsString, OsString)>) -> Repo {
        self.remote_env = vars;
        self
    }

    pub(crate) fn remote_output<I, S>(&self, args: I) -> Result<Vec<u8>, String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let command = self.git.command(args).map_err(|refused| refused.0)?;
        match self.remote_env.iter().fold(command, |c, (key, value)| c.env(key, value)).run() {
            RunOutcome::Ok(out) => Ok(out.stdout),
            out => Err(why(&out)),
        }
    }

    fn remote_run<I, S>(&self, args: I) -> Result<(), RemoteError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        match self.git.command(args) {
            Ok(command) => {
                let command = self.remote_env.iter().fold(command, |c, (key, value)| c.env(key, value));
                outcome(command.run())
            }
            Err(Refused(detail)) => Err(RemoteError { stderr: String::new(), detail }),
        }
    }
}

fn outcome(out: RunOutcome) -> Result<(), RemoteError> {
    match out {
        RunOutcome::Ok(_) => Ok(()),
        RunOutcome::Unavailable(f) => Err(RemoteError { stderr: f.stderr, detail: f.detail }),
        RunOutcome::TimedOut { detail } => Err(RemoteError { stderr: String::new(), detail }),
    }
}

impl Remote for Repo {
    fn has_origin(&self) -> bool {
        let RunOutcome::Ok(out) = self.config_read() else { return false };
        config_records(&out.stdout).contains_key(&format!("remote.{ORIGIN}.url"))
    }

    fn branch(&self) -> Option<String> {
        if let Some(tip) = self.git_directory().ok().and_then(|dir| self.git.tip(dir)) {
            return tip.branch;
        }
        let out = self.git.run(["symbolic-ref", "--short", "HEAD"]).ok()?;
        let branch = String::from_utf8_lossy(&out).trim().to_owned();
        (!branch.is_empty()).then_some(branch)
    }

    fn push(&self, branch: &str) -> Result<(), RemoteError> {
        self.remote_run(["push", "--quiet", ORIGIN, branch])
    }

    fn is_clean(&self) -> bool {
        let quiet = |args: &[&str]| matches!(self.git.run(args), RunOutcome::Ok(_));
        quiet(&["diff", "--quiet", "--no-textconv"]) && quiet(&["diff", "--cached", "--quiet", "--no-textconv"])
    }

    fn rebase(&self, branch: &str) -> Result<(), RemoteError> {
        self.remote_run(["pull", "--rebase", "--quiet", ORIGIN, branch])
    }

    fn conflicted(&self) -> Vec<String> {
        let Some(out) = self.git.run(["diff", "--name-only", "-z", "--diff-filter=U"]).ok() else {
            return Vec::new();
        };
        names(&out).collect()
    }

    fn abort(&self) {
        let _ = self.remote_run(["rebase", "--abort"]);
    }

    fn fetch(&self, branch: &str, limit: Duration) {
        if let Ok(command) = self.git.command(["fetch", "--quiet", ORIGIN, branch]) {
            let _ = self.remote_env.iter().fold(command, |c, (key, value)| c.env(key, value)).timeout(limit).run();
        }
    }

    fn counts(&self, branch: &str) -> Option<(u64, u64)> {
        let range = format!("HEAD...{ORIGIN}/{branch}");
        let out = self.git.run(["rev-list", "--left-right", "--count", range.as_str(), "--"]).ok()?;
        let text = String::from_utf8_lossy(&out);
        let (ahead, behind) = text.trim().split_once('\t')?;
        Some((ahead.parse().ok()?, behind.parse().ok()?))
    }

    fn fetched(&self) -> Option<i64> {
        let named = self.layout(None).ok()?.fetch_head.trim_end_matches('\r').to_owned();
        let path = self.git.store().join(Path::new(&named));
        let modified = std::fs::metadata(path).ok()?.modified().ok()?;
        let seconds = match modified.duration_since(UNIX_EPOCH) {
            Ok(after) => i64::try_from(after.as_secs()).ok()?,
            Err(before) => -i64::try_from(before.duration().as_secs()).ok()?,
        };
        Some(seconds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::tests::{git, repo};

    #[test]
    fn a_branch_with_no_origin_and_a_detached_head() {
        let (dir, repo) = repo(&[("a.md", "a\n")]);
        assert!(!repo.has_origin());
        assert!(repo.branch().is_some());
        assert!(repo.is_clean());
        std::fs::write(dir.path().join("a.md"), "b\n").expect("written");
        assert!(!repo.is_clean());
        git(dir.path(), &["checkout", "-q", "--detach"]);
        repo.forget();
        assert_eq!(repo.branch(), None);
    }

    #[test]
    fn with_no_origin_there_are_no_counts_and_no_fetch() {
        let (_dir, repo) = repo(&[("a.md", "a\n")]);
        assert_eq!(repo.counts("main"), None);
        assert_eq!(repo.fetched(), None);
    }
}
