//! Running git on the store (brain.py `_git_store`, `GIT_COMMIT_VERBS`, `_run` 404–405 and 580–581).

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use pinax_exec::run::{Command, Failure, RunOutcome};
use pinax_exec::tool::Tool;

use crate::repo::{COMMIT_VERBS, FIXED_CLOCK_COMMITS};

// brain's `_git_verb`.
const VALUED_OPTIONS: [&str; 6] = ["-C", "-c", "--git-dir", "--work-tree", "--namespace", "--exec-path"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Refused(pub(crate) String);

#[derive(Clone, Debug)]
pub(crate) struct Git {
    tool: Tool,
    store: PathBuf,
    local_vars: OnceLock<Vec<OsString>>,
    fixed_clock: Option<String>,
}

impl Git {
    pub(crate) fn new(tool: Tool, store: PathBuf) -> Git {
        Git { tool, store, local_vars: OnceLock::new(), fixed_clock: None }
    }

    pub(crate) fn with_fixed_clock(mut self, refusal: Option<String>) -> Git {
        self.fixed_clock = refusal;
        self
    }

    pub(crate) fn fixed_clock_commits(&self) -> bool {
        // `--local`: the store's own config, never a global one.
        let out = self.run(["config", "--local", "--type=bool", "--get", FIXED_CLOCK_COMMITS]);
        out.ok().is_some_and(|value| value.trim_ascii() == b"true")
    }

    // brain's `GIT_COMMIT_VERBS`: every git verb that records a commit passes here, so none slips past the fixed clock.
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

    pub(crate) fn run<I, S>(&self, args: I) -> RunOutcome
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.run_for(args, None)
    }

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

    pub(crate) fn run_with_input(&self, args: &[&str], input: Vec<u8>) -> RunOutcome {
        match self.command(args) {
            Ok(command) => command.stdin(input).run(),
            Err(Refused(detail)) => {
                RunOutcome::Unavailable(Failure { detail, exit: None, stdout: Vec::new(), stderr: String::new() })
            }
        }
    }

    // `--no-replace-objects`: the objects as the repository holds them, which is what a push sends; a replace ref would
    // hide a plaintext commit or blob from every read. The caller's GIT_DIR, GIT_WORK_TREE, GIT_INDEX_FILE and the like
    // would win over `-C`, so they are removed (the list is git's own: `rev-parse --local-env-vars`).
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

    pub(crate) fn local_vars(&self) -> &[OsString] {
        self.local_vars.get_or_init(|| {
            let out = Command::new(self.tool.program()).args(["rev-parse", "--local-env-vars"]).run().ok();
            out.map(|bytes| parse_lines(&bytes)).unwrap_or_default()
        })
    }
}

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
