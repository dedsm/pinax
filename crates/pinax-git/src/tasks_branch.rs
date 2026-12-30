use std::cell::OnceCell;
use std::path::PathBuf;

use pinax_commits::ports::Remote;
use pinax_encryption::ports::{ObjectId, RepoProbe};
use pinax_exec::run::RunOutcome;
use pinax_kernel::message::{TASKS_MOVED_TRAILER, tasks_moved};
use pinax_lifecycle::ports::{Beyond, Branch, Joined, NotJoined, OnOrigin, TasksBranch};
use pinax_lifecycle::tasks_move::TASKS_BRANCH;

use crate::index::why;
use crate::listing::names;
use crate::remote::ORIGIN;
use crate::repo::Repo;
use crate::tasks::told;

const FOLDER: &str = "pinax/tasks";

const ATTRIBUTES: &str = ".gitattributes";

// D-042
const QUIET: [&str; 2] = ["-c", "core.hooksPath=/dev/null"];

const CONFLICT: i32 = 1;

// D-098
pub struct OldTasks<'a> {
    store: &'a Repo,
    on_origin: OnceCell<OnOrigin>,
}

impl Repo {
    pub(crate) fn asked(&self, args: &[&str]) -> Result<String, String> {
        match self.git.run(QUIET.iter().chain(args)) {
            RunOutcome::Ok(out) => Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned()),
            out => Err(why(&out)),
        }
    }
}

fn here() -> String {
    format!("refs/heads/{TASKS_BRANCH}")
}

fn tracked(branch: &str) -> String {
    format!("refs/remotes/{ORIGIN}/{branch}")
}

fn named(branch: Branch) -> String {
    match branch {
        Branch::Here => here(),
        Branch::OnOrigin => tracked(TASKS_BRANCH),
    }
}

impl<'a> OldTasks<'a> {
    pub fn new(store: &'a Repo) -> OldTasks<'a> {
        OldTasks { store, on_origin: OnceCell::new() }
    }

    fn folder(&self) -> Option<PathBuf> {
        self.store.common_dir().map(|dir| dir.join(FOLDER))
    }

    fn id(&self, name: &str) -> Option<String> {
        self.store.asked(&["for-each-ref", "--format=%(objectname)", name]).ok().filter(|id| !id.is_empty())
    }

    fn has(&self, commit: &str) -> bool {
        self.store.asked(&["rev-parse", "--verify", "-q", &format!("{commit}^{{commit}}")]).is_ok()
    }

    fn is_recorded(&self, folder: &std::path::Path) -> bool {
        let within =
            self.store.common_dir().and_then(|dir| std::fs::canonicalize(dir).ok()).map(|dir| dir.join(FOLDER));
        let whole = within.unwrap_or_else(|| folder.to_path_buf());
        let record = format!("worktree {}", whole.display());
        self.store.asked(&["worktree", "list", "--porcelain"]).is_ok_and(|all| all.lines().any(|line| line == record))
    }

    fn looks(&self) -> OnOrigin {
        if !self.store.has_origin() {
            return OnOrigin::Gone;
        }
        let branches: Vec<String> = self.store.branch().into_iter().chain([TASKS_BRANCH.to_owned()]).collect();
        let refs: Vec<String> = branches.iter().map(|branch| format!("refs/heads/{branch}")).collect();
        let asked = ["ls-remote", ORIGIN].into_iter().chain(refs.iter().map(String::as_str));
        let Ok(there) = self.store.remote_output(asked) else { return OnOrigin::NotReached };
        let there = String::from_utf8_lossy(&there).into_owned();
        let tip = |name: &str| {
            there
                .lines()
                .filter_map(|line| line.split_once('\t'))
                .find(|(_, at)| *at == name)
                .map(|(id, _)| id.to_owned())
        };
        let moved: Vec<String> = branches
            .iter()
            .zip(&refs)
            .filter(|(branch, name)| tip(name).is_some_and(|tip| self.id(&tracked(branch)) != Some(tip)))
            .map(|(branch, name)| format!("+{name}:{}", tracked(branch)))
            .collect();
        if !moved.is_empty() {
            let fetched = ["fetch", "--quiet", ORIGIN].into_iter().chain(moved.iter().map(String::as_str));
            if self.store.remote_output(fetched).is_err() {
                return OnOrigin::NotReached;
            }
        }
        if tip(&here()).is_some() { OnOrigin::There } else { OnOrigin::Gone }
    }

    fn is_within(&self, one: &str, other: &str) -> bool {
        self.store.asked(&["merge-base", "--is-ancestor", one, other]).is_ok()
    }

    fn tree_of(&self, tips: &[String]) -> Result<String, NotJoined> {
        let [one, other] = tips else { return Ok(tips.first().cloned().unwrap_or_default()) };
        if self.is_within(one, other) {
            return Ok(other.clone());
        }
        if self.is_within(other, one) {
            return Ok(one.clone());
        }
        let args = ["merge-tree", "--write-tree", "-z", "--name-only", "--no-messages", "--allow-unrelated-histories"];
        match self.store.git.run(args.into_iter().chain([one.as_str(), other.as_str()])) {
            RunOutcome::Ok(out) => Ok(names(&out.stdout).next().unwrap_or_default().trim().to_owned()),
            RunOutcome::Unavailable(failed) if failed.exit == Some(CONFLICT) => {
                let files = names(&failed.stdout).skip(1).collect();
                Err(NotJoined::Both { files, shows: self.shows(&[&here(), &tracked(TASKS_BRANCH)], &[]) })
            }
            out => Err(NotJoined::Git(why(&out))),
        }
    }

    fn shows(&self, branches: &[&str], not: &[String]) -> String {
        let short = |name: &&str| name.trim_start_matches("refs/heads/").trim_start_matches("refs/remotes/").to_owned();
        let mut words = vec!["git -C".to_owned(), told(self.store), "log -p".to_owned()];
        words.extend(branches.iter().map(short));
        if !not.is_empty() {
            words.push("--not".to_owned());
            words.extend(not.iter().cloned());
        }
        words.join(" ")
    }
}

impl TasksBranch for OldTasks<'_> {
    fn is_here(&self) -> bool {
        let refs = [here(), tracked(TASKS_BRANCH)];
        let held = self.store.asked(&["for-each-ref", "--count=1", "--format=%(refname)", &refs[0], &refs[1]]);
        held.is_ok_and(|held| !held.is_empty()) || self.folder().is_some_and(|folder| folder.exists())
    }

    fn look_at_origin(&self) -> OnOrigin {
        *self.on_origin.get_or_init(|| self.looks())
    }

    fn unsaved(&self) -> Result<Option<String>, String> {
        let Some(folder) = self.folder().filter(|folder| folder.join(".git").exists()) else { return Ok(None) };
        let changed = self.store.at_folder(folder.clone()).asked(&["status", "--porcelain"])?;
        let shown = folder.display();
        Ok((!changed.is_empty()).then(|| format!("{shown} holds changes no command made, not committed:\n{changed}")))
    }

    fn joined(&self) -> Result<Joined, NotJoined> {
        let tips: Vec<String> = [here(), tracked(TASKS_BRANCH)].iter().filter_map(|name| self.id(name)).collect();
        if tips.is_empty() {
            return Ok(Joined::default());
        }
        let tree = self.tree_of(&tips)?;
        let listed = match self.store.git.run(["ls-tree", "-r", "-z", "--format=%(objectname) %(path)", &tree]) {
            RunOutcome::Ok(out) => out.stdout,
            out => return Err(NotJoined::Git(why(&out))),
        };
        let listed: Vec<String> = names(&listed).collect();
        let blobs: Vec<(&str, &str)> = listed
            .iter()
            .filter_map(|line| line.split_once(' '))
            .map(|(id, path)| (path, id))
            .filter(|(path, _)| *path != ATTRIBUTES)
            .collect();
        let mut texts = self.store.texts_of(&blobs).map_err(|why| NotJoined::Git(why.0))?;
        let mut files = Vec::with_capacity(blobs.len());
        for (path, _) in blobs {
            let bytes = texts.remove(path).ok_or_else(|| NotJoined::Git(format!("git gives no text of {path}")))?;
            files.push((path.to_owned(), bytes));
        }
        Ok(Joined { files, tips })
    }

    fn moved_in(&self, branch: Branch) -> Result<Vec<String>, String> {
        let tip = match branch {
            Branch::Here => RepoProbe::has_head(self.store).then(|| "HEAD".to_owned()),
            Branch::OnOrigin => self.store.branch().and_then(|branch| self.id(&tracked(&branch))),
        };
        let Some(tip) = tip else { return Ok(Vec::new()) };
        let of_the_move = format!("--grep=^{TASKS_MOVED_TRAILER}: ");
        let format = format!("--format=%(trailers:key={TASKS_MOVED_TRAILER},valueonly)");
        let said = self.store.asked(&["log", &of_the_move, &format, &tip, "--"])?;
        Ok(tasks_moved(&said).filter_map(ObjectId::parse).map(|id| id.to_string()).collect())
    }

    fn take_in(&self) -> Result<(), String> {
        let branch = self.store.branch().unwrap_or_default();
        self.store.rebase(&branch).map_err(|failed| {
            self.store.abort();
            [failed.stderr, failed.detail].into_iter().find(|said| !said.trim().is_empty()).unwrap_or_default()
        })?;
        self.store.forget();
        Ok(())
    }

    fn beyond(&self, branches: &[Branch], moved: &[String]) -> Result<Beyond, String> {
        let branches: Vec<String> =
            branches.iter().copied().map(named).filter(|name| self.id(name).is_some()).collect();
        let branches: Vec<&str> = branches.iter().map(String::as_str).collect();
        let mut not: Vec<String> = moved.iter().filter(|tip| self.has(tip)).cloned().collect();
        let has_what_origin_had = moved.last().is_none_or(|tip| self.has(tip));
        let all_that_was_sent =
            self.id(&tracked(TASKS_BRANCH)).filter(|_| self.look_at_origin() == OnOrigin::Gone && !moved.is_empty());
        let is_comparable = has_what_origin_had || all_that_was_sent.is_some();
        not.extend(all_that_was_sent);
        not.sort();
        not.dedup();
        if branches.is_empty() {
            return Ok(Beyond { changes: 0, is_known: true, shows: String::new() });
        }
        let args = ["rev-list", "--count"].into_iter().chain(branches.iter().copied()).chain(["--not"]);
        let args: Vec<&str> = args.chain(not.iter().map(String::as_str)).chain(["--"]).collect();
        let counted = self.store.asked(&args)?;
        let changes = counted.parse().map_err(|_| format!("git counted {counted:?}"))?;
        Ok(Beyond { changes, is_known: is_comparable || changes == 0, shows: self.shows(&branches, &not) })
    }

    fn take_folder_away(&self) -> Result<(), String> {
        let Some(folder) = self.folder().filter(|folder| folder.exists() || self.is_recorded(folder)) else {
            return Ok(());
        };
        self.store.asked(&["worktree", "remove", "--force", &folder.to_string_lossy()]).map(drop)
    }

    fn delete(&self, branch: Branch) -> Result<(), String> {
        let name = named(branch);
        let Some(tip) = self.id(&name) else { return Ok(()) };
        match branch {
            Branch::Here => self.store.asked(&["branch", "--quiet", "-D", TASKS_BRANCH]).map(drop),
            Branch::OnOrigin => {
                let (as_seen, gone) = (format!("--force-with-lease={}:{tip}", here()), format!(":{}", here()));
                self.store.remote_output(["push", "--quiet", as_seen.as_str(), ORIGIN, gone.as_str()]).map(drop)
            }
        }
    }

    fn forget_origin(&self) -> Result<(), String> {
        self.store.asked(&["update-ref", "-d", &tracked(TASKS_BRANCH)]).map(drop)
    }
}
