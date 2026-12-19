//! Running git on the store: the one place git runs (brain.py's `_git_store`). Every invocation is
//! `git --literal-pathspecs --no-replace-objects -C <store> …` (the objects as the repository holds them, which is what
//! a push sends: a replace ref would otherwise hide a plaintext commit or blob from every read, the gate's included;
//! brain followed them), through the process toolkit, without the variables that would point git at
//! another repository: a hook, or a caller inside another repository's git, passes GIT_DIR, GIT_WORK_TREE,
//! GIT_INDEX_FILE and the like down, and they would win over `-C`. Which variables those are is git's own answer
//! (`git rev-parse --local-env-vars`, the list git itself clears when it runs a command in another repository), asked
//! once per run; the person's configuration (GIT_CONFIG_GLOBAL and the like) is kept.
//!
//! It is also where every git verb that records a commit passes (brain.py's `GIT_COMMIT_VERBS`, refused in `_run`,
//! 404–405 and 580–581): while the fixed clock is in force and the store has not opted in to fixed-clock commits
//! (`pinax.fixedClockCommits`, in its own config), such a verb is refused before git is started, so no later verb
//! can slip past.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use pinax_exec::run::{Command, Failure, RunOutcome};
use pinax_exec::tool::Tool;

use crate::repo::{COMMIT_VERBS, FIXED_CLOCK_COMMITS};

/// The options of git itself that take a value as the next argument, which is no verb (brain's `_git_verb`).
const VALUED_OPTIONS: [&str; 6] = ["-C", "-c", "--git-dir", "--work-tree", "--namespace", "--exec-path"];

/// A commit verb refused under the fixed clock: the refusal's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Refused(pub(crate) String);

/// git, found as its tool says, aimed at one store.
#[derive(Clone, Debug)]
pub(crate) struct Git {
    tool: Tool,
    store: PathBuf,
    local_vars: OnceLock<Vec<OsString>>,
    /// While the fixed clock is in force, the text a commit verb is refused with unless the store opts in.
    fixed_clock: Option<String>,
}

impl Git {
    pub(crate) fn new(tool: Tool, store: PathBuf) -> Git {
        Git { tool, store, local_vars: OnceLock::new(), fixed_clock: None }
    }

    /// The same git, refusing every commit verb with `refusal` (the fixed clock is in force) unless the store opts in.
    pub(crate) fn with_fixed_clock(mut self, refusal: Option<String>) -> Git {
        self.fixed_clock = refusal;
        self
    }

    /// Whether the store opts in to commits under the fixed clock (`git config pinax.fixedClockCommits true`, in its
    /// own config, never a global one).
    pub(crate) fn fixed_clock_commits(&self) -> bool {
        let out = self.run(["config", "--local", "--type=bool", "--get", FIXED_CLOCK_COMMITS]);
        out.ok().is_some_and(|value| value.trim_ascii() == b"true")
    }

    /// The refusal `args` get: a commit verb, while the fixed clock is in force and the store has not opted in.
    fn refusal(&self, args: &[OsString]) -> Option<Refused> {
        let text = self.fixed_clock.as_ref()?;
        let verb = verb(args)?;
        (COMMIT_VERBS.contains(&verb) && !self.fixed_clock_commits()).then(|| Refused(text.clone()))
    }

    pub(crate) fn tool(&self) -> &Tool {
        &self.tool
    }

    pub(crate) fn store(&self) -> &Path {
        &self.store
    }

    /// `git --literal-pathspecs -C <store> <args>`, run to its end; a refused commit verb is unavailable, its
    /// refusal the detail, and git never started.
    pub(crate) fn run<I, S>(&self, args: I) -> RunOutcome
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.run_for(args, None)
    }

    /// As `run`, git killed once `limit` (none: no limit) has passed: `RunOutcome::TimedOut`.
    pub(crate) fn run_for<I, S>(&self, args: I, limit: Option<Duration>) -> RunOutcome
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        match self.command(args) {
            Ok(command) => match limit {
                Some(limit) => command.timeout(limit).run(),
                None => command.run(),
            },
            Err(Refused(detail)) => {
                RunOutcome::Unavailable(Failure { detail, exit: None, stdout: Vec::new(), stderr: String::new() })
            }
        }
    }

    /// As `run`, with `input` on git's stdin.
    pub(crate) fn run_with_input(&self, args: &[&str], input: Vec<u8>) -> RunOutcome {
        match self.command(args) {
            Ok(command) => command.stdin(input).run(),
            Err(Refused(detail)) => {
                RunOutcome::Unavailable(Failure { detail, exit: None, stdout: Vec::new(), stderr: String::new() })
            }
        }
    }

    /// `git --literal-pathspecs --no-replace-objects -C <store> <args>`, ready to run: without the caller's repository
    /// variables; a commit verb the fixed clock refuses is no command.
    pub(crate) fn command<I, S>(&self, args: I) -> Result<Command, Refused>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let args: Vec<OsString> = args.into_iter().map(|a| a.as_ref().to_owned()).collect();
        if let Some(refused) = self.refusal(&args) {
            return Err(refused);
        }
        Ok(Command::new(self.tool.program())
            .args([
                OsStr::new("--literal-pathspecs"),
                OsStr::new("--no-replace-objects"),
                OsStr::new("-C"),
                self.store.as_os_str(),
            ])
            .args(args)
            .env_remove(self.local_vars()))
    }

    /// The variables git reads to find a repository, which an invocation aimed at the store must not inherit.
    /// None when git does not run: then nothing it would have read matters.
    pub(crate) fn local_vars(&self) -> &[OsString] {
        self.local_vars.get_or_init(|| {
            let out = Command::new(self.tool.program()).args(["rev-parse", "--local-env-vars"]).run().ok();
            out.map(|bytes| parse_lines(&bytes)).unwrap_or_default()
        })
    }
}

/// The verb of git's arguments `args` (`-C d -c k=v commit …` → `commit`): the first that is no option or an
/// option's value; none when there is none, or it is not text.
fn verb(args: &[OsString]) -> Option<&str> {
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let arg = arg.to_str()?;
        if VALUED_OPTIONS.contains(&arg) {
            args.next();
        } else if !arg.starts_with('-') {
            return Some(arg);
        }
    }
    None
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

    #[test]
    fn the_verb_is_the_first_word_no_option_takes() {
        let words = |w: &[&str]| w.iter().map(OsString::from).collect::<Vec<_>>();
        assert_eq!(verb(&words(&["-C", "d", "-c", "k=v", "commit", "-m", "x"])), Some("commit"));
        assert_eq!(verb(&words(&["--no-pager", "rebase"])), Some("rebase"));
        assert_eq!(verb(&words(&["-C", "commit", "status"])), Some("status"), "an option's value is no verb");
        assert_eq!(verb(&words(&["--version"])), None);
    }
}
