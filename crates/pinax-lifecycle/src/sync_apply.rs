use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};

use pinax_capture::log;
use pinax_config::scaffold::{self, STORE_FILE};
use pinax_kernel::clock::Clock;
use pinax_kernel::message::{Mechanical, mechanical};
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles, StoreWriter, log_path};

use crate::init::cannot_be;
use crate::ports::{Commit, SyncRepo};
use crate::sync_plan::{Action, Plan, Rename};
use crate::version::CLI_VERSION;

pub struct Owners<'a> {
    pub hooks: &'a dyn Fn() -> Result<(), Refusal>,
    pub normalize: &'a dyn Fn(Vec<RelPath>) -> Result<Vec<(RelPath, String)>, Refusal>,
    pub reindex: &'a dyn Fn() -> Result<(), Refusal>,
    pub generated: &'a [RelPath],
    pub judge: &'a dyn Fn() -> Result<(), String>,
    pub sends: &'a dyn Fn(&mut dyn Write),
    pub warm: &'a dyn Fn(),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Synced {
    Current,
    Unstamped,
}

impl Synced {
    pub fn exit_status(self) -> u8 {
        match self {
            Synced::Current => 0,
            Synced::Unstamped => 1,
        }
    }
}

#[derive(Debug)]
pub enum Stopped {
    Refused(Refusal),
    Output(io::Error),
}

impl From<Refusal> for Stopped {
    fn from(refusal: Refusal) -> Stopped {
        Stopped::Refused(refusal)
    }
}

impl From<io::Error> for Stopped {
    fn from(error: io::Error) -> Stopped {
        Stopped::Output(error)
    }
}

pub struct Store<'a> {
    pub files: &'a dyn StoreFiles,
    pub writer: &'a dyn StoreWriter,
    pub clock: &'a dyn Clock,
    pub is_dir: &'a dyn Fn(&RelPath) -> bool,
}

pub fn sync(
    plan: &Plan,
    store: &Store<'_>,
    repo: &dyn SyncRepo,
    owners: &Owners<'_>,
    out: &mut dyn Write,
    notes: &mut dyn Write,
) -> Result<Synced, Stopped> {
    if !repo.has_head() {
        return Err(Refusal::new(
            RefusalCode::NothingToCommit,
            "no commit yet: commit the store's files first (the manual's 'First commit')",
        )
        .into());
    }
    (owners.hooks)()?;
    plan.check_clean(&repo.changes().map_err(git)?, &|path, bytes| repo.head_holds(path, bytes))?;
    let people = rename_people(plan, store, repo, owners, out)?;
    let refreshed = refresh(plan, store, repo, owners, people.as_deref(), out);
    if refreshed.is_err() && people.is_some() {
        (owners.sends)(notes);
    }
    let has_committed = refreshed?;
    let synced = stamped(plan, out, notes)?;
    if has_committed {
        (owners.sends)(notes);
    }
    (owners.warm)();
    Ok(synced)
}

fn git(why: String) -> Refusal {
    Refusal::new(RefusalCode::BadValue, why)
}

fn rel(target: &str) -> RelPath {
    RelPath::new(target).expect("a planned path is a store path")
}

struct Journal<'s> {
    store: &'s Store<'s>,
    before: BTreeMap<RelPath, Option<Vec<u8>>>,
    made: BTreeSet<RelPath>,
}

impl<'s> Journal<'s> {
    fn new(store: &'s Store<'s>) -> Journal<'s> {
        Journal { store, before: BTreeMap::new(), made: BTreeSet::new() }
    }

    fn now(&self, path: &RelPath) -> Result<Option<Vec<u8>>, Refusal> {
        match self.store.files.read_raw(path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(ReadError::Missing) => Ok(None),
            Err(why) => Err(cannot_be(path, "read", &why)),
        }
    }

    fn keep(&mut self, path: &RelPath, before: Option<Vec<u8>>) {
        if self.before.contains_key(path) {
            return;
        }
        if before.is_none() {
            let text = path.as_str();
            let folders = text.match_indices('/').map(|(at, _)| rel(&text[..at]));
            self.made.extend(folders.filter(|dir| !(self.store.is_dir)(dir)));
        }
        self.before.insert(path.clone(), before);
    }

    fn note(&mut self, path: &RelPath) -> Result<(), Refusal> {
        let before = self.now(path)?;
        self.keep(path, before);
        Ok(())
    }

    fn put(&mut self, path: &RelPath, bytes: &[u8]) -> Result<(), Refusal> {
        let before = self.now(path)?;
        let there = before.is_some();
        if !there {
            self.keep(path, None);
        }
        self.write(path, bytes, there)?;
        self.keep(path, before);
        Ok(())
    }

    fn write(&self, path: &RelPath, bytes: &[u8], there: bool) -> Result<(), Refusal> {
        let writer = self.store.writer;
        let written = if there { writer.replace(path, bytes) } else { writer.write(path, bytes) };
        written.map_err(|why| cannot_be(path, "written", &why))
    }

    fn remove(&mut self, path: &RelPath) -> Result<(), Refusal> {
        let before = self.now(path)?;
        self.store.writer.remove(path).map_err(|why| cannot_be(path, "removed", &why))?;
        self.keep(path, before);
        Ok(())
    }

    fn put_back(&self) -> Result<(), Refusal> {
        let writer = self.store.writer;
        for (path, before) in &self.before {
            let now = self.now(path)?;
            if now == *before {
                continue;
            }
            match before {
                Some(bytes) => self.write(path, bytes, now.is_some())?,
                None => writer.remove(path).map_err(|why| cannot_be(path, "removed", &why))?,
            }
        }
        let mut made: Vec<&RelPath> = self.made.iter().collect();
        made.sort_by_key(|dir| std::cmp::Reverse(dir.as_str().matches('/').count()));
        for dir in made {
            writer.remove_empty_dir(dir).map_err(|why| cannot_be(dir, "removed", &why))?;
        }
        Ok(())
    }
}

enum Failed {
    Commit(String),
    Stopped(Stopped),
}

impl From<Refusal> for Failed {
    fn from(refusal: Refusal) -> Failed {
        Failed::Stopped(Stopped::Refused(refusal))
    }
}

impl From<io::Error> for Failed {
    fn from(error: io::Error) -> Failed {
        Failed::Stopped(Stopped::Output(error))
    }
}

fn guarded(
    store: &Store<'_>,
    repo: &dyn SyncRepo,
    people: Option<&str>,
    run: impl FnOnce(&mut Journal<'_>) -> Result<bool, Failed>,
) -> Result<bool, Stopped> {
    let tree = repo.index_tree().map_err(git)?;
    let mut journal = Journal::new(store);
    let failed = match run(&mut journal) {
        Ok(has_committed) => return Ok(has_committed),
        Err(failed) => failed,
    };
    let put_back = match journal.put_back().and_then(|()| repo.reset_index(&tree).map_err(git)) {
        Ok(()) => {
            let but_for = people.map(|id| format!(" but for the person pages' commit {id}")).unwrap_or_default();
            format!("the store is as it was{but_for}")
        }
        Err(why) => format!("putting the store back failed too ({})", why.message()),
    };
    Err(match failed {
        Failed::Commit(said) => Refusal::new(
            RefusalCode::GateFailed,
            format!(
                "mechanical commit failed (pre-commit gate?), and {put_back}; fix what it names, then run `pinax sync` \
                 again:\n{}",
                said.trim()
            ),
        )
        .into(),
        Failed::Stopped(Stopped::Refused(refusal)) => {
            Refusal::new(refusal.code(), format!("sync stopped, and {put_back}: {}", refusal.message())).into()
        }
        Failed::Stopped(output) => output,
    })
}

fn refresh(
    plan: &Plan,
    store: &Store<'_>,
    repo: &dyn SyncRepo,
    owners: &Owners<'_>,
    people: Option<&str>,
    out: &mut dyn Write,
) -> Result<bool, Stopped> {
    guarded(store, repo, people, |journal| apply(plan, store, repo, owners, journal, out))
}

fn rename_people(
    plan: &Plan,
    store: &Store<'_>,
    repo: &dyn SyncRepo,
    owners: &Owners<'_>,
    out: &mut dyn Write,
) -> Result<Option<String>, Stopped> {
    if plan.renames(true).next().is_none() {
        return Ok(None);
    }
    let mut fixes = Journal::new(store);
    let committed = plan
        .fixes()
        .try_for_each(|(path, text)| fixes.put(&path, text).map_err(Stopped::from))
        .and_then(|()| commit_people(plan, store, repo, owners, out));
    fixes.put_back()?;
    committed.map(Some)
}

fn commit_people(
    plan: &Plan,
    store: &Store<'_>,
    repo: &dyn SyncRepo,
    owners: &Owners<'_>,
    out: &mut dyn Write,
) -> Result<String, Stopped> {
    guarded(store, repo, None, |journal| {
        if repo.has_staged().map_err(git)? {
            repo.reset_index("HEAD").map_err(git)?;
        }
        let renamed = rename(plan.renames(true), journal)?;
        repo.stage(&renamed).map_err(git)?;
        commit(Mechanical::PersonTag { old: plan.gap.from, new: CLI_VERSION }, repo, owners)?;
        writeln!(out, "committed {} person page(s)", renamed.len())?;
        Ok(true)
    })?;
    Ok(repo.head_id().map_err(git)?)
}

fn lacks_its_second_commit(repo: &dyn SyncRepo) -> Result<bool, Refusal> {
    let people = Mechanical::PersonTag { old: None, new: CLI_VERSION }.opening();
    let refresh = Mechanical::SyncRefresh { old: None, new: CLI_VERSION }.opening();
    Ok(repo.newest_subject(&[people.clone(), refresh]).map_err(git)?.starts_with(&people))
}

fn rename<'p>(renames: impl Iterator<Item = &'p Rename>, journal: &mut Journal<'_>) -> Result<Vec<RelPath>, Refusal> {
    renames.map(|rename| journal.put(&rename.path, rename.text.as_bytes()).map(|()| rename.path.clone())).collect()
}

fn commit(subject: Mechanical, repo: &dyn SyncRepo, owners: &Owners<'_>) -> Result<(), Failed> {
    (owners.judge)().map_err(Failed::Commit)?;
    match repo.commit(&mechanical(&subject.to_string())).map_err(git)? {
        Commit::Recorded => Ok(()),
        Commit::Refused(said) => Err(Failed::Commit(said)),
    }
}

// D-042
fn apply(
    plan: &Plan,
    store: &Store<'_>,
    repo: &dyn SyncRepo,
    owners: &Owners<'_>,
    journal: &mut Journal<'_>,
    out: &mut dyn Write,
) -> Result<bool, Failed> {
    let mut changed = rename(plan.renames(false), journal)?;
    for step in &plan.steps {
        match step.action {
            Action::Mkdir | Action::Rename => {}
            Action::Clear => {
                let text = store.files.read_text(&STORE_FILE).map_err(|why| cannot_be(&STORE_FILE, "read", &why))?;
                if let Some(cleared) = scaffold::cleared(&text) {
                    journal.put(&STORE_FILE, cleared.text.as_bytes())?;
                    changed.push(STORE_FILE);
                }
            }
            Action::Exclude => {
                let file = repo.exclude(&step.target).map_err(git)?;
                writeln!(out, "moved to {}: {}", file.display(), step.target)?;
            }
            Action::Remove => {
                let path = rel(&step.target);
                journal.remove(&path)?;
                changed.push(path);
            }
            Action::Fixed | Action::Create | Action::Replace => {
                let path = rel(&step.target);
                journal.put(&path, plan.template(&step.target).expect("a planned file is the template's"))?;
                changed.push(path);
            }
        }
    }
    let untracked = repo.untrack_ignored().map_err(git)?;
    let tracked = repo.tracked().map_err(git)?;
    let created = plan
        .steps
        .iter()
        .filter(|s| s.action == Action::Create && !s.target.starts_with(".agents/"))
        .map(|s| rel(&s.target))
        .filter(|p| !tracked.contains(p));
    for (path, text) in (owners.normalize)(tracked.iter().cloned().chain(created).collect())? {
        journal.put(&path, text.as_bytes())?;
        changed.push(path);
    }
    let mut seen = BTreeSet::new();
    changed.retain(|p| seen.insert(p.clone()));
    let staged: Vec<RelPath> = changed
        .iter()
        .filter(|p| tracked.contains(p) || !matches!(store.files.read_raw(p), Err(ReadError::Missing)))
        .cloned()
        .collect();
    repo.stage(&staged).map_err(git)?;
    for path in owners.generated {
        journal.note(path)?;
    }
    (owners.reindex)()?;
    if plan.steps.is_empty()
        && changed.is_empty()
        && untracked == 0
        && !repo.has_staged().map_err(git)?
        && !lacks_its_second_commit(repo)?
    {
        writeln!(out, "mechanical phase: nothing to do")?;
        return Ok(false);
    }
    let what = format!("pinax sync: mechanical refresh, {}", plan.gap);
    let entry = log::entry(store.clock.today(), &log::Message::new(&what)?);
    let log_path = log_path();
    let text = match store.files.read_text(&log_path) {
        Ok(text) => Some(text),
        Err(ReadError::Missing) => None,
        Err(why) => return Err(cannot_be(&log_path, "read", &why).into()),
    };
    journal.put(&log_path, log::insert(text.as_deref(), &entry).as_bytes())?;
    repo.stage(std::slice::from_ref(&log_path)).map_err(git)?;
    commit(Mechanical::SyncRefresh { old: plan.gap.from, new: CLI_VERSION }, repo, owners)?;
    let files = changed.len();
    writeln!(
        out,
        "committed mechanical refresh: {} template action(s), {files} file(s), {untracked} untracked",
        plan.steps.iter().filter(|step| step.action != Action::Rename).count()
    )?;
    Ok(true)
}

fn stamped(plan: &Plan, out: &mut dyn Write, notes: &mut dyn Write) -> io::Result<Synced> {
    if let Some(version) = plan.gap.from {
        writeln!(out, "store already stamped v{version}")?;
        return Ok(Synced::Current);
    }
    writeln!(notes, "NOT stamped — check the store with `pinax check`, then stamp it with `pinax version --stamp`:")?;
    writeln!(notes, "the store has never been stamped — its schema state is unknown")?;
    Ok(Synced::Unstamped)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use pinax_kernel::clock::StoppedClock;
    use pinax_kernel::store::MemoryStore;

    use std::path::PathBuf;

    use super::*;
    use crate::ports::{Change, State};
    use pinax_pages::schema::GITKEEP;

    use crate::sync_plan::{Gap, Step};
    use crate::version::STAMP;

    fn path(p: &str) -> RelPath {
        RelPath::new(p).expect("a path")
    }

    #[derive(Default)]
    struct Repo {
        head: RefCell<Vec<String>>,
        staged: RefCell<Vec<String>>,
        did: RefCell<Vec<String>>,
        refuse: Option<&'static str>,
        dirty: Vec<Change>,
    }

    impl Repo {
        fn did(&self, what: impl Into<String>) {
            self.did.borrow_mut().push(what.into());
        }
    }

    impl SyncRepo for Repo {
        fn has_head(&self) -> bool {
            true
        }

        fn changes(&self) -> Result<Vec<Change>, String> {
            Ok(self.dirty.clone())
        }

        fn head_holds(&self, _: &RelPath, _: &[u8]) -> bool {
            false
        }

        fn exclude(&self, line: &str) -> Result<PathBuf, String> {
            self.did(format!("exclude {line}"));
            Ok(PathBuf::from("/s/.git/info/exclude"))
        }

        fn tracked(&self) -> Result<Vec<RelPath>, String> {
            Ok(self.head.borrow().iter().map(|p| path(p)).collect())
        }

        fn untrack_ignored(&self) -> Result<usize, String> {
            Ok(0)
        }

        fn stage(&self, paths: &[RelPath]) -> Result<(), String> {
            self.staged.borrow_mut().extend(paths.iter().map(|p| p.as_str().to_owned()));
            Ok(())
        }

        fn has_staged(&self) -> Result<bool, String> {
            Ok(!self.staged.borrow().is_empty())
        }

        fn commit(&self, message: &str) -> Result<Commit, String> {
            self.did(format!("commit {}", message.lines().next().unwrap_or_default()));
            match self.refuse {
                Some(said) => Ok(Commit::Refused(said.to_owned())),
                None => Ok(Commit::Recorded),
            }
        }

        fn head_id(&self) -> Result<String, String> {
            Ok("0000a1".to_owned())
        }

        fn newest_subject(&self, _: &[String]) -> Result<String, String> {
            Ok(String::new())
        }

        fn index_tree(&self) -> Result<String, String> {
            Ok(self.staged.borrow().join("\0"))
        }

        fn reset_index(&self, tree: &str) -> Result<(), String> {
            self.did(format!("reset the index to [{}]", tree.replace('\0', ",")));
            *self.staged.borrow_mut() = tree.split('\0').filter(|p| !p.is_empty()).map(str::to_owned).collect();
            Ok(())
        }
    }

    fn run(repo: &Repo, plan: &Plan, files: &MemoryStore) -> (Result<Synced, String>, String, String) {
        let owners = Owners {
            hooks: &|| Ok(()),
            normalize: &|paths| {
                repo.did(format!("normalize {}", paths.iter().map(RelPath::as_str).collect::<Vec<_>>().join(",")));
                Ok(Vec::new())
            },
            reindex: &|| Ok(()),
            generated: &[],
            judge: &|| Ok(()),
            sends: &|_| repo.did("send"),
            warm: &|| repo.did("warm"),
        };
        let clock = StoppedClock::on("2026-01-15", 9);
        let store = Store { files, writer: files, clock: &clock, is_dir: &|_| false };
        let (mut out, mut notes) = (Vec::new(), Vec::new());
        let synced = sync(plan, &store, repo, &owners, &mut out, &mut notes).map_err(|stopped| match stopped {
            Stopped::Refused(refusal) => refusal.to_string(),
            Stopped::Output(error) => error.to_string(),
        });
        (synced, String::from_utf8(out).expect("UTF-8"), String::from_utf8(notes).expect("UTF-8"))
    }

    fn plan(from: Option<i64>, steps: &[(Action, &str)]) -> Plan {
        let template =
            vec![(path("goals/.gitkeep"), GITKEEP.as_bytes().to_vec()), (path("AGENTS.md"), b"a\n".to_vec())];
        let mut plan = Plan::make(Gap { from }, template, &MemoryStore::new(), &[], &|_| false, Vec::new());
        plan.steps =
            steps.iter().map(|(action, target)| Step { action: *action, target: (*target).to_owned() }).collect();
        plan
    }

    #[test]
    fn a_sync_writes_the_plan_commits_it_and_warms() {
        let repo = Repo { head: RefCell::new(vec!["projects/p.md".into(), "AGENTS.md".into()]), ..Repo::default() };
        let files = MemoryStore::new().with(path("log.md"), "# Log\n");
        let plan = plan(
            Some(23),
            &[(Action::Exclude, "drafts/"), (Action::Mkdir, "goals"), (Action::Create, "goals/.gitkeep")],
        );
        let (synced, out, _) = run(&repo, &plan, &files);
        assert_eq!(synced, Ok(Synced::Current));
        assert_eq!(
            out,
            "moved to /s/.git/info/exclude: drafts/\ncommitted mechanical refresh: 3 template action(s), 1 file(s), 0 \
             untracked\nstore already stamped v23\n"
        );
        assert_eq!(files.read_text(&path("goals/.gitkeep")).as_deref(), Ok(GITKEEP));
        assert_eq!(files.read_raw(&STAMP), Err(ReadError::Missing), "the stamp is not sync's to write");
        assert_eq!(
            files.read_text(&path("log.md")).as_deref(),
            Ok("# Log\n\n- 2026-01-15 — pinax sync: mechanical refresh, v23 → v23\n")
        );
        assert_eq!(
            *repo.did.borrow(),
            [
                "exclude drafts/",
                "normalize projects/p.md,AGENTS.md,goals/.gitkeep",
                "commit pinax sync: mechanical refresh (v23 → v23)",
                "send",
                "warm"
            ]
        );
        assert_eq!(*repo.staged.borrow(), ["goals/.gitkeep", "log.md"]);
    }

    #[test]
    fn a_refused_commit_puts_back_the_index_and_each_file_sync_touched() {
        let repo = Repo {
            head: RefCell::new(vec!["AGENTS.md".into(), "log.md".into()]),
            staged: RefCell::new(vec!["theirs.md".into()]),
            refuse: Some("the gate said no\n"),
            ..Repo::default()
        };
        let files = MemoryStore::new()
            .with(path("log.md"), "# Log\n")
            .with(path("AGENTS.md"), "old\n")
            .with(path(".agents/rules/mine.md"), "mine\n");
        let plan = plan(
            Some(23),
            &[
                (Action::Replace, "AGENTS.md"),
                (Action::Create, "goals/.gitkeep"),
                (Action::Remove, ".agents/rules/mine.md"),
            ],
        );
        let (synced, out, _) = run(&repo, &plan, &files);
        assert_eq!(
            synced,
            Err(
                "mechanical commit failed (pre-commit gate?), and the store is as it was; fix what it names, then run \
                 `pinax sync` again:\nthe gate said no"
                    .to_owned()
            )
        );
        assert_eq!(out, "");
        assert_eq!(files.read_raw(&path("goals/.gitkeep")), Err(ReadError::Missing));
        assert_eq!(files.read_text(&path("AGENTS.md")).as_deref(), Ok("old\n"));
        assert_eq!(files.read_text(&path("log.md")).as_deref(), Ok("# Log\n"));
        assert_eq!(files.read_text(&path(".agents/rules/mine.md")).as_deref(), Ok("mine\n"), "an untracked file too");
        assert_eq!(repo.did.borrow().last().map(String::as_str), Some("reset the index to [theirs.md]"));
        assert_eq!(*repo.staged.borrow(), ["theirs.md"]);
    }

    #[test]
    fn a_step_that_fails_after_the_first_write_puts_back_too() {
        let repo = Repo { head: RefCell::new(vec!["AGENTS.md".into()]), ..Repo::default() };
        let files = MemoryStore::new()
            .with(path("AGENTS.md"), "old\n")
            .with_unreadable(path(".agents/rules/mine.md"), "permission denied");
        let plan = plan(Some(23), &[(Action::Replace, "AGENTS.md"), (Action::Remove, ".agents/rules/mine.md")]);
        let (synced, _, _) = run(&repo, &plan, &files);
        assert_eq!(
            synced,
            Err("sync stopped, and the store is as it was: .agents/rules/mine.md: cannot be read (unreadable: permission denied)"
                .to_owned())
        );
        assert_eq!(files.read_text(&path("AGENTS.md")).as_deref(), Ok("old\n"));
        assert_eq!(repo.did.borrow().last().map(String::as_str), Some("reset the index to []"));
    }

    #[test]
    fn nothing_to_do_on_a_current_store_and_an_unstamped_one_is_left_unstamped() {
        let files = MemoryStore::new();
        let (synced, out, notes) = run(&Repo::default(), &plan(Some(23), &[]), &files);
        assert_eq!(
            (synced, out.as_str(), notes.as_str()),
            (Ok(Synced::Current), "mechanical phase: nothing to do\nstore already stamped v23\n", "")
        );
        let repo = Repo::default();
        let (synced, out, notes) = run(&repo, &plan(None, &[]), &files);
        assert_eq!(synced, Ok(Synced::Unstamped));
        assert_eq!(out, "mechanical phase: nothing to do\n");
        assert_eq!(
            notes,
            "NOT stamped — check the store with `pinax check`, then stamp it with `pinax version --stamp`:\nthe store has never been stamped — \
             its schema state is unknown\n"
        );
        assert_eq!(files.read_raw(&STAMP), Err(ReadError::Missing));
        assert_eq!(*repo.did.borrow(), ["normalize ", "warm"]);
    }

    #[test]
    fn a_dirty_tree_is_refused_before_anything_is_written() {
        let dirty = Change { index: State::Unchanged, worktree: State::Modified, path: path("a b.md") };
        let repo = Repo { dirty: vec![dirty], ..Repo::default() };
        let files = MemoryStore::new();
        let (synced, _, _) = run(&repo, &plan(Some(23), &[(Action::Create, "goals/.gitkeep")]), &files);
        assert!(synced.is_err_and(|why| why.ends_with(":\n   M a b.md")));
        assert_eq!(files.read_raw(&path("goals/.gitkeep")), Err(ReadError::Missing));
        assert!(repo.did.borrow().is_empty());
    }
}
