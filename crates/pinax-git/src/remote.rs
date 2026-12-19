//! The store's branch and its `origin` (the Commits context's Remote; brain.py 12643–12714, `_post_commit_push`'s
//! git runs): the push, the cleanliness a rebase needs, the rebase over a moved remote, its conflicted paths and its
//! abort. The push and the rebase run with the variables the composition root gives (the Commits context's: the
//! guard that stops the hooks of the commits a rebase replays, and the ssh command that keeps a prompt from holding a
//! hook up). Nothing here forces a push.

use std::ffi::{OsStr, OsString};

use pinax_commits::ports::{Remote, RemoteError};
use pinax_exec::run::RunOutcome;

use crate::cmd::Refused;
use crate::repo::Repo;

/// The remote a store pushes to.
const ORIGIN: &str = "origin";

impl Repo {
    /// The same repository, its pushes and rebases (and their abort) run with each of `vars` set.
    pub fn with_remote_env(mut self, vars: Vec<(OsString, OsString)>) -> Repo {
        self.remote_env = vars;
        self
    }

    /// `git <args>` on the store, the remote's variables set; a commit verb the fixed clock refuses never starts, its
    /// refusal the detail.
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

/// Why a run did not exit 0: what git said, and its one-line account.
fn outcome(out: RunOutcome) -> Result<(), RemoteError> {
    match out {
        RunOutcome::Ok(_) => Ok(()),
        RunOutcome::Unavailable(f) => Err(RemoteError { stderr: f.stderr, detail: f.detail }),
        RunOutcome::TimedOut { detail } => Err(RemoteError { stderr: String::new(), detail }),
    }
}

impl Remote for Repo {
    fn has_origin(&self) -> bool {
        matches!(self.git.run(["remote", "get-url", ORIGIN]), RunOutcome::Ok(_))
    }

    fn branch(&self) -> Option<String> {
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
        out.split(|b| *b == 0).filter(|p| !p.is_empty()).map(|p| String::from_utf8_lossy(p).into_owned()).collect()
    }

    fn abort(&self) {
        // Nothing to abort is no failure: the store is as it was committed either way.
        let _ = self.remote_run(["rebase", "--abort"]);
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
        assert_eq!(repo.branch(), None);
    }
}
