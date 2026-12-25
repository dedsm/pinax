use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::{Duration, Instant};

use pinax_exec::run::{Command, RunOutcome};
use pinax_promises::ports::SyncError;
use pinax_promises::task::reference;

use crate::parse::{ATTEMPTS, plain};

pub(crate) struct Exchange<'a> {
    program: Command,
    repo: &'a Path,
    until: Instant,
}

struct Remote {
    name: String,
    branch: String,
    tip: Option<String>,
}

impl Remote {
    fn tracked(&self) -> String {
        format!("{}/{}", self.name, self.branch)
    }
}

struct Files {
    present: BTreeSet<String>,
    gone: BTreeSet<String>,
}

enum Merged {
    Clean(String),
    Conflict { tasks: BTreeSet<String>, mispaired: bool },
}

enum Failure {
    TimedOut,
    Exit { said: String, stdout: String },
}

impl From<Failure> for SyncError {
    fn from(failure: Failure) -> SyncError {
        match failure {
            Failure::TimedOut => SyncError::TimedOut,
            Failure::Exit { said, .. } => SyncError::Refused(said),
        }
    }
}

const ASKS_NOBODY: [(&str, &str); 2] = [("GIT_TERMINAL_PROMPT", "0"), ("SSH_ASKPASS_REQUIRE", "force")];

const AGAIN: &str = "then run `pinax task sync` again";

const STAYS_IN_ITS_FOLDER: &str = "merge.directoryRenames=false";

const MARKS: &str = "^(<<<<<<<|>>>>>>>) ";

fn reason(stderr: &str, otherwise: &str) -> String {
    let stderr = plain(stderr);
    let mut lines = stderr.lines().map(str::trim).filter(|line| !line.is_empty());
    let notice =
        |line: &&str| !["warning:", "hint:", "to ", "from "].iter().any(|n| line.to_lowercase().starts_with(n));
    lines.find(notice).unwrap_or(otherwise).chars().filter(|c| is_shown(*c)).collect()
}

fn uuid(path: &str) -> Option<&str> {
    path.rsplit('/').next()?.strip_suffix(".yml")
}

fn is_shown(c: char) -> bool {
    let after_a_letter = format!("a{c}");
    !after_a_letter.escape_debug().to_string().starts_with("a\\u{") && !c.is_control()
}

fn shown(theirs: &str) -> String {
    theirs.escape_debug().to_string()
}

fn quoted(word: &str) -> String {
    shlex::try_quote(word).unwrap_or_default().into_owned()
}

fn named(path: &str) -> String {
    shown(&uuid(path).map_or_else(|| path.to_owned(), reference))
}

fn in_words(tasks: &BTreeSet<String>) -> String {
    tasks.iter().map(String::as_str).collect::<Vec<_>>().join(", ")
}

fn twice<'p>(paths: impl IntoIterator<Item = &'p str>) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    paths.into_iter().filter(|path| uuid(path).is_some_and(|task| !seen.insert(task))).map(named).collect()
}

fn listed(text: &str) -> BTreeSet<String> {
    text.split('\0').filter(|path| !path.is_empty()).map(str::to_owned).collect()
}

struct Tree(Vec<(String, String)>);

impl Tree {
    fn read(text: &str) -> Tree {
        let entry = |line: &str| {
            let (about, path) = line.split_once('\t')?;
            Some((path.to_owned(), about.rsplit(' ').next()?.to_owned()))
        };
        Tree(text.split('\0').filter_map(entry).collect())
    }

    fn twice(&self) -> BTreeSet<String> {
        twice(self.0.iter().map(|(path, _)| path.as_str()))
    }

    fn tasks(&self) -> BTreeMap<&str, &str> {
        self.0.iter().filter_map(|(path, blob)| Some((uuid(path)?, blob.as_str()))).collect()
    }

    fn mispairs(&self, ours: &Tree, theirs: &Tree) -> bool {
        let (ours, theirs) = (ours.tasks(), theirs.tasks());
        self.tasks().iter().any(|(task, blob)| match (ours.get(task), theirs.get(task)) {
            (Some(_), Some(_)) => false,
            (one, other) => one.or(other) != Some(blob),
        })
    }
}

impl Exchange<'_> {
    pub(crate) fn new(program: Command, repo: &Path, limit_seconds: u64) -> Exchange<'_> {
        let program = ASKS_NOBODY.iter().fold(program, |program, (key, value)| program.env(*key, *value));
        Exchange {
            program: program.with_all_it_starts(),
            repo,
            until: Instant::now() + Duration::from_secs(limit_seconds),
        }
    }

    // D-059
    pub(crate) fn run(&self) -> Result<(), SyncError> {
        let own = self.git(&["symbolic-ref", "--short", "HEAD"])?.trim().to_owned();
        let name = self.remote(&own)?;
        let files = self.files()?;
        self.settled(&files)?;
        self.keep_what_is_uncommitted(&files)?;
        let mut remote = self.fetched(&name, &own)?;
        for _ in 0..ATTEMPTS {
            self.take(&remote)?;
            let head = self.commit("HEAD")?;
            if head == remote.tip {
                return Ok(());
            }
            let Err(refused) = self.git(&["push", "--quiet", &name, &format!("HEAD:refs/heads/{}", remote.branch)])
            else {
                return Ok(());
            };
            let Failure::Exit { said, .. } = refused else { return Err(refused.into()) };
            let moved = self.fetched(&name, &own)?;
            if moved.tip == remote.tip {
                return Err(SyncError::Refused(said));
            }
            remote = moved;
        }
        Err(SyncError::Refused("the remote kept changing: run it again".to_owned()))
    }

    fn git(&self, args: &[&str]) -> Result<String, Failure> {
        let left = self.until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(Failure::TimedOut);
        }
        match self.program.clone().args(["git"]).args(args).timeout(left).run() {
            RunOutcome::Ok(out) => Ok(String::from_utf8_lossy(&out.stdout).into_owned()),
            RunOutcome::TimedOut { .. } => Err(Failure::TimedOut),
            RunOutcome::Unavailable(failed) => Err(Failure::Exit {
                said: reason(&failed.stderr, &failed.detail),
                stdout: String::from_utf8_lossy(&failed.stdout).into_owned(),
            }),
        }
    }

    fn asked(&self, args: &[&str]) -> Result<Option<String>, SyncError> {
        match self.git(args) {
            Ok(answer) => Ok(Some(answer.trim().to_owned())),
            Err(Failure::Exit { .. }) => Ok(None),
            Err(timed_out) => Err(timed_out.into()),
        }
    }

    fn commit(&self, name: &str) -> Result<Option<String>, SyncError> {
        self.asked(&["rev-parse", "--quiet", "--verify", &format!("{name}^{{commit}}")])
    }

    fn in_repo(&self, words: &[&str]) -> String {
        format!("git -C {} {}", quoted(&self.repo.to_string_lossy()), words.join(" "))
    }

    fn how_to_keep(&self, keep: &str) -> String {
        let add = self.in_repo(&["add", "-A"]);
        format!("{keep} one file of each task, as it should be, run `{add}`, {AGAIN}")
    }

    fn merge(&self, how: &[&str]) -> String {
        self.in_repo(&[&["-c", STAYS_IN_ITS_FOLDER, "merge"], how].concat())
    }

    fn remote(&self, own: &str) -> Result<String, SyncError> {
        let remotes = self.git(&["remote"])?;
        let remotes: Vec<&str> = remotes.lines().collect();
        let followed = self.asked(&["config", &format!("branch.{own}.remote")])?;
        let known = |name: &str| remotes.iter().find(|remote| **remote == name).copied();
        match (followed.as_deref().and_then(known).or_else(|| known("origin")), remotes.as_slice()) {
            (Some(name), _) | (None, &[name]) => Ok(name.to_owned()),
            (None, []) => Err(SyncError::Refused(format!(
                "their repository has no remote: set one with `{}`, {AGAIN}",
                self.in_repo(&["remote", "add", "origin", "<url>"])
            ))),
            (None, several) => Err(SyncError::Refused(format!(
                "their repository has several remotes, {}: name the one to use with `{}`",
                several.join(", "),
                self.in_repo(&["config", &quoted(&format!("branch.{own}.remote")), "<name>"])
            ))),
        }
    }

    fn fetched(&self, name: &str, own: &str) -> Result<Remote, SyncError> {
        self.git(&["fetch", "--quiet", "--prune", name])?;
        let space = format!("refs/remotes/{name}/");
        let refs = self.git(&["for-each-ref", "--format=%(refname)", &space])?;
        let held: Vec<&str> =
            refs.lines().filter_map(|line| line.strip_prefix(&space)).filter(|branch| *branch != "HEAD").collect();
        let followed = self.asked(&["config", &format!("branch.{own}.merge")])?;
        let followed = followed.as_deref().and_then(|name| name.strip_prefix("refs/heads/"));
        let is_held = |branch: &&str| held.contains(branch);
        let branch = match (followed.filter(is_held).or_else(|| Some(own).filter(is_held)), held.as_slice()) {
            (Some(branch), _) | (None, &[branch]) => branch,
            (None, []) => followed.unwrap_or(own),
            (None, several) => {
                return Err(SyncError::Refused(format!(
                    "the remote has several branches, {}, and none is named {own}: name the one that holds the tasks \
                     with `{}`",
                    shown(&several.join(", ")),
                    self.in_repo(&["config", &quoted(&format!("branch.{own}.merge")), "refs/heads/<branch>"])
                )));
            }
        };
        let tip = self.commit(&format!("{space}{branch}"))?;
        Ok(Remote { name: name.to_owned(), branch: branch.to_owned(), tip })
    }

    fn settled(&self, files: &Files) -> Result<(), SyncError> {
        let mut open = listed(&self.git(&["diff", "--name-only", "-z", "--diff-filter=U"])?);
        let marked = self.asked(&["grep", "-z", "-l", "--untracked", "-E", MARKS, "--", "*.yml"])?;
        open.extend(listed(&marked.unwrap_or_default()));
        let mut tasks: BTreeSet<String> = open.iter().map(|path| named(path)).collect();
        tasks.extend(twice(files.present.iter().map(String::as_str)));
        if tasks.is_empty() {
            return Ok(());
        }
        Err(SyncError::Refused(format!(
            "a merge of the tasks is not settled here: {}; nothing was sent. {}",
            in_words(&tasks),
            self.how_to_keep("Keep")
        )))
    }

    fn files(&self) -> Result<Files, SyncError> {
        let all = listed(&self.git(&["ls-files", "-z", "--cached", "--others", "--exclude-standard"])?);
        let gone = listed(&self.git(&["ls-files", "-z", "--deleted"])?);
        Ok(Files { present: &all - &gone, gone })
    }

    // D-059
    fn keep_what_is_uncommitted(&self, files: &Files) -> Result<(), SyncError> {
        let held: BTreeSet<&str> = files.present.iter().filter_map(|path| uuid(path)).collect();
        let lost = files.gone.iter().filter(|path| uuid(path).is_none_or(|task| !held.contains(task)));
        let lost: Vec<&str> = lost.map(String::as_str).collect();
        if !lost.is_empty() {
            self.git(&[&["restore", "--"], lost.as_slice()].concat())?;
        }
        let merging = self.commit("MERGE_HEAD")?.is_some();
        if merging || !self.git(&["status", "--porcelain"])?.is_empty() {
            self.git(&["add", "-A"])?;
            self.git(&["commit", "--quiet", "--no-gpg-sign", "-m", "Kept before a sync"])?;
        }
        Ok(())
    }

    fn take(&self, remote: &Remote) -> Result<(), SyncError> {
        let Some(theirs) = &remote.tip else { return Ok(()) };
        let Some(ours) = self.commit("HEAD")? else { return self.advance(theirs) };
        let base = self.asked(&["merge-base", &ours, theirs])?;
        if base.as_ref() == Some(theirs) {
            return Ok(());
        }
        if base.as_ref() == Some(&ours) {
            return self.advance(theirs);
        }
        let tracked = remote.tracked();
        let tracked = if shown(&tracked) == tracked { quoted(&tracked) } else { theirs.clone() };
        if base.is_none() {
            return Err(SyncError::Refused(format!(
                "the tasks here and the remote's have no common start; nothing was joined or sent. If the remote is \
                 the right one, join them with `{}`, {AGAIN}",
                self.merge(&["--allow-unrelated-histories", &tracked])
            )));
        }
        let (tasks, how) = match self.merged(&ours, theirs, true)? {
            Merged::Clean(tree) => return self.join(&tree, &ours, theirs, &tracked),
            Merged::Conflict { tasks, mispaired: false } => (tasks, vec![tracked.as_str()]),
            Merged::Conflict { mispaired: true, .. } => match self.merged(&ours, theirs, false)? {
                Merged::Clean(tree) => return self.join(&tree, &ours, theirs, &tracked),
                Merged::Conflict { tasks, .. } => (tasks, vec!["-Xno-renames", tracked.as_str()]),
            },
        };
        Err(SyncError::Refused(format!(
            "changed both here and on the remote: {}; they are as they were here, and nothing was sent. To settle it, \
             run `{}`, {}",
            in_words(&tasks),
            self.merge(&how),
            self.how_to_keep("keep")
        )))
    }

    fn advance(&self, to: &str) -> Result<(), SyncError> {
        Ok(self.git(&["merge", "--quiet", "--ff-only", to]).map(drop)?)
    }

    fn join(&self, tree: &str, ours: &str, theirs: &str, tracked: &str) -> Result<(), SyncError> {
        let said = format!("Synced with {tracked}");
        let made = self.git(&["commit-tree", tree, "-p", ours, "-p", theirs, "-m", &said])?;
        self.advance(made.trim())
    }

    // D-059
    fn merged(&self, ours: &str, theirs: &str, renames: bool) -> Result<Merged, SyncError> {
        let renames = format!("merge.renames={renames}");
        let args = ["-c", &renames, "-c", STAYS_IN_ITS_FOLDER, "merge-tree", "--write-tree", "-z"];
        let args = [&args[..], &["--name-only", "--no-messages", ours, theirs]].concat();
        let (answer, clean) = match self.git(&args) {
            Ok(answer) => (answer, true),
            Err(Failure::Exit { stdout, .. }) if !stdout.is_empty() => (stdout, false),
            Err(failure) => return Err(failure.into()),
        };
        let (tree, conflicted) = answer.split_once('\0').unwrap_or((answer.trim(), ""));
        let read = |tree: &str| self.git(&["ls-tree", "-r", "-z", tree]).map(|text| Tree::read(&text));
        let result = read(tree)?;
        let mispaired = result.mispairs(&read(ours)?, &read(theirs)?);
        let mut tasks: BTreeSet<String> = listed(conflicted).iter().map(|path| named(path)).collect();
        tasks.extend(result.twice());
        if clean && !mispaired && tasks.is_empty() {
            return Ok(Merged::Clean(tree.to_owned()));
        }
        Ok(Merged::Conflict { tasks, mispaired })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reason_is_the_first_line_that_is_no_notice_with_nothing_hidden_in_it() {
        let refused = "To far.git\n ! [remote rejected] HEAD -> x\u{202e}y\u{9b}z (declined)\nerror: failed\n";
        assert_eq!(reason(refused, "exit 1"), "! [remote rejected] HEAD -> xyz (declined)");
        assert_eq!(
            reason("Warning: added\n\u{1b}[31mfatal: 'e\u{301}' \\ \"q\"\u{1b}[0m", ""),
            "fatal: 'e\u{301}' \\ \"q\""
        );
        assert_eq!(reason("hint: pull\n", "exit 1"), "exit 1");
    }
}
