//! `pinax sync` run on a store (brain.py's `cmd_sync`, 13996–14109; the put-back, `_sync_put_back`, 14112–14131;
//! the stamp, `_sync_stamp`, 14134–14153): the plan applied, the pages normalized, the newly ignored files
//! untracked, the generated files rebuilt from the staged tree, one mechanical commit, then the stamp in a second.
//! Either phase that fails once it has written anything puts back what it changed: the index as it was, and each
//! file it wrote or removed as it was, the folders it made removed.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};

use pinax_capture::log;
use pinax_config::scaffold::{self, STORE_FILE};
use pinax_kernel::clock::Clock;
use pinax_kernel::message::{Mechanical, mechanical};
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles, StoreWriter, log_path};

use crate::adopt::{Adoption, convert};
use crate::init::cannot_be;
use crate::ports::{Commit, SyncRepo};
use crate::stamp;
use crate::sync_plan::{Action, Plan};
use crate::version::{CLI_VERSION, STAMP};

/// The steps of a sync that other contexts own; the composition root wires each.
pub struct Owners<'a, 'o> {
    /// The commit gate is installed, or the refusal that says it is not (the Commits context's).
    pub hooks: &'a dyn Fn() -> Result<(), Refusal>,
    /// The pages among these files normalized from the clock and their empty `.gitkeep`s filled, as the Pages
    /// context's normalize of a whole store does (brain's fill reads only `.md` files, so fills none): each file's
    /// new text, which sync writes.
    pub normalize: &'a dyn Fn(Vec<RelPath>) -> Result<Vec<(RelPath, String)>, Refusal>,
    /// The generated files rebuilt from the staged tree, written and staged (the Commits context's reindex_staged).
    pub reindex: &'a dyn Fn() -> Result<(), Refusal>,
    /// The files `reindex` may write.
    pub generated: &'a [RelPath],
    /// The activity cache's full build; its failure is health's to report.
    pub warm: &'a dyn Fn(),
    /// What an adoption changes outside the working tree, which other contexts own; none outside an adoption.
    pub adopt: Option<Adopt<'o>>,
}

/// A change outside the working tree an adoption makes: what it says once the adoption is committed, and how to put
/// it back when the adoption stops.
pub struct Outside<'a> {
    /// Its line on stdout, none when it changed nothing.
    pub said: Option<String>,
    /// Puts back what it changed.
    pub undo: Box<dyn FnOnce() -> Result<(), Refusal> + 'a>,
}

/// The changes outside the working tree an adoption makes, each put back by itself when it fails part way.
pub struct Adopt<'a> {
    /// Brain's hook shims replaced by Pinax's and checked (the Commits context's).
    pub hooks: &'a dyn Fn() -> Result<Outside<'a>, Refusal>,
    /// The git-crypt filter re-pointed at this machine's git-crypt (the Encryption context's).
    pub filter: &'a dyn Fn() -> Result<Outside<'a>, Refusal>,
}

/// How a sync that ran ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Synced {
    /// The store is stamped at the CLI's version.
    Current,
    /// The store was never stamped, so sync left it so and said why.
    Unstamped,
}

impl Synced {
    /// The run's exit status: 0 when the store is current, 1 when it was left unstamped (brain's `_sync_stamp`).
    pub fn exit_status(self) -> u8 {
        match self {
            Synced::Current => 0,
            Synced::Unstamped => 1,
        }
    }
}

/// Why a sync stopped.
#[derive(Debug)]
pub enum Stopped {
    /// A refusal, with the store as the refusal says.
    Refused(Refusal),
    /// What sync says could not be written.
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

/// The store a sync runs on, and where it says what it did.
pub struct Store<'a> {
    /// Its working tree.
    pub files: &'a dyn StoreFiles,
    /// The writing of its working tree.
    pub writer: &'a dyn StoreWriter,
    /// The clock the log entry is dated by.
    pub clock: &'a dyn Clock,
    /// Whether a folder of its working tree is there.
    pub is_dir: &'a dyn Fn(&RelPath) -> bool,
}

/// Runs `plan` on `store`: refused before anything is written when the repository has no commit, its gate is not
/// installed or its tree has changes of its own; a phase that fails after that puts back what it changed. What it did
/// is said on `out`, why it did not stamp on `notes`.
pub fn sync(
    plan: &Plan,
    store: &Store<'_>,
    repo: &dyn SyncRepo,
    owners: &Owners<'_, '_>,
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
    // brain's shims are the adoption's to replace, which checks Pinax's once they are there; without its owners
    // nothing replaces them, so the hooks are checked first
    if plan.adoption.is_none() || owners.adopt.is_none() {
        (owners.hooks)()?;
    }
    plan.check_clean(&repo.changes().map_err(git)?, &|path, bytes| repo.head_holds(path, bytes))?;
    if let Some(adoption) = &plan.adoption {
        let Some(adopt) = &owners.adopt else {
            return Err(Refusal::new(
                RefusalCode::BadValue,
                "a brain store is adopted only with the adoption's owners",
            )
            .into());
        };
        let said = guarded(Phase::Refresh, store, repo, |journal| {
            apply(plan, store, repo, owners, journal, out, Some((adoption, adopt)))
        })?;
        for line in said {
            writeln!(out, "{line}")?;
        }
        writeln!(out, "stamped v{CLI_VERSION} — store is current")?;
        for moved in &adoption.moves {
            writeln!(out, "move by hand: {moved}")?;
        }
        (owners.warm)();
        return Ok(Synced::Current);
    }
    refresh(plan, store, repo, owners, out)?;
    let synced = stamp(plan, store, repo, out, notes)?;
    (owners.warm)();
    Ok(synced)
}

// What git said when a step failed.
fn git(why: String) -> Refusal {
    Refusal::new(RefusalCode::BadValue, why)
}

fn rel(target: &str) -> RelPath {
    RelPath::new(target).expect("a planned path is a store path")
}

// What a phase wrote or removed in the working tree, each file as it was before the phase first touched it (none:
// not there), the folders it made, and how to put back what it changed outside the working tree, so the phase can be
// put back.
struct Journal<'s, 'o> {
    store: &'s Store<'s>,
    before: BTreeMap<RelPath, Option<Vec<u8>>>,
    made: BTreeSet<RelPath>,
    outside: Vec<Box<dyn FnOnce() -> Result<(), Refusal> + 'o>>,
}

impl<'s, 'o> Journal<'s, 'o> {
    fn new(store: &'s Store<'s>) -> Journal<'s, 'o> {
        Journal { store, before: BTreeMap::new(), made: BTreeSet::new(), outside: Vec::new() }
    }

    fn now(&self, path: &RelPath) -> Result<Option<Vec<u8>>, Refusal> {
        match self.store.files.read_raw(path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(ReadError::Missing) => Ok(None),
            Err(why) => Err(cannot_be(path, "read", &why)),
        }
    }

    // Kept from before the file's first change: what it was, and the folders a new one's write makes.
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

    // A file another step may write.
    fn note(&mut self, path: &RelPath) -> Result<(), Refusal> {
        let before = self.now(path)?;
        self.keep(path, before);
        Ok(())
    }

    // A file there is replaced (in one step, its mode kept, never through a link), which changes nothing when it
    // fails; a new one written, which may leave part of it.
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

    // A file still as it was is left alone (a write refused before it began changed nothing); the folders go deepest
    // first, each only once empty. What changed outside the working tree goes back first, last change first, each
    // tried whatever the one before it did: the files are put back even when one of them fails, and the first
    // failure is said.
    fn put_back(&mut self) -> Result<(), Refusal> {
        let mut first = None;
        while let Some(undo) = self.outside.pop() {
            if let Err(why) = undo() {
                first.get_or_insert(why);
            }
        }
        let files = self.put_files_back();
        first.map_or(files, Err)
    }

    fn put_files_back(&self) -> Result<(), Refusal> {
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

// How a phase failed.
enum Failed {
    // Its commit was refused: what git said.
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

// Which phase: its commit's name, and what putting it back restores.
#[derive(Clone, Copy)]
enum Phase {
    Refresh,
    Stamp,
}

// Runs a phase from the index as it is now; when it fails, the index and each file it touched are put back, and the
// refusal says whether they were.
fn guarded<'o, T>(
    phase: Phase,
    store: &Store<'_>,
    repo: &dyn SyncRepo,
    run: impl FnOnce(&mut Journal<'_, 'o>) -> Result<T, Failed>,
) -> Result<T, Stopped> {
    let tree = repo.index_tree().map_err(git)?;
    let mut journal = Journal::new(store);
    let failed = match run(&mut journal) {
        Ok(done) => return Ok(done),
        Err(failed) => failed,
    };
    let what = match phase {
        Phase::Refresh => "the store",
        Phase::Stamp => "the stamp",
    };
    let put_back = match journal.put_back().and_then(|()| repo.reset_index(&tree).map_err(git)) {
        Ok(()) => format!("{what} is as it was"),
        Err(why) => format!("putting {what} back failed too ({})", why.message()),
    };
    Err(match failed {
        Failed::Commit(said) => {
            let commit = match phase {
                Phase::Refresh => "mechanical commit",
                Phase::Stamp => "stamp commit",
            };
            Refusal::new(
                RefusalCode::GateFailed,
                format!(
                    "{commit} failed (pre-commit gate?), and {put_back}; fix what it names, then run `pinax sync` \
                     again:\n{}",
                    said.trim()
                ),
            )
            .into()
        }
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
    owners: &Owners<'_, '_>,
    out: &mut dyn Write,
) -> Result<(), Stopped> {
    guarded(Phase::Refresh, store, repo, |journal| apply(plan, store, repo, owners, journal, out, None)).map(drop)
}

// Runs the plan's steps, then the normalize, the staging, the reindex, the log entry and the commit: an adoption's
// with the stamp written last in the same commit. What an adoption changed outside the working tree is said once it
// is committed: the lines, the filter's first.
fn apply<'o>(
    plan: &Plan,
    store: &Store<'_>,
    repo: &dyn SyncRepo,
    owners: &Owners<'_, '_>,
    journal: &mut Journal<'_, 'o>,
    out: &mut dyn Write,
    adopting: Option<(&Adoption, &Adopt<'o>)>,
) -> Result<Vec<String>, Failed> {
    let mut changed: Vec<RelPath> = Vec::new();
    let (mut hooks_said, mut filter_said) = (None, None);
    for (from, to) in adopting.iter().flat_map(|(adoption, _)| adoption.renames()) {
        // the stamp is written last
        if to != STAMP {
            let bytes = journal.now(&from)?.ok_or_else(|| cannot_be(&from, "read", &ReadError::Missing))?;
            journal.put(&to, &bytes)?;
            changed.push(to);
        }
        journal.remove(&from)?;
        changed.push(from);
    }
    for step in &plan.steps {
        match step.action {
            // A folder is made with the first file written in it; the cache is rebuilt once the store is synced.
            // the renames, the plan's first steps, are done above from the adoption's own paths
            Action::Mkdir | Action::Cache | Action::Rename => {}
            Action::Clear => {
                let text = store.files.read_text(&STORE_FILE).map_err(|why| cannot_be(&STORE_FILE, "read", &why))?;
                if let Some(text) = scaffold::cleared(&text) {
                    journal.put(&STORE_FILE, text.as_bytes())?;
                    changed.push(STORE_FILE);
                }
            }
            Action::Convert => {
                let path = rel(&step.target);
                let text = store.files.read_text(&path).map_err(|why| cannot_be(&path, "read", &why))?;
                if let Some(text) = convert(&text) {
                    journal.put(&path, text.as_bytes())?;
                    changed.push(path);
                }
            }
            Action::Hooks | Action::Filter => {
                let Some((_, adopt)) = adopting else { continue };
                let outside = if step.action == Action::Hooks { (adopt.hooks)()? } else { (adopt.filter)()? };
                journal.outside.push(outside.undo);
                if step.action == Action::Hooks {
                    hooks_said = outside.said;
                } else {
                    filter_said = outside.said;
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
    // Untracked first (brain normalizes first): a file the ignore rules now cover is neither rewritten nor staged.
    let untracked = repo.untrack_ignored().map_err(git)?;
    // Only what git tracks: an untracked draft is someone's work in progress, never rewritten or staged. The files
    // sync created are normalized too, so a second sync finds nothing to do; a rule file's frontmatter is no page's.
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
    // A removed file git never tracked has nothing to stage.
    let staged: Vec<RelPath> = changed
        .iter()
        .filter(|p| tracked.contains(p) || !matches!(store.files.read_raw(p), Err(ReadError::Missing)))
        .cloned()
        .collect();
    repo.stage(&staged).map_err(git)?;
    for path in owners.generated {
        journal.note(path)?;
    }
    // From the staged tree: the working tree's would list the untracked drafts.
    (owners.reindex)()?;
    if plan.steps.is_empty() && changed.is_empty() && untracked == 0 && !repo.has_staged().map_err(git)? {
        writeln!(out, "mechanical phase: nothing to do")?;
        return Ok(Vec::new());
    }
    let what = match adopting {
        Some((adoption, _)) => format!("pinax sync: adopt brain v{}, {}", adoption.from, plan.gap),
        None => format!("pinax sync: mechanical refresh, {}", plan.gap),
    };
    let entry = log::entry(store.clock.today(), &log::Message::new(&what)?);
    let log_path = log_path();
    let text = match store.files.read_text(&log_path) {
        Ok(text) => Some(text),
        Err(ReadError::Missing) => None,
        Err(why) => return Err(cannot_be(&log_path, "read", &why).into()),
    };
    journal.put(&log_path, log::insert(text.as_deref(), &entry).as_bytes())?;
    repo.stage(std::slice::from_ref(&log_path)).map_err(git)?;
    let subject = match adopting {
        Some((adoption, _)) => {
            journal.put(&STAMP, stamp::text().as_bytes())?;
            repo.stage(std::slice::from_ref(&STAMP)).map_err(git)?;
            changed.push(STAMP);
            Mechanical::SyncAdopt { old: adoption.from, new: CLI_VERSION }
        }
        None => Mechanical::SyncRefresh { old: plan.gap.from, new: CLI_VERSION },
    };
    if let Commit::Refused(said) = repo.commit(&mechanical(&subject.to_string())).map_err(git)? {
        return Err(Failed::Commit(said));
    }
    let files = changed.len();
    match adopting {
        Some((adoption, _)) => writeln!(
            out,
            "committed adoption of brain v{}: {} step(s), {files} file(s), {untracked} untracked",
            adoption.from,
            plan.steps.len()
        )?,
        None => writeln!(
            out,
            "committed mechanical refresh: {} template action(s), {files} file(s), {untracked} untracked",
            plan.steps.len()
        )?,
    }
    Ok(filter_said.into_iter().chain(hooks_said).collect())
}

// Stamped only when the CLI can vouch for the whole gap: an unstamped store's provenance is unknown.
fn stamp(
    plan: &Plan,
    store: &Store<'_>,
    repo: &dyn SyncRepo,
    out: &mut dyn Write,
    notes: &mut dyn Write,
) -> Result<Synced, Stopped> {
    match plan.gap.from {
        None => {
            writeln!(
                notes,
                "NOT stamped — check the store with `pinax check`, then stamp it with `pinax version --stamp`:"
            )?;
            writeln!(notes, "the store has never been stamped — its schema state is unknown")?;
            return Ok(Synced::Unstamped);
        }
        Some(CLI_VERSION) => {
            writeln!(out, "store already stamped v{CLI_VERSION}")?;
            return Ok(Synced::Current);
        }
        Some(_) => {}
    }
    guarded(Phase::Stamp, store, repo, |journal| {
        journal.put(&STAMP, stamp::text().as_bytes())?;
        repo.stage(std::slice::from_ref(&STAMP)).map_err(git)?;
        let message = mechanical(&Mechanical::SyncStamp { version: CLI_VERSION }.to_string());
        if let Commit::Refused(said) = repo.commit(&message).map_err(git)? {
            return Err(Failed::Commit(said));
        }
        Ok(())
    })?;
    writeln!(out, "stamped v{CLI_VERSION} — store is current")?;
    Ok(Synced::Current)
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
        run_adopting(repo, plan, files, None)
    }

    fn run_adopting(
        repo: &Repo,
        plan: &Plan,
        files: &MemoryStore,
        adopt: Option<Adopt<'_>>,
    ) -> (Result<Synced, String>, String, String) {
        let owners = Owners {
            hooks: &|| Ok(()),
            normalize: &|paths| {
                repo.did(format!("normalize {}", paths.iter().map(RelPath::as_str).collect::<Vec<_>>().join(",")));
                Ok(Vec::new())
            },
            reindex: &|| Ok(()),
            generated: &[],
            warm: &|| repo.did("warm"),
            adopt,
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
        let mut plan = Plan::make(Gap { from }, template, &MemoryStore::new(), &[], &|_| false, None);
        plan.steps =
            steps.iter().map(|(action, target)| Step { action: *action, target: (*target).to_owned() }).collect();
        plan
    }

    #[test]
    fn a_sync_writes_the_plan_commits_it_then_stamps_and_warms() {
        let repo = Repo { head: RefCell::new(vec!["projects/p.md".into(), "AGENTS.md".into()]), ..Repo::default() };
        let files = MemoryStore::new().with(path("log.md"), "# Log\n");
        let plan = plan(
            Some(22),
            &[(Action::Exclude, "drafts/"), (Action::Mkdir, "goals"), (Action::Create, "goals/.gitkeep")],
        );
        let (synced, out, _) = run(&repo, &plan, &files);
        assert_eq!(synced, Ok(Synced::Current));
        assert_eq!(
            out,
            "moved to /s/.git/info/exclude: drafts/\ncommitted mechanical refresh: 3 template action(s), 1 file(s), 0 \
             untracked\nstamped v23 — store is current\n"
        );
        assert_eq!(files.read_text(&path("goals/.gitkeep")).as_deref(), Ok(GITKEEP));
        assert_eq!(files.read_text(&STAMP).as_deref(), Ok("23\n"));
        assert_eq!(
            files.read_text(&path("log.md")).as_deref(),
            Ok("# Log\n\n- 2026-01-15 — pinax sync: mechanical refresh, v22 → v23\n")
        );
        assert_eq!(
            *repo.did.borrow(),
            [
                "exclude drafts/",
                "normalize projects/p.md,AGENTS.md,goals/.gitkeep",
                "commit pinax sync: mechanical refresh (v22 → v23)",
                "commit pinax sync: stamp v23",
                "warm"
            ]
        );
        assert_eq!(*repo.staged.borrow(), ["goals/.gitkeep", "log.md", ".pinax-version"]);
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
            Some(22),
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
        let plan = plan(Some(22), &[(Action::Replace, "AGENTS.md"), (Action::Remove, ".agents/rules/mine.md")]);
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

    fn adoption_plan(files: &MemoryStore) -> Plan {
        let adoption = crate::adopt::Adoption::read(Gap { from: Some(22) }, files, &[], Vec::new()).expect("brain's");
        Plan::make(Gap { from: Some(22) }, Vec::new(), files, &[], &|_| false, Some(adoption))
    }

    #[test]
    fn an_adoption_is_one_commit_with_the_stamp_and_says_what_it_changed_outside_the_tree() {
        let repo = Repo { head: RefCell::new(vec!["brain.toml".into(), ".brain-version".into()]), ..Repo::default() };
        let files = MemoryStore::new()
            .with(path("brain.toml"), "# mine\n")
            .with(crate::version::BRAIN_STAMP, "22\n")
            .with(path("log.md"), "# Log\n");
        let said = |line: &'static str| move || Ok(Outside { said: Some(line.to_owned()), undo: Box::new(|| Ok(())) });
        let (hooks, filter) = (said("hooks installed"), said("filter re-pointed"));
        let (synced, out, _) =
            run_adopting(&repo, &adoption_plan(&files), &files, Some(Adopt { hooks: &hooks, filter: &filter }));
        assert_eq!(synced, Ok(Synced::Current));
        assert!(
            out.ends_with(
                " step(s), 6 file(s), 0 untracked\nfilter re-pointed\nhooks installed\nstamped v23 — store is current\n"
            ),
            "{out}"
        );
        assert_eq!(files.read_text(&path("pinax.toml")).as_deref(), Ok("# mine\n"));
        assert_eq!(files.read_raw(&path("brain.toml")), Err(ReadError::Missing));
        assert_eq!(files.read_text(&STAMP).as_deref(), Ok("23\n"));
        assert_eq!(
            *repo.did.borrow(),
            ["normalize brain.toml,.brain-version", "commit pinax sync: adopt brain v22 (v22 → v23)", "warm"]
        );
        assert_eq!(repo.staged.borrow().last().map(String::as_str), Some(".pinax-version"), "the stamp is staged last");
    }

    #[test]
    fn an_adoption_without_its_owners_checks_the_hooks_as_any_sync_does() {
        let repo = Repo::default();
        let files = MemoryStore::new().with(crate::version::BRAIN_STAMP, "22\n").with(path("log.md"), "# Log\n");
        let owners = Owners {
            hooks: &|| Err(Refusal::new(RefusalCode::BadValue, "brain's hooks")),
            normalize: &|_| Ok(Vec::new()),
            reindex: &|| Ok(()),
            generated: &[],
            warm: &|| {},
            adopt: None,
        };
        let clock = StoppedClock::on("2026-01-15", 9);
        let store = Store { files: &files, writer: &files, clock: &clock, is_dir: &|_| false };
        let synced = sync(&adoption_plan(&files), &store, &repo, &owners, &mut Vec::new(), &mut Vec::new());
        assert!(matches!(synced, Err(Stopped::Refused(refusal)) if refusal.to_string().contains("brain's hooks")));
        assert!(repo.did.borrow().is_empty());
        let owners = Owners { hooks: &|| Ok(()), ..owners };
        let synced = sync(&adoption_plan(&files), &store, &repo, &owners, &mut Vec::new(), &mut Vec::new());
        assert!(matches!(synced, Err(Stopped::Refused(refusal)) if refusal.to_string().contains("adoption's owners")));
        assert!(repo.did.borrow().is_empty(), "never run as a refresh");
    }

    #[test]
    fn a_refused_adoption_puts_back_what_it_changed_outside_the_tree_too() {
        let repo = Repo { refuse: Some("no"), ..Repo::default() };
        let files = MemoryStore::new().with(crate::version::BRAIN_STAMP, "22\n").with(path("log.md"), "# Log\n");
        let undone = RefCell::new(Vec::new());
        let changed = |what: &'static str| {
            let undone = &undone;
            move || {
                Ok(Outside {
                    said: None,
                    undo: Box::new(move || {
                        undone.borrow_mut().push(what);
                        Ok(())
                    }),
                })
            }
        };
        let (hooks, filter) = (changed("hooks"), changed("filter"));
        let (synced, _, _) =
            run_adopting(&repo, &adoption_plan(&files), &files, Some(Adopt { hooks: &hooks, filter: &filter }));
        assert!(synced.is_err_and(|why| {
            why.starts_with("mechanical commit failed (pre-commit gate?), and the store is as it was")
        }));
        assert_eq!(*undone.borrow(), ["filter", "hooks"], "last change first");
        assert_eq!(files.read_text(&crate::version::BRAIN_STAMP).as_deref(), Ok("22\n"));
        assert_eq!(files.read_raw(&STAMP), Err(ReadError::Missing));
    }

    #[test]
    fn a_dirty_tree_is_refused_before_anything_is_written() {
        let dirty = Change { index: State::Unchanged, worktree: State::Modified, path: path("a b.md") };
        let repo = Repo { dirty: vec![dirty], ..Repo::default() };
        let files = MemoryStore::new();
        let (synced, _, _) = run(&repo, &plan(Some(22), &[(Action::Create, "goals/.gitkeep")]), &files);
        assert!(synced.is_err_and(|why| why.ends_with(":\n   M a b.md")));
        assert_eq!(files.read_raw(&path("goals/.gitkeep")), Err(ReadError::Missing));
        assert!(repo.did.borrow().is_empty());
    }
}
