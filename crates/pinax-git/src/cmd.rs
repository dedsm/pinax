use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

use pinax_exec::run::{Command, Failure, Heard, Output, RunOutcome, Says, Stopper};
use pinax_exec::tool::Tool;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::WorkingCopies;

use crate::repo::{COMMIT_VERBS, CONFIG_READ, FIXED_CLOCK_COMMITS, KEY, config_records, records};
use crate::staged::Object;
use crate::stands::{Stands, Stood, Tip, tip};

const VALUED_OPTIONS: [&str; 6] = ["-C", "-c", "--git-dir", "--work-tree", "--namespace", "--exec-path"];

const INDEX_ONLY: [&str; 6] = ["-s", "--stage", "-z", "-c", "--cached", "--error-unmatch"];

const CONFIG_READS: [&str; 5] = ["--get", "--get-all", "--get-regexp", "-l", "--list"];

const PASSING_VERBS: [&str; 7] =
    ["diff", "ls-files", "ls-remote", "hash-object", "merge-base", "merge-tree", "write-tree"];

const HISTORY_VERBS: [&str; 6] = ["ls-tree", "cat-file", "rev-list", "log", "symbolic-ref", "for-each-ref"];

const COMMITTING_VERBS: [&str; 3] = ["commit", "rebase", "pull"];

const FILTERING_VERBS: [&str; 13] = [
    "add",
    "cat-file",
    "checkout",
    "checkout-index",
    "commit",
    "diff",
    "diff-files",
    "diff-index",
    "hash-object",
    "pull",
    "rebase",
    "status",
    "update-index",
];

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

type ByBlob = HashMap<(String, String), Vec<u8>>;

// D-067
#[derive(Default)]
pub(crate) struct Texts {
    lately: ByBlob,
    before: ByBlob,
}

impl Texts {
    pub(crate) fn of(&mut self, id: &str, path: &str) -> Option<&Vec<u8>> {
        let key = (id.to_owned(), path.to_owned());
        if let Some(text) = self.before.remove(&key) {
            self.lately.insert(key.clone(), text);
        }
        self.lately.get(&key)
    }

    pub(crate) fn hold(&mut self, id: &str, path: &str, text: Vec<u8>) {
        self.lately.insert((id.to_owned(), path.to_owned()), text);
    }

    fn turn(&mut self) {
        self.before = std::mem::take(&mut self.lately);
    }
}

type Question = (Option<PathBuf>, Vec<OsString>);

#[derive(Default)]
pub(crate) struct Answers {
    setup: HashMap<Question, RunOutcome>,
    asked: HashMap<Question, RunOutcome>,
    pub(crate) objects: HashMap<String, Object>,
    pub(crate) texts: Texts,
    stands: Option<Stands>,
    tips: HashMap<PathBuf, Option<Tip>>,
}

impl std::fmt::Debug for Answers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Answers")
            .field("setup", &self.setup.len())
            .field("asked", &self.asked.len())
            .field("objects", &self.objects.len())
            .field("texts", &self.texts.lately.len())
            .finish()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Bearing {
    Setup,
    Kept,
    Works,
    Passes,
    Stages,
    Commits,
    Sends,
    Writes,
}

fn is_of_the_setup_alone((_, args): &Question) -> bool {
    split_verb(args).is_some_and(|(verb, _)| verb == "config" || verb == "remote")
}

fn is_the_layout((_, args): &Question) -> bool {
    args.iter().eq(LAYOUT.iter())
}

fn is_of_the_history((_, args): &Question) -> bool {
    split_verb(args).is_some_and(|(verb, _)| HISTORY_VERBS.contains(&verb))
}

impl Answers {
    fn knows_the_files(&self) -> bool {
        self.stands.as_ref().is_some_and(Stands::knows_the_files)
    }

    fn forget_the_head(&mut self) {
        self.setup.retain(|question, _| is_of_the_setup_alone(question) || is_the_layout(question));
        self.asked.clear();
        self.tips.clear();
    }

    fn forget_the_remote(&mut self) {
        let is_of_it = |verb: &str| matches!(verb, "rev-list" | "log" | "for-each-ref");
        self.asked.retain(|(_, args), _| !split_verb(args).is_some_and(|(verb, _)| is_of_it(verb)));
    }

    fn forget_the_index(&mut self, index: Option<&Path>) {
        self.asked.retain(|question, _| question.0.as_deref() != index || is_of_the_history(question));
    }
}

const STAGING_VERBS: [&str; 6] = ["add", "update-index", "read-tree", "rm", "mv", "checkout-index"];

// D-082
fn writes_the_files(args: &[OsString]) -> bool {
    let by_name = split_verb(args).is_some_and(|(verb, _)| ["checkout-index", "pull", "rebase"].contains(&verb));
    by_name || bearing(args) == Bearing::Writes
}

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
        "rev-parse" => Bearing::Kept,
        "cat-file" if has(&["--batch"]) => Bearing::Passes,
        _ if HISTORY_VERBS.contains(&verb) => Bearing::Kept,
        "ls-files" if options().all(|w| INDEX_ONLY.iter().any(|x| w == x)) => Bearing::Kept,
        "diff" if has(&["--cached", "--staged"]) && !has(&["--no-index"]) => Bearing::Kept,
        "status" | "diff-files" | "diff-index" => Bearing::Works,
        _ if PASSING_VERBS.contains(&verb) => Bearing::Passes,
        _ if STAGING_VERBS.contains(&verb) => Bearing::Stages,
        _ if COMMITTING_VERBS.contains(&verb) => Bearing::Commits,
        "push" | "fetch" => Bearing::Sends,
        _ => Bearing::Writes,
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Git {
    tool: Tool,
    store: PathBuf,
    local_vars: OnceLock<Vec<OsString>>,
    fixed_clock: Option<String>,
    answers: Arc<Mutex<Answers>>,
    copies: Option<Arc<dyn WorkingCopies>>,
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

    pub(crate) fn env_remove(mut self, key: &str) -> Self {
        self.command = self.command.env_remove([key]);
        self
    }

    pub(crate) fn stdin(mut self, input: impl Into<Vec<u8>>) -> Self {
        self.command = self.command.stdin(input);
        self.input = true;
        self
    }

    pub(crate) fn timeout(mut self, limit: Duration) -> Self {
        self.command = self.command.timeout(limit);
        self
    }

    pub(crate) fn stopped_by(mut self, stopper: &Stopper) -> Self {
        self.command = self.command.stopped_by(stopper);
        self
    }

    pub(crate) fn run(self) -> RunOutcome {
        let setup = self.bearing == Bearing::Setup;
        let works = self.bearing == Bearing::Works && self.git.answers().knows_the_files();
        let kept = (setup || works || self.bearing == Bearing::Kept) && !self.input;
        if kept {
            let answers = self.git.answers();
            let held = if setup { &answers.setup } else { &answers.asked };
            if let Some(answer) = held.get(&self.question) {
                return answer.clone();
            }
        }
        let out = self.command.run();
        self.git.changed(self.bearing, self.question.0.as_deref());
        if writes_the_files(&self.question.1) {
            self.git.forget_the_copies();
        }
        if kept && !matches!(out, RunOutcome::TimedOut { .. }) {
            let mut answers = self.git.answers();
            let held = if setup { &mut answers.setup } else { &mut answers.asked };
            held.insert(self.question, out.clone());
        }
        out
    }
}

impl Git {
    pub(crate) fn new(tool: Tool, store: PathBuf) -> Git {
        Git { tool, store, local_vars: OnceLock::new(), fixed_clock: None, answers: Arc::default(), copies: None }
    }

    pub(crate) fn with_copies(self, copies: Arc<dyn WorkingCopies>) -> Git {
        Git { copies: Some(copies), ..self }
    }

    pub(crate) fn copies(&self) -> Option<&dyn WorkingCopies> {
        self.copies.as_deref()
    }

    pub(crate) fn forget_the_copies(&self) {
        if let Some(copies) = &self.copies {
            copies.forget();
        }
    }

    pub(crate) fn tip(&self, git_dir: &Path) -> Option<Tip> {
        if let Some(tip) = self.answers().tips.get(git_dir) {
            return tip.clone();
        }
        let tip = tip(git_dir);
        self.answers().tips.insert(git_dir.to_owned(), tip.clone());
        tip
    }

    pub(crate) fn with_fixed_clock(mut self, refusal: Option<String>) -> Git {
        self.fixed_clock = refusal;
        self
    }

    pub(crate) fn answers(&self) -> MutexGuard<'_, Answers> {
        self.answers.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn changed(&self, bearing: Bearing, index: Option<&Path>) {
        let mut answers = self.answers();
        match bearing {
            Bearing::Writes => {
                answers.setup.clear();
                answers.asked.clear();
                answers.tips.clear();
            }
            Bearing::Commits => answers.forget_the_head(),
            Bearing::Sends => answers.forget_the_remote(),
            Bearing::Stages => answers.forget_the_index(index),
            Bearing::Setup | Bearing::Kept | Bearing::Works | Bearing::Passes => {}
        }
    }

    pub(crate) fn forget(&self) {
        *self.answers() = Answers::default();
    }

    // D-067
    pub(crate) fn as_it_stands(&self, git_dir: &Path, listed: Option<&[RelPath]>) {
        let now = Stands::of(git_dir, &self.store);
        let mut answers = self.answers();
        answers.tips.clear();
        let now = match listed {
            Some(listed) => now.with(&self.store, listed),
            None => now.with_the_files_of(&self.store, answers.stands.as_ref()),
        };
        let Some(was) = answers.stands.replace(now.clone()) else { return };
        if was.setup != now.setup {
            *answers = Answers { stands: Some(now), ..Answers::default() };
            return;
        }
        if was.head != now.head {
            answers.forget_the_head();
            answers.texts.turn();
            answers.objects.clear();
        }
        if !was.has_the_remote_of(&now) {
            answers.forget_the_remote();
        }
        if !was.has_the_index_of(&now) {
            answers.forget_the_index(None);
        }
        if !was.has_the_files_of(&now) {
            answers.asked.retain(|(_, args), _| bearing(args) != Bearing::Works);
        }
    }

    pub(crate) fn stands_as_listed(&self, git_dir: &Path) {
        if self.answers().stands.is_none() {
            let now = Stands::of(git_dir, &self.store);
            self.answers().stands.get_or_insert(now);
        }
    }

    pub(crate) fn knows_the_files(&self) -> bool {
        self.answers().knows_the_files()
    }

    pub(crate) fn files_stood(&self) -> Option<Stood> {
        self.answers().stands.as_ref().and_then(Stands::files)
    }

    pub(crate) fn staged_elsewhere(&self) {
        self.answers().forget_the_index(None);
    }

    pub(crate) fn remembering_nothing(&self) -> Git {
        Git { answers: Arc::default(), ..self.clone() }
    }

    pub(crate) fn at_folder(&self, folder: PathBuf) -> Git {
        Git { store: folder, copies: None, ..self.remembering_nothing() }
    }

    pub(crate) fn fixed_clock_commits(&self) -> bool {
        let RunOutcome::Ok(out) = self.run(CONFIG_READ) else { return false };
        let named = FIXED_CLOCK_COMMITS.to_lowercase();
        let own = records(&out.stdout).into_iter().rfind(|(scope, key, _)| scope == "local" && *key == named);
        own.is_some_and(|(_, _, value)| {
            value.is_none_or(|value| ["true", "yes", "on", "1"].contains(&value.to_lowercase().as_str()))
        })
    }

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

    pub(crate) fn converse(&self, args: &[&str]) -> Result<(Says, Heard), String> {
        let args = args.iter().map(OsString::from).collect::<Vec<_>>();
        self.on_store().args(self.filters(&args)).args(args).env_remove(self.local_vars()).converse()
    }

    pub(crate) fn command<I, S>(&self, args: I) -> Result<Prepared<'_>, Refused>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let args: Vec<OsString> = args.into_iter().map(|a| a.as_ref().to_owned()).collect();
        if let Some(refused) = self.refusal(&args) {
            return Err(refused);
        }
        let command = self.on_store().args(self.filters(&args)).args(&args).env_remove(self.local_vars());
        Ok(Prepared { git: self, command, bearing: bearing(&args), question: (None, args), input: false })
    }

    // D-067
    fn filters(&self, args: &[OsString]) -> Vec<OsString> {
        let is_filtering = verb(args).is_some_and(|verb| FILTERING_VERBS.contains(&verb));
        if !is_filtering || args.iter().any(|word| word == "blob" || word == "-e") {
            return Vec::new();
        }
        let RunOutcome::Ok(layout) = self.run(LAYOUT) else { return Vec::new() };
        let layout = String::from_utf8_lossy(&layout.stdout).into_owned();
        let key = Path::new(layout.lines().next().unwrap_or_default()).join(KEY);
        let RunOutcome::Ok(config) = self.run(CONFIG_READ) else { return Vec::new() };
        let config = config_records(&config.stdout);
        let Some(key) =
            key.is_file().then_some(key).and_then(|key| Some(shlex::try_quote(key.to_str()?).ok()?.into_owned()))
        else {
            return Vec::new();
        };
        let with_the_key = |verb: &str| {
            let name = format!("filter.git-crypt.{verb}");
            let command = config.get(&name).filter(|command| command.ends_with(&format!(" {verb}")))?;
            Some(["-c".into(), OsString::from(format!("{name}={command} --key-file={key}"))])
        };
        let sides: &[&str] = match verb(args) {
            Some("cat-file" | "checkout" | "checkout-index") => &["smudge"],
            Some("pull" | "rebase") => &["clean", "smudge"],
            _ => &["clean"],
        };
        sides.iter().copied().filter_map(with_the_key).flatten().collect()
    }

    // D-042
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

    fn is_asked_of_the_store(&self, vars: &[OsString]) -> bool {
        let mut set = vars.iter().filter_map(|var| Some((var.to_str()?, std::env::var_os(var)?)));
        set.all(|(var, value)| match var {
            "GIT_PREFIX" | "GIT_INDEX_FILE" | "GIT_NO_REPLACE_OBJECTS" => true,
            "GIT_DIR" => {
                let own = self.store.join(".git").canonicalize();
                own.is_ok_and(|own| Path::new(&value).canonicalize().is_ok_and(|named| named == own))
            }
            _ => false,
        })
    }

    // D-042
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
            if self.is_asked_of_the_store(&vars) {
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
    fn what_writes_the_store_s_files_is_told_from_what_does_not() {
        let writes = |args: &[&str]| writes_the_files(&words(args));
        for args in [
            &["pull", "--rebase", "--quiet", "origin", "main"][..],
            &["rebase", "--abort"],
            &["checkout", "-q", "-f", "HEAD", "--", "."],
            &["checkout-index", "-f", "-z", "--stdin"],
            &["reset", "--hard"],
        ] {
            assert!(writes(args), "{args:?}");
        }
        for args in [&["commit", "-m", "x"][..], &["add", "a.md"], &["status"], &["fetch", "origin"], &["log"]] {
            assert!(!writes(args), "{args:?}");
        }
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
            &["--no-optional-locks", "log", "--raw", "-z", "HEAD"],
            &["cat-file", "--filters", "--path=p.md", "abc"],
            &["diff", "--cached", "--name-status", "-z"],
        ];
        let passes = [
            &["ls-files", "--cached", "--others", "--exclude-standard", "-z"][..],
            &["ls-files", "-c", "-i", "-z", "--exclude-standard"],
            &["diff", "--quiet", "--no-textconv"],
            &["hash-object", "-w", "--stdin"],
            &["cat-file", "--batch", "--filters"],
            &["--version"],
        ];
        let stages = [
            &["add", "-A", "--", "p.md"][..],
            &["update-index", "--add", "--cacheinfo", "x"],
            &["checkout-index", "-f", "-u", "-z", "--stdin"],
        ];
        let commits = [&["-c", "core.hooksPath=/dev/null", "commit", "-m", "x"][..], &["pull", "--rebase", "origin"]];
        let writes = [&["config", "--local", "core.hooksPath", "/h"][..], &["remote", "add", "origin", "u"]];
        let sends = [&["fetch", "--quiet", "origin", "main"][..], &["push", "--quiet", "origin", "main"]];
        let all = [
            (&setup[..], Bearing::Setup),
            (&kept, Bearing::Kept),
            (&[&["--no-optional-locks", "diff-files", "--name-only", "-z"][..], &["status"]], Bearing::Works),
            (&passes, Bearing::Passes),
            (&stages, Bearing::Stages),
            (&commits, Bearing::Commits),
            (&sends, Bearing::Sends),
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
        answers.texts.hold("abc", "p.md", b"a secret".to_vec());
        let shown = format!("{answers:?}");
        assert!(!shown.contains("secret") && shown.contains("texts: 1"), "{shown}");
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
