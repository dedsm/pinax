//! Running git on the store: the one place git runs (brain.py's `_git_store`). Every invocation is
//! `git --literal-pathspecs -C <store> …`, through the process toolkit, without the variables that would point git at
//! another repository: a hook, or a caller inside another repository's git, passes GIT_DIR, GIT_WORK_TREE,
//! GIT_INDEX_FILE and the like down, and they would win over `-C`. Which variables those are is git's own answer
//! (`git rev-parse --local-env-vars`, the list git itself clears when it runs a command in another repository), asked
//! once per run; the person's configuration (GIT_CONFIG_GLOBAL and the like) is kept.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use pinax_exec::run::{Command, RunOutcome};
use pinax_exec::tool::Tool;

/// git, found as its tool says, aimed at one store.
#[derive(Debug)]
pub(crate) struct Git {
    tool: Tool,
    store: PathBuf,
    local_vars: OnceLock<Vec<OsString>>,
}

impl Git {
    pub(crate) fn new(tool: Tool, store: PathBuf) -> Git {
        Git { tool, store, local_vars: OnceLock::new() }
    }

    pub(crate) fn tool(&self) -> &Tool {
        &self.tool
    }

    pub(crate) fn store(&self) -> &Path {
        &self.store
    }

    /// `git --literal-pathspecs -C <store> <args>`, run to its end.
    pub(crate) fn run<I, S>(&self, args: I) -> RunOutcome
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.command(args).run()
    }

    /// `git --literal-pathspecs -C <store> <args>`, ready to run: without the caller's repository variables.
    pub(crate) fn command<I, S>(&self, args: I) -> Command
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        Command::new(self.tool.program())
            .args([OsStr::new("--literal-pathspecs"), OsStr::new("-C"), self.store.as_os_str()])
            .args(args)
            .env_remove(self.local_vars())
    }

    /// The variables git reads to find a repository, which an invocation aimed at the store must not inherit.
    /// None when git does not run: then nothing it would have read matters.
    fn local_vars(&self) -> &[OsString] {
        self.local_vars.get_or_init(|| {
            let out = Command::new(self.tool.program()).args(["rev-parse", "--local-env-vars"]).run().ok();
            out.map(|bytes| parse_lines(&bytes)).unwrap_or_default()
        })
    }
}

/// The non-empty lines of git's output, each a variable's name.
fn parse_lines(bytes: &[u8]) -> Vec<OsString> {
    String::from_utf8_lossy(bytes).lines().map(str::trim).filter(|l| !l.is_empty()).map(OsString::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_variables_are_git_s_own_list() {
        assert_eq!(parse_lines(b"GIT_DIR\nGIT_WORK_TREE\n\n"), vec![OsString::from("GIT_DIR"), "GIT_WORK_TREE".into()]);
        let git = Git::new(Tool::find("git", "PINAX_GIT", None, None), PathBuf::from("/"));
        let vars = git.local_vars();
        for var in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
            assert!(vars.iter().any(|v| v == var), "{var} in {vars:?}");
        }
        assert!(!vars.iter().any(|v| v == "GIT_CONFIG_GLOBAL"), "the person's configuration stays");
    }
}
