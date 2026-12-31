use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use pinax_config::scaffold::{self, STORE_FILE};
use pinax_encryption::fixed::{GITATTRIBUTES, GITIGNORE};
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};
use pinax_pages::schema::PERSONAL_FILE;
use pinax_tasks::ports::TASKS;

use crate::manual;
use crate::ports::Change;
use crate::tasks_move::TASKS_BRANCH;
use crate::version::{Behind, Build, CLI_VERSION, STAMP, SYNCED, Stamp, StoreVersion, is_synced_by_newer};

pub const OLDEST: i64 = 23;

static AGENTS_OWN: [RelPath; 3] =
    [RelPath::from_static("CLAUDE.local.md"), RelPath::from_static("GEMINI.md"), PERSONAL_FILE];
const AGENTS_DIRS: [&str; 2] = [".agents/", ".claude/"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gap {
    pub from: Option<i64>,
}

impl Gap {
    pub fn is_behind(&self) -> bool {
        self.from.is_some_and(|from| from < CLI_VERSION)
    }
}

impl fmt::Display for Gap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.from {
            Some(from) => write!(f, "v{from} → v{CLI_VERSION}"),
            None => write!(f, "v? → v{CLI_VERSION}"),
        }
    }
}

pub fn refuse_newer(files: &dyn StoreFiles) -> Result<(), Refusal> {
    if is_synced_by_newer(files, &Build::running()) {
        return Err(Refusal::new(RefusalCode::VersionSkew, Behind::Pinax.to_string()));
    }
    Ok(())
}

pub fn gap(version: &StoreVersion) -> Result<Gap, Refusal> {
    let stamp = match version {
        StoreVersion::Stamped(stamp) => stamp,
        StoreVersion::Unstamped => return Ok(Gap { from: None }),
        StoreVersion::Locked => {
            return Err(Refusal::new(
                RefusalCode::StoreLocked,
                format!("{STAMP} is still ciphertext — run `pinax encrypt --unlock`"),
            ));
        }
    };
    if *stamp > Stamp::of(CLI_VERSION) {
        return Err(Refusal::new(
            RefusalCode::VersionSkew,
            format!("store is v{stamp}, ahead of cli v{CLI_VERSION} — rebuild this machine first"),
        ));
    }
    if *stamp < Stamp::of(OLDEST) {
        return Err(Refusal::new(
            RefusalCode::VersionSkew,
            format!("store is v{stamp}, and pinax sync starts at v{OLDEST}"),
        ));
    }
    Ok(Gap { from: stamp.to_i64() })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Fixed,
    Exclude,
    Mkdir,
    Create,
    Replace,
    Remove,
    Clear,
    Move,
    Stamp,
}

impl Action {
    pub fn is_of_the_format(self) -> bool {
        matches!(self, Action::Move | Action::Stamp)
    }

    pub fn name(self) -> &'static str {
        match self {
            Action::Fixed => "fixed",
            Action::Exclude => "exclude",
            Action::Mkdir => "mkdir",
            Action::Create => "create",
            Action::Replace => "replace",
            Action::Remove => "remove",
            Action::Clear => "clear",
            Action::Move => "move",
            Action::Stamp => "stamp",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub action: Action,
    pub target: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Manual,
    Synced,
    Coded,
    Fixed,
    Exclude,
    Mkdir,
    Missing,
    Clear,
    Move,
    Stamp,
}

impl Kind {
    fn of(step: &Step) -> Kind {
        match step.action {
            Action::Create | Action::Replace | Action::Remove => match RelPath::new(&step.target) {
                Ok(path) if path == SYNCED => Kind::Synced,
                Ok(path) if manual::is_manual(&path) => Kind::Manual,
                _ => Kind::Missing,
            },
            Action::Fixed => Kind::Fixed,
            Action::Exclude => Kind::Exclude,
            Action::Mkdir => Kind::Mkdir,
            Action::Clear => Kind::Clear,
            Action::Move => Kind::Move,
            Action::Stamp => Kind::Stamp,
        }
    }

    fn said(self, is_one: bool) -> &'static str {
        let (one, more) = match self {
            Kind::Manual => ("file of your agent's manual", "files of your agent's manual"),
            Kind::Synced => ("record Pinax keeps of its version", "records Pinax keeps of its version"),
            Kind::Coded => ("page, whose milestones get a code", "pages, whose milestones get a code"),
            Kind::Fixed => (
                "file that tells git what to encrypt and what to leave out",
                "files that tell git what to encrypt and what to leave out",
            ),
            Kind::Exclude => (
                "line you wrote in .gitignore, which moves to a file of this computer alone",
                "lines you wrote in .gitignore, which move to a file of this computer alone",
            ),
            Kind::Mkdir => ("folder that is missing", "folders that are missing"),
            Kind::Missing => ("file that is missing", "files that are missing"),
            Kind::Clear => (
                "file of settings, which loses what is no setting any more",
                "files of settings, which lose what is no setting any more",
            ),
            Kind::Move => (
                "branch of tasks, which become files of your brain",
                "branches of tasks, which become files of your brain",
            ),
            Kind::Stamp => ("mark of the form your brain has", "marks of the form your brain has"),
        };
        if is_one { one } else { more }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dirty(pub Vec<Change>);

impl From<Dirty> for Refusal {
    fn from(Dirty(changes): Dirty) -> Refusal {
        let changes: Vec<String> = changes.iter().map(ToString::to_string).collect();
        Refusal::new(
            RefusalCode::DirtyTree,
            format!(
                "store has uncommitted changes — commit yours first (pinax commit) so the sync commits stay tight and \
                 revertible; if they belong to another session, wait for it to commit:\n  {}",
                changes.join("\n  ")
            ),
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Codes {
    pub path: RelPath,
    pub text: String,
    pub given: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub gap: Gap,
    pub steps: Vec<Step>,
    pub codes: Vec<Codes>,
    template: Vec<(RelPath, Vec<u8>)>,
}

fn fixed() -> [(RelPath, &'static str); 2] {
    [(RelPath::from_static(".gitattributes"), GITATTRIBUTES), (RelPath::from_static(".gitignore"), GITIGNORE)]
}

fn parts(path: &str) -> Vec<&str> {
    path.split('/').collect()
}

fn ancestors(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/').map(move |(at, _)| &path[..at])
}

fn gitignore_extra(text: &str) -> Vec<String> {
    let have: BTreeSet<&str> = GITIGNORE.lines().collect();
    text.lines().filter(|line| !line.trim().is_empty() && !have.contains(line)).map(str::to_owned).collect()
}

impl Plan {
    pub fn make(
        gap: Gap,
        template: Vec<(RelPath, Vec<u8>)>,
        files: &dyn StoreFiles,
        present: &[RelPath],
        is_dir: &dyn Fn(&RelPath) -> bool,
        moves_the_tasks: bool,
    ) -> Plan {
        let step = |action, target: &str| Step { action, target: target.to_owned() };
        let mut steps = Vec::new();
        for (path, want) in fixed() {
            if files.read_raw(&path).ok().as_deref() != Some(want.as_bytes()) {
                steps.push(step(Action::Fixed, path.as_str()));
            }
        }
        if let Ok(have) = files.read_raw(&RelPath::from_static(".gitignore")) {
            let extra = gitignore_extra(&String::from_utf8_lossy(&have));
            steps.extend(extra.iter().map(|line| step(Action::Exclude, line)));
        }
        let fixed_paths: Vec<RelPath> = fixed().into_iter().map(|(path, _)| path).collect();
        let entries: BTreeSet<(Vec<&str>, Option<&[u8]>)> = template
            .iter()
            .filter(|(path, _)| !fixed_paths.contains(path))
            .flat_map(|(path, bytes)| {
                let dirs = ancestors(path.as_str()).map(|dir| (parts(dir), None));
                dirs.chain([(parts(path.as_str()), Some(bytes.as_slice()))])
            })
            .collect();
        for (path_parts, bytes) in entries {
            let path = path_parts.join("/");
            let Some(want) = bytes else {
                if !is_dir(&RelPath::new(&path).expect("a template's folder is a store path")) {
                    steps.push(step(Action::Mkdir, &path));
                }
                continue;
            };
            let rel = RelPath::new(&path).expect("a template's path is a store path");
            match files.read_raw(&rel) {
                Err(ReadError::Missing) => steps.push(step(Action::Create, &path)),
                _ if (manual::is_manual(&rel) || rel == SYNCED) && !manual::holds(files, &rel, want) => {
                    steps.push(step(Action::Replace, &path));
                }
                _ => {}
            }
        }
        let mut retired = manual::retired(&template, present);
        retired.sort_by(|a, b| parts(a.as_str()).cmp(&parts(b.as_str())));
        retired.dedup();
        steps.extend(retired.into_iter().map(|path| step(Action::Remove, path.as_str())));
        if let Some(cleared) = files.read_text(&STORE_FILE).ok().and_then(|text| scaffold::cleared(&text)) {
            let names = cleared.names.join(", ");
            steps.push(step(Action::Clear, &format!("{STORE_FILE} ({names}, no setting)")));
        }
        if moves_the_tasks {
            steps.push(step(Action::Move, &format!("{TASKS_BRANCH} → {TASKS}/")));
        }
        if gap.is_behind() {
            steps.push(step(Action::Stamp, STAMP.as_str()));
        }
        Plan { gap, steps, codes: Vec::new(), template }
    }

    pub fn giving(self, codes: Vec<Codes>) -> Plan {
        Plan { codes, ..self }
    }

    pub fn moves_tasks(&self) -> bool {
        self.steps.iter().any(|step| step.action == Action::Move)
    }

    pub fn template(&self, path: &str) -> Option<&[u8]> {
        if let Some((_, text)) = fixed().into_iter().find(|(p, _)| p.as_str() == path) {
            return Some(text.as_bytes());
        }
        self.template.iter().find(|(p, _)| p.as_str() == path).map(|(_, bytes)| bytes.as_slice())
    }

    pub fn dry_run(&self) -> String {
        let mut text = format!("pinax sync (dry run, {}):\n", self.gap);
        if self.steps.is_empty() {
            text.push_str("  noop     template files all present and current\n");
        }
        for Step { action, target } in &self.steps {
            text.push_str(&format!("  {:8} {target}\n", action.name()));
        }
        for Codes { path, given, .. } in &self.codes {
            text.push_str(&format!("  {:8} {path} ({given} milestones)\n", "codes"));
        }
        text.push_str("  then: normalize, reindex, untrack newly-ignored, commit\n");
        text
    }

    pub fn changes(&self) -> Vec<String> {
        let kinds = self.steps.iter().map(Kind::of).chain(self.codes.iter().map(|_| Kind::Coded));
        let mut counts: BTreeMap<Kind, usize> = BTreeMap::new();
        for kind in kinds {
            *counts.entry(kind).or_default() += 1;
        }
        counts.into_iter().map(|(kind, count)| format!("{count} {}", kind.said(count == 1))).collect()
    }

    pub fn to_check(&self, files: &dyn StoreFiles, present: &[RelPath]) -> Vec<RelPath> {
        let is_of_manual = |step: &Step| match step.action {
            Action::Remove => true,
            Action::Replace => step.target != SYNCED.as_str(),
            _ => false,
        };
        if !self.steps.iter().any(is_of_manual) {
            return Vec::new();
        }
        let is_own =
            |path: &&RelPath| AGENTS_DIRS.iter().any(|dir| path.as_str().starts_with(dir)) && !manual::is_manual(path);
        let is_there = |path: &&RelPath| match files.read_text(path) {
            Ok(text) => **path != PERSONAL_FILE || !text.trim().is_empty() && !manual::untouched_personal(&text),
            Err(error) => **path != PERSONAL_FILE && error != ReadError::Missing,
        };
        let own: BTreeSet<&RelPath> = present.iter().filter(is_own).chain(AGENTS_OWN.iter().filter(is_there)).collect();
        own.into_iter().cloned().collect()
    }

    pub fn check_clean(&self, status: &[Change], head_holds: &dyn Fn(&RelPath, &[u8]) -> bool) -> Result<(), Dirty> {
        let planned = |action: Action| self.steps.iter().filter(move |s| s.action == action).map(|s| s.target.as_str());
        let stubs = [STORE_FILE, PERSONAL_FILE];
        let recreated: BTreeSet<&str> = planned(Action::Create)
            .filter(|target| {
                stubs
                    .iter()
                    .find(|stub| stub.as_str() == *target)
                    .is_some_and(|stub| self.template(stub.as_str()).is_some_and(|bytes| head_holds(stub, bytes)))
            })
            .collect();
        let rewritten: BTreeSet<&str> = planned(Action::Fixed).collect();
        let dirty: Vec<Change> = status
            .iter()
            .filter(|c| !(c.is_deletion() && recreated.contains(c.path.as_str())))
            .filter(|c| !rewritten.contains(c.path.as_str()))
            .cloned()
            .collect();
        if dirty.is_empty() { Ok(()) } else { Err(Dirty(dirty)) }
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::{MemoryStore, StoreWriter};

    use super::*;
    use crate::ports::State;

    fn on_disk(present: &[RelPath]) -> impl Fn(&RelPath) -> bool {
        let dirs: BTreeSet<String> = present.iter().flat_map(|p| ancestors(p.as_str()).map(str::to_owned)).collect();
        move |dir| dirs.contains(dir.as_str())
    }

    fn path(p: &str) -> RelPath {
        RelPath::new(p).expect("a path")
    }

    fn template() -> Vec<(RelPath, Vec<u8>)> {
        [
            (".gitattributes", GITATTRIBUTES),
            (".gitignore", GITIGNORE),
            ("AGENTS.md", "agents\n"),
            ("CLAUDE.md", "claude\n"),
            (".agents/rules/a.md", "rule\n"),
            ("PERSONAL.md", "personal\n"),
            ("pinax.toml", "toml\n"),
            ("goals/.gitkeep", "keep\n"),
            ("goals-x/.gitkeep", "keep\n"),
        ]
        .into_iter()
        .map(|(p, t)| (path(p), t.as_bytes().to_vec()))
        .collect()
    }

    fn current() -> (MemoryStore, Vec<RelPath>) {
        let store = template().into_iter().fold(MemoryStore::new(), |store, (p, bytes)| store.with(p, bytes));
        (store, template().into_iter().map(|(p, _)| p).collect())
    }

    fn said(plan: &Plan) -> Vec<String> {
        plan.steps.iter().map(|s| format!("{} {}", s.action.name(), s.target)).collect()
    }

    #[test]
    fn the_gap_is_refused_past_either_bound() {
        let stamped = |v: &str| StoreVersion::Stamped(Stamp::parse(v).expect("a stamp"));
        assert_eq!(gap(&stamped("24")).map(|g| g.to_string()), Ok("v24 → v24".to_owned()));
        assert_eq!(gap(&stamped("24")).map(|g| g.from), Ok(Some(24)));
        assert_eq!(gap(&StoreVersion::Unstamped).map(|g| g.to_string()), Ok("v? → v24".to_owned()));
        for (v, says) in [
            ("25", "store is v25, ahead of cli v24 — rebuild this machine first"),
            ("99999999999999999999", "store is v99999999999999999999, ahead of cli v24 — rebuild this machine first"),
            ("22", "store is v22, and pinax sync starts at v23"),
            ("-1", "store is v-1, and pinax sync starts at v23"),
        ] {
            let refused = gap(&stamped(v)).expect_err(v);
            assert_eq!((refused.code(), refused.message()), (RefusalCode::VersionSkew, says));
        }
        assert_eq!(gap(&StoreVersion::Locked).map_err(|r| r.code()), Err(RefusalCode::StoreLocked));
    }

    #[test]
    fn a_current_store_plans_nothing() {
        let (store, present) = current();
        let plan = Plan::make(Gap { from: Some(24) }, template(), &store, &present, &on_disk(&present), false);
        assert_eq!(said(&plan), Vec::<String>::new());
        assert!(plan.dry_run().contains("\n  noop     template files all present and current\n"));
    }

    #[test]
    fn a_store_of_23_is_stamped_and_its_tasks_move_when_it_has_their_branch() {
        let (store, present) = current();
        let gap = || Gap { from: Some(23) };
        let plan = |has_branch| Plan::make(gap(), template(), &store, &present, &on_disk(&present), has_branch);
        assert_eq!(said(&plan(true)), ["move pinax-tasks → tasks/", "stamp .pinax-version"]);
        assert_eq!(said(&plan(false)), ["stamp .pinax-version"]);
        assert_eq!((plan(true).moves_tasks(), plan(false).moves_tasks()), (true, false));
        let unstamped = Plan::make(Gap { from: None }, template(), &store, &present, &on_disk(&present), true);
        assert_eq!(said(&unstamped), ["move pinax-tasks → tasks/"], "no step stamps a store that never was");
    }

    #[test]
    fn each_action_in_its_order() {
        let (store, mut present) = current();
        let store = store
            .with(path(".gitignore"), format!("{GITIGNORE}\ndrafts/\n  \n"))
            .with(path("AGENTS.md"), "edited\n")
            .with(path("pinax.toml"), "mine\n")
            .with(path(".agents/rules/old.md"), "old\n");
        store.remove(&path("CLAUDE.md")).expect("removed");
        store.remove(&path("goals/.gitkeep")).expect("removed");
        present.retain(|p| !["CLAUDE.md", "goals/.gitkeep"].contains(&p.as_str()));
        present.push(path(".agents/rules/old.md"));
        let plan = Plan::make(Gap { from: Some(24) }, template(), &store, &present, &on_disk(&present), false);
        assert_eq!(
            said(&plan),
            [
                "fixed .gitignore",
                "exclude drafts/",
                "replace AGENTS.md",
                "create CLAUDE.md",
                "mkdir goals",
                "create goals/.gitkeep",
                "remove .agents/rules/old.md"
            ],
            "pinax.toml is the owner's once there; a folder sorts before its sibling with a longer name"
        );
        assert_eq!(
            plan.dry_run(),
            "pinax sync (dry run, v24 → v24):\n  fixed    .gitignore\n  exclude  drafts/\n  replace  AGENTS.md\n  \
             create   CLAUDE.md\n  mkdir    goals\n  create   goals/.gitkeep\n  remove   .agents/rules/old.md\n  then: \
             normalize, reindex, untrack newly-ignored, commit\n"
        );
    }

    fn change(state: &str, path_text: &str) -> Change {
        let side = |c: char| State::ALL.into_iter().find(|s| s.letter() == c).expect("a letter");
        let mut letters = state.chars();
        let (index, worktree) = (side(letters.next().expect("X")), side(letters.next().expect("Y")));
        Change { index, worktree, path: path(path_text) }
    }

    #[test]
    fn the_dirty_check_passes_untracked_files_fixed_files_and_a_template_stub_alone() {
        let (store, mut present) = current();
        let store = store.with(path(".gitignore"), "mine\n");
        store.remove(&path("PERSONAL.md")).expect("removed");
        store.remove(&path("pinax.toml")).expect("removed");
        present.retain(|p| !["PERSONAL.md", "pinax.toml"].contains(&p.as_str()));
        let plan = Plan::make(Gap { from: Some(24) }, template(), &store, &present, &on_disk(&present), false);
        let stub_in_head = |p: &RelPath, bytes: &[u8]| p.as_str() == "PERSONAL.md" && bytes == b"personal\n";
        let status = [change(" M", ".gitignore"), change("D ", "PERSONAL.md")];
        assert_eq!(plan.check_clean(&status, &stub_in_head), Ok(()));
        let status = [change(" D", "PERSONAL.md"), change(" D", "pinax.toml"), change("M ", "projects/café.md")];
        let refused = Refusal::from(plan.check_clean(&status, &stub_in_head).expect_err("dirty"));
        assert_eq!(refused.code(), RefusalCode::DirtyTree);
        assert!(refused.message().ends_with(":\n   D pinax.toml\n  M  projects/café.md"), "{}", refused.message());
    }
}
