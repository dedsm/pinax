//! Running git on the store (brain.py `_git_store`, `GIT_COMMIT_VERBS`, `_run` 404–405 and 580–581), each question
//! asked once a run while nothing pinax did could change its answer.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

use pinax_exec::run::{Command, Failure, Output, RunOutcome};
use pinax_exec::tool::Tool;

use crate::repo::{COMMIT_VERBS, FIXED_CLOCK_COMMITS};

// brain's `_git_verb`.
const VALUED_OPTIONS: [&str; 6] = ["-C", "-c", "--git-dir", "--work-tree", "--namespace", "--exec-path"];

// The options of `ls-files` that read the index alone; any other (`--others`, `--ignored`, `--modified`…) reads the
// working tree.
const INDEX_ONLY: [&str; 6] = ["-s", "--stage", "-z", "-c", "--cached", "--error-unmatch"];

const CONFIG_READS: [&str; 5] = ["--get", "--get-all", "--get-regexp", "-l", "--list"];

// The verbs that change nothing a kept answer rests on: they read the working tree, or write objects alone, which no
// answer about an existing object, ref or entry moves.
const PASSING_VERBS: [&str; 13] = [
    "status",
    "diff-files",
    "diff-index",
    "diff",
    "ls-files",
    "hash-object",
    "write-tree",
    "check-attr",
    "check-ignore",
    "rev-list",
    "log",
    "merge-base",
    "for-each-ref",
];

// Where the repository keeps what pinax reads beside the store's files, and the commit HEAD names, asked as one
// question: git answers a line each, in this order, HEAD's last; with no HEAD it says the rest and exits 1. The paths
// `--git-path` names are relative to the store, where git runs, unless absolute.
pub(crate) const LAYOUT: [&str; 17] = [
    "--no-optional-locks",
    "rev-parse",
    "--absolute-git-dir",
    "--is-shallow-repository",
    "--git-path",
    "hooks",
    "--git-path",
    "info/attributes",
    "--git-path",
    "info/exclude",
    "--git-path",
    "FETCH_HEAD",
    "--path-format=absolute",
    "--git-common-dir",
    "--verify",
    "-q",
    "HEAD^{commit}",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Refused(pub(crate) String);

// The index a question reads (a hook's GIT_INDEX_FILE, or none for the repository's own) and its words.
type Question = (Option<PathBuf>, Vec<OsString>);

// The answers are forgotten by any of git's writes, and everything by every run of git-crypt or a wait for another
// command's unlock, so an answer is never older than the last change pinax made or waited for. A blob's bytes and a
// staged page's text (by its blob and path) are kept beside them: the blob's, no write of git's changes them, and a
// page read twice in a run is read from git once.
#[derive(Default)]
pub(crate) struct Answers {
    // The repository's setup (its configuration, where it keeps things) and refs, which staging leaves as they were.
    setup: HashMap<Question, RunOutcome>,
    asked: HashMap<Question, RunOutcome>,
    pub(crate) blobs: HashMap<String, Vec<u8>>,
    // By blob and path: what the blob decrypts to there, and what the staged read gave (its working file when that
    // is the blob's, else the blob decrypted), kept apart since a working file may differ in its line endings.
    pub(crate) decrypted: HashMap<(String, String), Vec<u8>>,
    pub(crate) staged: HashMap<(String, String), Vec<u8>>,
}

// What it holds is counted, never shown: a page's decrypted text must not reach a log or a panic's message.
impl std::fmt::Debug for Answers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Answers")
            .field("setup", &self.setup.len())
            .field("asked", &self.asked.len())
            .field("blobs", &self.blobs.len())
            .field("decrypted", &self.decrypted.len())
            .field("staged", &self.staged.len())
            .finish()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Bearing {
    // A question of the repository's setup (its configuration, where it keeps things) or of its refs: kept, and
    // forgotten by a write that may change them, which staging never does.
    Setup,
    // A question of the index or of objects: kept, and forgotten by any write of git's.
    Kept,
    // Never kept, and it changes nothing kept: pinax's own writes move what it reads (the working tree).
    Passes,
    // It changes the index and the working tree, never the setup (`add`, `update-index`…): every answer but the setup's
    // is forgotten before it runs and again after.
    Stages,
    // It may change anything: every answer is forgotten before it runs and again after.
    Writes,
}

const STAGING_VERBS: [&str; 5] = ["add", "update-index", "rm", "mv", "checkout-index"];

// `rev-parse` reads the setup, refs and objects, none of which staging moves, unless it names an index entry
// (`:path`, `:0:path`).
fn of_setup(rest: &[OsString]) -> bool {
    !rest.iter().any(|word| word.to_str().is_none_or(|w| w.starts_with(':')))
}

fn bearing(args: &[OsString]) -> Bearing {
    let Some((verb, rest)) = split_verb(args) else { return Bearing::Passes };
    let has = |words: &[&str]| rest.iter().any(|w| words.iter().any(|x| w == x));
    let options = || rest.iter().take_while(|w| *w != "--").filter(|w| w.to_str().is_some_and(|w| w.starts_with('-')));
    match verb {
        "rev-parse" if of_setup(rest) => Bearing::Setup,
        "config" if has(&CONFIG_READS) => Bearing::Setup,
        "remote" if rest.is_empty() || has(&["get-url", "-v"]) => Bearing::Setup,
        "rev-parse" | "ls-tree" | "cat-file" => Bearing::Kept,
        "ls-files" if options().all(|w| INDEX_ONLY.iter().any(|x| w == x)) => Bearing::Kept,
        "diff" if has(&["--cached", "--staged"]) && !has(&["--no-index"]) => Bearing::Kept,
        _ if PASSING_VERBS.contains(&verb) => Bearing::Passes,
        _ if STAGING_VERBS.contains(&verb) => Bearing::Stages,
        _ => Bearing::Writes,
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Git {
    tool: Tool,
    store: PathBuf,
    local_vars: OnceLock<Vec<OsString>>,
    fixed_clock: Option<String>,
    // Shared by every copy: a staging step's fresh view of the index asks through the same answers.
    answers: Arc<Mutex<Answers>>,
}

pub(crate) struct Prepared<'g> {
    git: &'g Git,
    command: Command,
    question: Question,
    bearing: Bearing,
    input: bool,
}

impl Prepared<'_> {
    pub(crate) fn index(mut self, index: &Path) -> Self {
        self.command = self.command.env("GIT_INDEX_FILE", index);
        self.question.0 = Some(index.to_path_buf());
        self
    }

    pub(crate) fn env(mut self, key: impl Into<OsString>, value: impl Into<OsString>) -> Self {
        self.command = self.command.env(key, value);
        self
    }

    // What git reads on stdin is no part of the question: a run given any is never kept.
    pub(crate) fn stdin(mut self, input: impl Into<Vec<u8>>) -> Self {
        self.command = self.command.stdin(input);
        self.input = true;
        self
    }

    pub(crate) fn timeout(mut self, limit: Duration) -> Self {
        self.command = self.command.timeout(limit);
        self
    }

    pub(crate) fn run(self) -> RunOutcome {
        let setup = self.bearing == Bearing::Setup;
        let kept = (setup || self.bearing == Bearing::Kept) && !self.input;
        if kept {
            let answers = self.git.answers();
            let held = if setup { &answers.setup } else { &answers.asked };
            if let Some(answer) = held.get(&self.question) {
                return answer.clone();
            }
        }
        self.git.changed(self.bearing);
        let out = self.command.run();
        self.git.changed(self.bearing);
        if kept && !matches!(out, RunOutcome::TimedOut { .. }) {
            // A run cut short says nothing of the answer: the next asks again.
            let mut answers = self.git.answers();
            let held = if setup { &mut answers.setup } else { &mut answers.asked };
            held.insert(self.question, out.clone());
        }
        out
    }
}

impl Git {
    pub(crate) fn new(tool: Tool, store: PathBuf) -> Git {
        Git { tool, store, local_vars: OnceLock::new(), fixed_clock: None, answers: Arc::default() }
    }

    pub(crate) fn with_fixed_clock(mut self, refusal: Option<String>) -> Git {
        self.fixed_clock = refusal;
        self
    }

    pub(crate) fn answers(&self) -> MutexGuard<'_, Answers> {
        // Each entry goes in whole, so a worker that panicked holding the lock left nothing half written.
        self.answers.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn changed(&self, bearing: Bearing) {
        let mut answers = self.answers();
        match bearing {
            Bearing::Writes => {
                answers.setup.clear();
                answers.asked.clear();
            }
            Bearing::Stages => answers.asked.clear(),
            Bearing::Setup | Bearing::Kept | Bearing::Passes => {}
        }
    }

    pub(crate) fn forget(&self) {
        *self.answers() = Answers::default();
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
    pub(crate) fn command<I, S>(&self, args: I) -> Result<Prepared<'_>, Refused>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let args: Vec<OsString> = args.into_iter().map(|a| a.as_ref().to_owned()).collect();
        if let Some(refused) = self.refusal(&args) {
            return Err(refused);
        }
        let command = self.on_store().args(&args).env_remove(self.local_vars());
        Ok(Prepared { git: self, command, bearing: bearing(&args), question: (None, args), input: false })
    }

    fn on_store(&self) -> Command {
        Command::new(self.tool.program()).args([
            OsStr::new("--literal-pathspecs"),
            OsStr::new("--no-replace-objects"),
            OsStr::new("-C"),
            self.store.as_os_str(),
        ])
    }

    pub(crate) fn local_vars(&self) -> &[OsString] {
        self.local_vars.get_or_init(|| self.ask_local_vars())
    }

    // git's list is asked with the store's layout, in one run: when none of the variables it names is set here,
    // removing them changes nothing, so the layout git gave is the one a run without them gets, and is kept. Outside a
    // repository the layout fails, and the list is asked alone.
    fn ask_local_vars(&self) -> Vec<OsString> {
        let words = [&LAYOUT[..2], &["--local-env-vars"], &LAYOUT[2..]].concat();
        let together = self.on_store().args(words).run();
        let said = match &together {
            RunOutcome::Ok(out) => Some(&out.stdout),
            RunOutcome::Unavailable(failure) if failure.exit == Some(1) => Some(&failure.stdout),
            _ => None,
        };
        if let Some(said) = said {
            let lines: Vec<&[u8]> = said.split_inclusive(|b| *b == b'\n').collect();
            let named = lines.iter().take_while(|l| is_variable(l.trim_ascii_end())).count();
            let vars = parse_lines(&lines[..named].concat());
            if !vars.iter().any(|v| std::env::var_os(v).is_some()) {
                let rest = lines[named..].concat();
                let layout = match together {
                    RunOutcome::Ok(out) => RunOutcome::Ok(Output { stdout: rest, ..out }),
                    RunOutcome::Unavailable(failure) => RunOutcome::Unavailable(Failure { stdout: rest, ..failure }),
                    timed_out => timed_out,
                };
                let question = (None, LAYOUT.iter().map(OsString::from).collect());
                self.answers().setup.insert(question, layout);
            }
            return vars;
        }
        let out = Command::new(self.tool.program()).args(["rev-parse", "--local-env-vars"]).run().ok();
        out.map(|bytes| parse_lines(&bytes)).unwrap_or_default()
    }
}

fn split_verb(args: &[OsString]) -> Option<(&str, &[OsString])> {
    let mut at = 0;
    while let Some(arg) = args.get(at) {
        let word = arg.to_str()?;
        if VALUED_OPTIONS.contains(&word) {
            at += 2;
        } else if word.starts_with('-') {
            at += 1;
        } else {
            return Some((word, &args[at + 1..]));
        }
    }
    None
}

fn verb(args: &[OsString]) -> Option<&str> {
    split_verb(args).map(|(verb, _)| verb)
}

// A variable's name as git lists it (`GIT_DIR`): no path or answer of the layout's is one.
fn is_variable(line: &[u8]) -> bool {
    !line.is_empty() && line.iter().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_')
}

fn parse_lines(bytes: &[u8]) -> Vec<OsString> {
    String::from_utf8_lossy(bytes).lines().map(str::trim).filter(|l| !l.is_empty()).map(OsString::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(w: &[&str]) -> Vec<OsString> {
        w.iter().map(OsString::from).collect()
    }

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
        assert_eq!(verb(&words(&["-C", "d", "-c", "k=v", "commit", "-m", "x"])), Some("commit"));
        assert_eq!(verb(&words(&["--no-pager", "rebase"])), Some("rebase"));
        assert_eq!(verb(&words(&["-C", "commit", "status"])), Some("status"), "an option's value is no verb");
        assert_eq!(verb(&words(&["--version"])), None);
    }

    #[test]
    fn each_git_run_bears_on_the_answers_kept_as_its_words_say() {
        let setup = [
            &["--no-optional-locks", "rev-parse", "--absolute-git-dir", "--git-path", "hooks"][..],
            &["config", "-z", "--get-regexp", "^filter"],
            &["config", "--local", "--type=bool", "--get", "pinax.fixedClockCommits"],
            &["remote", "get-url", "origin"],
            &["--no-optional-locks", "rev-parse", "--verify", "-q", "HEAD"],
            &["rev-parse", "--verify", "-q", "HEAD:p.md"],
        ];
        let kept = [
            &["rev-parse", "--verify", "-q", ":0:p.md"][..],
            &["ls-files", "-s", "-z", "--", "-o"],
            &["ls-tree", "-r", "-z", "HEAD"],
            &["cat-file", "--filters", "--path=p.md", "abc"],
            &["diff", "--cached", "--name-status", "-z"],
        ];
        let passes = [
            &["ls-files", "--cached", "--others", "--exclude-standard", "-z"][..],
            &["ls-files", "-c", "-i", "-z", "--exclude-standard"],
            &["--no-optional-locks", "diff-files", "--name-only", "-z"],
            &["diff", "--quiet", "--no-textconv"],
            &["hash-object", "-w", "--stdin"],
            &["--version"],
        ];
        let stages = [
            &["add", "-A", "--", "p.md"][..],
            &["update-index", "--add", "--cacheinfo", "x"],
            &["checkout-index", "-f", "-u", "-z", "--stdin"],
        ];
        let writes = [
            &["config", "--local", "core.hooksPath", "/h"][..],
            &["commit", "-m", "x"],
            &["remote", "add", "origin", "u"],
            &["fetch", "--quiet", "origin", "main"],
        ];
        let all = [
            (&setup[..], Bearing::Setup),
            (&kept, Bearing::Kept),
            (&passes, Bearing::Passes),
            (&stages, Bearing::Stages),
            (&writes, Bearing::Writes),
        ];
        for (all, want) in all {
            for args in all {
                assert_eq!(bearing(&words(args)), want, "{args:?}");
            }
        }
    }

    #[test]
    fn the_answers_show_how_many_they_hold_never_what() {
        let mut answers = Answers::default();
        answers.decrypted.insert(("abc".into(), "p.md".into()), b"a secret".to_vec());
        let shown = format!("{answers:?}");
        assert!(!shown.contains("secret") && shown.contains("decrypted: 1"), "{shown}");
    }

    #[test]
    fn a_kept_answer_is_asked_once_until_a_write_that_may_change_it() {
        let (dir, repo) = crate::repo::tests::repo(&[("a.md", "a\n")]);
        let git = &repo.git;
        let ask = || git.run(["config", "--get", "pinax.k"]);
        assert!(ask().ok().is_none(), "unset");
        crate::repo::tests::git(dir.path(), &["config", "pinax.k", "v"]);
        assert!(ask().ok().is_none(), "kept: another program's write is not pinax's");
        assert!(git.run(["config", "--local", "pinax.j", "w"]).ok().is_some());
        assert_eq!(ask().ok().as_deref(), Some(&b"v\n"[..]), "pinax's own write forgets it");
        crate::repo::tests::git(dir.path(), &["config", "pinax.k", "u"]);
        assert!(git.run(["--no-optional-locks", "diff-files"]).ok().is_some(), "a read of the working tree");
        assert_eq!(ask().ok().as_deref(), Some(&b"v\n"[..]), "forgets nothing");
        std::fs::write(dir.path().join("b.md"), "b\n").expect("written");
        let listed = || git.run(["ls-files", "-z"]).ok().unwrap_or_default();
        assert_eq!(listed(), b"a.md\0");
        assert!(git.run(["add", "--", "b.md"]).ok().is_some());
        assert_eq!(listed(), b"a.md\0b.md\0", "staging forgets what the index answered");
        assert_eq!(ask().ok().as_deref(), Some(&b"v\n"[..]), "and keeps the configuration's");
        git.forget();
        assert_eq!(ask().ok().as_deref(), Some(&b"u\n"[..]));
    }

    #[test]
    fn the_variables_are_asked_with_the_layout_which_is_kept_when_none_is_set() {
        let (dir, repo) = crate::repo::tests::repo(&[("a.md", "a\n")]);
        let vars = repo.git.local_vars();
        assert!(vars.iter().any(|v| v == "GIT_DIR"), "{vars:?}");
        let question = (None, LAYOUT.iter().map(OsString::from).collect::<Vec<_>>());
        let kept = repo.git.answers().setup.get(&question).cloned().expect("kept");
        repo.git.forget();
        assert_eq!(repo.git.run(LAYOUT), kept, "what the layout's own question answers");
        let layout = repo.layout(None).expect("a layout");
        assert_eq!(layout.git_dir, std::fs::canonicalize(dir.path().join(".git")).expect("the git directory"));
        assert_eq!((layout.hooks.as_str(), layout.shallow), (".git/hooks", false));
        let outside = Git::new(Tool::find("git", "PINAX_GIT", None, None), PathBuf::from("/"));
        assert_eq!(outside.local_vars(), vars, "asked alone outside a repository");
    }
}
