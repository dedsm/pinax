//! What `pinax sync` would do to a store (brain.py's `cmd_sync`, 13921–14029): the version it starts from, the plan
//! from the store to the current templates, the dry run that prints it, and the dirty check that refuses a tree with
//! changes of its own.

use std::collections::BTreeSet;
use std::fmt;

use pinax_commits::hooks::names;
use pinax_config::registry;
use pinax_config::scaffold::{self, STORE_FILE};
use pinax_encryption::fixed::{GITATTRIBUTES, GITIGNORE};
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};
use pinax_pages::schema::PERSONAL_FILE;

use crate::adopt::{Adoption, BRAIN_CONFIG};
use crate::ports::Change;
use crate::version::{CLI_VERSION, STAMP, Stamp, StoreVersion};

/// The oldest store format sync takes: an older store is brought to it by brain's own sync first.
pub const OLDEST: i64 = 22;

// brain's `MANUAL_FILES` and `MANUAL_DIRS`: canonical whole, replaced whenever they differ.
const MANUAL_FILES: [&str; 2] = ["AGENTS.md", "CLAUDE.md"];
const MANUAL_DIR: &str = ".agents/rules/";

/// The store versions a sync goes between: the stamp it starts from (none when the store was never stamped) and the
/// CLI's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gap {
    /// The store's stamp, when it has one.
    pub from: Option<i64>,
}

impl fmt::Display for Gap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.from {
            Some(from) => write!(f, "v{from} → v{CLI_VERSION}"),
            None => write!(f, "v? → v{CLI_VERSION}"),
        }
    }
}

/// The gap from the store at `version` to the CLI's, refused before anything is planned when the store is ahead of
/// the CLI or older than `OLDEST` (VersionSkew), or its stamp is still ciphertext.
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
            format!(
                "store is v{stamp}, and pinax sync starts at v{OLDEST} — bring it to v{OLDEST} with `brain sync` first"
            ),
        ));
    }
    Ok(Gap { from: stamp.to_i64() })
}

/// What a step of the plan does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// A fixed file (`.gitattributes`, `.gitignore`) rewritten to the CLI's bytes.
    Fixed,
    /// A line of the store's `.gitignore` the CLI's lacks, moved to the repository's info/exclude.
    Exclude,
    /// A template folder the store lacks, made.
    Mkdir,
    /// A template file the store lacks, written.
    Create,
    /// A manual file that differs from the template's, replaced.
    Replace,
    /// A manual rule file the template no longer has, removed.
    Remove,
    /// A brain file renamed as Pinax names it (`<brain's> → <Pinax's>`).
    Rename,
    /// pinax.toml rewritten without the names it is cleared of.
    Clear,
    /// A file whose generated regions brain opened, opened as Pinax opens them.
    Convert,
    /// Brain's hook shims replaced by Pinax's.
    Hooks,
    /// The git-crypt filter re-pointed at this machine's git-crypt.
    Filter,
    /// The activity cache rebuilt where Pinax keeps it.
    Cache,
}

impl Action {
    /// Its word in the dry run.
    pub fn name(self) -> &'static str {
        match self {
            Action::Fixed => "fixed",
            Action::Exclude => "exclude",
            Action::Mkdir => "mkdir",
            Action::Create => "create",
            Action::Replace => "replace",
            Action::Remove => "remove",
            Action::Rename => "rename",
            Action::Clear => "clear",
            Action::Convert => "convert",
            Action::Hooks => "hooks",
            Action::Filter => "filter",
            Action::Cache => "cache",
        }
    }
}

/// A step of the plan: its action and what it acts on (a store path, or for `Exclude` the `.gitignore` line).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// What it does.
    pub action: Action,
    /// The path, or the line it moves.
    pub target: String,
}

/// What a sync does to bring the store's mechanical files up to the CLI's templates, in brain's order: the fixed
/// files, the excluded lines, the template's folders and files by path, then the retired rule files. An adoption
/// renames brain's files first, and converts the regions brain opened, replaces the hooks, re-points the filter and
/// rebuilds the cache last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// The versions it goes between.
    pub gap: Gap,
    /// Its steps.
    pub steps: Vec<Step>,
    /// The adoption of a brain store, when it is one.
    pub adoption: Option<Adoption>,
    template: Vec<(RelPath, Vec<u8>)>,
}

fn is_manual(path: &str) -> bool {
    MANUAL_FILES.contains(&path) || path.starts_with(MANUAL_DIR)
}

fn fixed() -> [(RelPath, &'static str); 2] {
    [(RelPath::from_static(".gitattributes"), GITATTRIBUTES), (RelPath::from_static(".gitignore"), GITIGNORE)]
}

// As Python's `Path` orders: part by part.
fn parts(path: &str) -> Vec<&str> {
    path.split('/').collect()
}

fn ancestors(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/').map(move |(at, _)| &path[..at])
}

// brain's `_gitignore_extra`: the lines of the store's `.gitignore` that the template's lacks, blank lines aside.
fn gitignore_extra(text: &str) -> Vec<String> {
    let have: BTreeSet<&str> = GITIGNORE.lines().collect();
    text.lines().filter(|line| !line.trim().is_empty() && !have.contains(line)).map(str::to_owned).collect()
}

impl Plan {
    /// The plan for the store `files` holds, whose files git sees are `present` and whose folders on disk `is_dir`
    /// says, against `template` (every file of a new store: `init::files`), going over `gap`, adopting the store when
    /// `adoption` says it is brain's.
    pub fn make(
        gap: Gap,
        template: Vec<(RelPath, Vec<u8>)>,
        files: &dyn StoreFiles,
        present: &[RelPath],
        is_dir: &dyn Fn(&RelPath) -> bool,
        adoption: Option<Adoption>,
    ) -> Plan {
        let mut steps = Vec::new();
        let step = |action, target: &str| Step { action, target: target.to_owned() };
        let renamed_config = adoption.as_ref().is_some_and(|a| a.config);
        if let Some(adoption) = &adoption {
            for (from, to) in adoption.renames() {
                steps.push(step(Action::Rename, &format!("{from} → {to}")));
            }
        }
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
                // brain's configuration becomes it
                Err(ReadError::Missing) if renamed_config && rel == STORE_FILE => {}
                Err(ReadError::Missing) => steps.push(step(Action::Create, &path)),
                _ if is_manual(&path) && files.read_bytes(&rel).ok().as_deref() != Some(want) => {
                    steps.push(step(Action::Replace, &path));
                }
                _ => {}
            }
        }
        let shipped: BTreeSet<&str> = template.iter().map(|(path, _)| path.as_str()).collect();
        let mut retired: Vec<&RelPath> =
            present.iter().filter(|p| p.as_str().starts_with(MANUAL_DIR) && !shipped.contains(p.as_str())).collect();
        retired.sort_by(|a, b| parts(a.as_str()).cmp(&parts(b.as_str())));
        retired.dedup();
        steps.extend(retired.into_iter().map(|path| step(Action::Remove, path.as_str())));
        // an adoption's pinax.toml is brain's file until its renames are made
        let config = if renamed_config { BRAIN_CONFIG } else { STORE_FILE };
        if files.read_text(&config).is_ok_and(|text| scaffold::cleared(&text).is_some()) {
            let names = registry::CLEARED_OF_STORE.join(", ");
            steps.push(step(Action::Clear, &format!("{STORE_FILE} ({names}, no setting)")));
        }
        if let Some(adoption) = &adoption {
            steps.extend(adoption.converts.iter().map(|path| step(Action::Convert, path.as_str())));
            steps.push(step(Action::Hooks, &format!("{} (pinax's shims in place of brain's)", names())));
            steps.push(step(Action::Filter, "git-crypt (re-pointed at this machine's)"));
            steps.push(step(Action::Cache, ".git/pinax/ (the activity cache, rebuilt; .git/brain/ left as it is)"));
        }
        Plan { gap, steps, adoption, template }
    }

    /// The template's bytes for `path`.
    pub fn template(&self, path: &str) -> Option<&[u8]> {
        if let Some((_, text)) = fixed().into_iter().find(|(p, _)| p.as_str() == path) {
            return Some(text.as_bytes());
        }
        self.template.iter().find(|(p, _)| p.as_str() == path).map(|(_, bytes)| bytes.as_slice())
    }

    /// What `pinax sync --dry-run` prints.
    pub fn dry_run(&self) -> String {
        let mut text = match &self.adoption {
            Some(adoption) => format!("pinax sync (dry run, adopting brain v{}, {}):\n", adoption.from, self.gap),
            None => format!("pinax sync (dry run, {}):\n", self.gap),
        };
        if self.steps.is_empty() {
            text.push_str("  noop     template files all present and current\n");
        }
        for Step { action, target } in &self.steps {
            text.push_str(&format!("  {:8} {target}\n", action.name()));
        }
        if let Some(adoption) = &self.adoption {
            for moved in &adoption.moves {
                text.push_str(&format!("  machine  {moved}\n"));
            }
            text.push_str(
                "  then: normalize, reindex, untrack newly-ignored, commit with the stamp as one adoption commit\n",
            );
            return text;
        }
        // brain's "unless a judgment migration is pending": every judgment migration is below v22, which sync refuses.
        text.push_str(
            "  then: normalize, reindex, untrack newly-ignored, commit; stamp unless the store was never stamped\n",
        );
        text
    }

    /// Refuses a tree with changes of its own (DirtyTree): every change in `status` (untracked files are none) but a
    /// fixed file the plan rewrites, and a deleted `pinax.toml` or `PERSONAL.md` the plan puts back whose copy in HEAD is
    /// the template's (`head_holds`), which loses nothing (brain.py 14006–14029). Each is named as git names it.
    pub fn check_clean(&self, status: &[Change], head_holds: &dyn Fn(&RelPath, &[u8]) -> bool) -> Result<(), Refusal> {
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
        let dirty: Vec<String> = status
            .iter()
            .filter(|c| !(c.is_deletion() && recreated.contains(c.path.as_str())))
            .filter(|c| !rewritten.contains(c.path.as_str()))
            .map(ToString::to_string)
            .collect();
        if dirty.is_empty() {
            return Ok(());
        }
        Err(Refusal::new(
            RefusalCode::DirtyTree,
            format!(
                "store has uncommitted changes — commit yours first (pinax commit) so the sync commits stay tight and \
                 revertible; if they belong to another session, wait for it to commit:\n  {}",
                dirty.join("\n  ")
            ),
        ))
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::{MemoryStore, StoreWriter};

    use super::*;
    use crate::ports::State;

    // The folders a store whose files are `present` holds on disk.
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
        assert_eq!(gap(&stamped("22")).map(|g| g.to_string()), Ok("v22 → v23".to_owned()));
        assert_eq!(gap(&stamped("23")).map(|g| g.from), Ok(Some(23)));
        assert_eq!(gap(&StoreVersion::Unstamped).map(|g| g.to_string()), Ok("v? → v23".to_owned()));
        for (v, says) in [
            ("24", "store is v24, ahead of cli v23 — rebuild this machine first"),
            ("99999999999999999999", "store is v99999999999999999999, ahead of cli v23 — rebuild this machine first"),
            ("21", "store is v21, and pinax sync starts at v22 — bring it to v22 with `brain sync` first"),
            ("-1", "store is v-1, and pinax sync starts at v22 — bring it to v22 with `brain sync` first"),
        ] {
            let refused = gap(&stamped(v)).expect_err(v);
            assert_eq!((refused.code(), refused.message()), (RefusalCode::VersionSkew, says));
        }
        assert_eq!(gap(&StoreVersion::Locked).map_err(|r| r.code()), Err(RefusalCode::StoreLocked));
    }

    #[test]
    fn a_current_store_plans_nothing() {
        let (store, present) = current();
        let plan = Plan::make(Gap { from: Some(23) }, template(), &store, &present, &on_disk(&present), None);
        assert_eq!(said(&plan), Vec::<String>::new());
        assert!(plan.dry_run().contains("\n  noop     template files all present and current\n"));
    }

    #[test]
    fn each_action_in_brain_s_order() {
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
        let plan = Plan::make(Gap { from: Some(22) }, template(), &store, &present, &on_disk(&present), None);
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
            "pinax sync (dry run, v22 → v23):\n  fixed    .gitignore\n  exclude  drafts/\n  replace  AGENTS.md\n  \
             create   CLAUDE.md\n  mkdir    goals\n  create   goals/.gitkeep\n  remove   .agents/rules/old.md\n  then: \
             normalize, reindex, untrack newly-ignored, commit; stamp unless the store was never stamped\n"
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
        let plan = Plan::make(Gap { from: Some(23) }, template(), &store, &present, &on_disk(&present), None);
        let stub_in_head = |p: &RelPath, bytes: &[u8]| p.as_str() == "PERSONAL.md" && bytes == b"personal\n";
        let status = [change(" M", ".gitignore"), change("D ", "PERSONAL.md")];
        assert_eq!(plan.check_clean(&status, &stub_in_head), Ok(()));
        let status = [change(" D", "PERSONAL.md"), change(" D", "pinax.toml"), change("M ", "projects/café.md")];
        let refused = plan.check_clean(&status, &stub_in_head).expect_err("dirty");
        assert_eq!(refused.code(), RefusalCode::DirtyTree);
        assert!(refused.message().ends_with(":\n   D pinax.toml\n  M  projects/café.md"), "{}", refused.message());
    }
}
