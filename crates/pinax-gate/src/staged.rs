//! The check of the staged tree, the commit gate (brain.py 3109–3342, `cmd_check` with `--staged`; 3438–3450).
//!
//! The gate judges what the commit records, never the working file another session may have moved on since it was
//! staged. Its snapshot (`Snapshot`) is read once from the StagedTree port, failing closed: the paths the index
//! holds, the text of every page it holds (and of index.md, PERSONAL.md and pinax.toml), the pages the commit adds,
//! copies or modifies with the lines it adds to each, and the raw/ files it modifies. The snapshot is the store's
//! files as the commit records them, so the configuration and every rule of the store's pass read it as they read
//! the working tree.
//!
//! In order: G1 (a locked or plain store is one error), the configuration's findings (from the index; a pinax.toml
//! the index does not hold is no configuration, and no tracking warning), the store version's verdicts (the caller's,
//! from the Store lifecycle context), then each page the commit writes: its validation, an unknown key or a
//! frontmatter line nothing could read an error on a line the commit adds and a warning elsewhere; its state
//! readings on the lines the commit adds, errors; its near-miss milestones, an error on an added line and a warning
//! on an old one (D-009). Then raw/ immutability: a captured input is added or removed, never modified. Then, unless
//! paths were named, the whole store's pass over the index: the link lint against the files the index holds, the
//! parent cycles, horizon nesting, `with` and `subject` naming person pages, and PERSONAL.md.

use std::collections::{BTreeMap, BTreeSet};

use pinax_config::validate::STORE_FILE;
use pinax_encryption::state::CryptState;
use pinax_kernel::finding::{Finding, FindingSource, Rule, Severity};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};
use pinax_links::blanking::texts;
use pinax_links::graph::cycle_findings;
use pinax_links::lint::{EXTRA_SOURCES, StillCiphertext, lint};
use pinax_pages::frontmatter::parse;
use pinax_pages::page::Page;
use pinax_pages::statelint::readings;
use pinax_pages::validate::{self, Added, Store, judged, personal, refers_to, validate_page};
use pinax_pages::{horizon, milestones};

use crate::ports::{Change, StagedTree, StagedTreeError};
use crate::sources::unread;
use crate::verdict::Verdict;
use crate::worktree::{judge_page, stopped};

/// A staged tree that could not be read.
pub const UNREADABLE_TREE: Rule = Rule::new("gate.staged-tree");

/// A raw/ file the commit modifies in place.
pub const RAW_IMMUTABLE: Rule = Rule::new("gate.raw-immutable");

/// The directory of captured inputs.
const RAW_DIR: &str = "raw";

/// A store version that refuses the commit (the Store lifecycle context's verdict, which the caller gives worded).
pub const VERSION_SKEW: Rule = Rule::new("gate.version-skew");

/// The error for a staged tree that could not be read as `error` says.
fn unreadable_tree(error: &StagedTreeError) -> Finding {
    Finding::bare(Severity::Error, UNREADABLE_TREE, format!("cannot read the staged tree: {error}"))
}

/// The errors of the store version's verdicts on the commit, each as its owner words it.
fn version_errors(version: &[String]) -> impl Iterator<Item = Finding> + '_ {
    version.iter().map(|why| Finding::bare(Severity::Error, VERSION_SKEW, why.clone()))
}

/// The verdict of the gate on a store in `state` whose staged tree could not be read as `error` says: G1's, or the
/// error where the configuration's findings would be, then the store version's verdicts (`version`, worded).
pub fn unreadable(state: &CryptState, error: &StagedTreeError, version: &[String]) -> Verdict {
    if let Some(stopped) = stopped(state) {
        return stopped;
    }
    let mut verdict = Verdict::default();
    verdict.extend([unreadable_tree(error)]);
    verdict.extend(version_errors(version));
    verdict
}

/// The staged tree as the commit records it, read once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    listed: Vec<RelPath>,
    texts: BTreeMap<RelPath, String>,
    written: Vec<RelPath>,
    added: BTreeMap<RelPath, Added>,
    raw_modified: Vec<RelPath>,
    new_files: Vec<RelPath>,
}

impl Snapshot {
    /// The snapshot of `tree`, or why it could not be read.
    pub fn read(tree: &dyn StagedTree) -> Result<Snapshot, StagedTreeError> {
        let listed = tree.listed()?;
        let written: Vec<RelPath> =
            tree.changed(Change::Written, None)?.into_iter().filter(|p| p.as_str().ends_with(".md")).collect();
        let mut wanted: BTreeSet<RelPath> = validate::pages(&listed).into_iter().collect();
        wanted.extend(EXTRA_SOURCES);
        wanted.insert(STORE_FILE);
        wanted.extend(written.iter().cloned());
        let wanted: Vec<RelPath> = wanted.into_iter().collect();
        let texts = tree.texts(&wanted)?;
        let judged_pages: Vec<RelPath> =
            written.iter().filter(|p| judged(p).is_some() && texts.contains_key(*p)).cloned().collect();
        let added = tree.added_lines(&judged_pages)?;
        let raw_modified = tree.changed(Change::Modified, Some(RAW_DIR))?;
        let new_files = tree.changed(Change::Added, None)?;
        Ok(Snapshot { listed, texts, written, added, raw_modified, new_files })
    }

    /// The paths the index holds.
    pub fn listed(&self) -> &[RelPath] {
        &self.listed
    }

    /// The paths the commit adds; the text of each page among them (`.md`) is the snapshot's.
    pub fn new_files(&self) -> &[RelPath] {
        &self.new_files
    }
}

/// The store's files as the commit records them: a path the index does not hold is missing.
impl StoreFiles for Snapshot {
    fn read_raw(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
        self.texts.get(path).map(|text| text.as_bytes().to_vec()).ok_or(ReadError::Missing)
    }
}

/// What the gate judges, and what it knows of the store.
pub struct Staged<'a> {
    /// The store's crypt state.
    pub state: &'a CryptState,
    /// The staged tree.
    pub snapshot: &'a Snapshot,
    /// The working tree, where a digest's raw file is looked up (brain reads it there).
    pub working: Store<'a>,
    /// The configuration's findings, from the index.
    pub config: &'a dyn FindingSource,
    /// The store version's verdicts on the commit (the Store lifecycle context's), each worded.
    pub version: &'a [String],
    /// The fields the index's configuration declares.
    pub extra: &'a BTreeSet<String>,
    /// Whether the store is stamped at the CLI's format.
    pub synced: bool,
    /// The store's path as a remedy names it, quoted for a command line.
    pub store: &'a str,
}

/// The verdict of the gate on `staged`; with `store_pass` false (paths were named), the whole store's pass is left
/// out, as brain leaves it.
pub fn check(staged: &Staged<'_>, store_pass: bool) -> Verdict {
    if let Some(stopped) = stopped(staged.state) {
        return stopped;
    }
    let snap = staged.snapshot;
    let mut verdict = Verdict::default();
    verdict.extend(staged.config.findings());
    verdict.extend(version_errors(staged.version));
    let no_lines = Added::new();
    for path in &snap.written {
        let Some(required) = judged(path) else { continue };
        let Some(text) = snap.texts.get(path) else { continue };
        let added = snap.added.get(path).unwrap_or(&no_lines);
        let page = parse(text);
        let found = validate_page(path, page.as_ref(), required, staged.extra, staged.working, Some(added));
        verdict.extend(judge_page(found, staged.synced));
        let texts = texts(text);
        let new = readings(&texts).into_iter().filter(|r| added.contains(&r.line));
        verdict.extend(new.map(|r| r.finding(path, Severity::Error)).collect::<Vec<_>>());
        if let Some(page) = &page {
            verdict.extend(
                milestones::near_misses(page, &texts).iter().map(|m| {
                    m.finding(path, if added.contains(&m.line) { Severity::Error } else { Severity::Warning })
                }),
            );
        }
    }
    verdict.extend(snap.raw_modified.iter().map(|m| {
        let why = format!(
            "raw/ is immutable — captured inputs are never edited. Restore it (git -C {} restore --staged --worktree \
             {m}) and record the correction on the page that compiles it",
            staged.store
        );
        Finding::error(RAW_IMMUTABLE, m, why)
    }));
    if store_pass {
        match lint(&snap.listed, snap) {
            Ok(report) => verdict.extend(report.findings()),
            Err(StillCiphertext(path)) => verdict.extend([unread(&path, &ReadError::Locked)]),
        }
        let pages: Vec<(RelPath, Page)> = validate::pages(&snap.listed)
            .into_iter()
            .filter(|p| judged(p).is_some())
            .filter_map(|p| snap.texts.get(&p).and_then(|text| parse(text)).map(|page| (p, page)))
            .collect();
        verdict.extend(cycle_findings(&pages));
        verdict.extend(horizon::findings(&pages));
        verdict.extend(refers_to(&pages));
        verdict.extend(personal(snap));
    }
    verdict
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    /// A staged tree in memory: what the index holds, what the commit writes, and the lines it adds.
    #[derive(Default)]
    struct Memory {
        index: BTreeMap<RelPath, String>,
        written: Vec<RelPath>,
        added: BTreeMap<RelPath, Added>,
        raw: Vec<RelPath>,
        fail: Option<&'static str>,
        listings: Cell<usize>,
    }

    impl StagedTree for Memory {
        fn listed(&self) -> Result<Vec<RelPath>, StagedTreeError> {
            self.listings.set(self.listings.get() + 1);
            Ok(self.index.keys().cloned().collect())
        }

        fn changed(&self, change: Change, _under: Option<&str>) -> Result<Vec<RelPath>, StagedTreeError> {
            Ok(match change {
                // No HEAD here: what the commit writes, it adds.
                Change::Written | Change::Added => self.written.clone(),
                Change::Modified => self.raw.clone(),
            })
        }

        fn texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, StagedTreeError> {
            Ok(paths.iter().filter_map(|p| self.index.get(p).map(|t| (p.clone(), t.clone()))).collect())
        }

        fn at_head(&self, _path: &RelPath) -> Result<Option<String>, StagedTreeError> {
            Ok(None)
        }

        fn added_lines(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, Added>, StagedTreeError> {
            if let Some(why) = self.fail {
                return Err(StagedTreeError(why.to_owned()));
            }
            Ok(paths.iter().map(|p| (p.clone(), self.added.get(p).cloned().unwrap_or_default())).collect())
        }
    }

    struct NoConfig;

    impl FindingSource for NoConfig {
        fn findings(&self) -> Vec<Finding> {
            Vec::new()
        }
    }

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn page(body: &str) -> String {
        format!(
            "---\ntitle: T\nkind: project\nstatus: idea\ncreated: 2026-01-01\nupdated: 2026-01-01\nmood: x\n---\n{body}"
        )
    }

    fn verdict(tree: &Memory) -> Verdict {
        let snapshot = Snapshot::read(tree).expect("a snapshot");
        let files = pinax_kernel::store::MemoryStore::new();
        let staged = Staged {
            state: &CryptState::Off,
            snapshot: &snapshot,
            working: Store { files: &files, listed: &[] },
            config: &NoConfig,
            version: &[],
            extra: &BTreeSet::new(),
            synced: true,
            store: "/s",
        };
        check(&staged, true)
    }

    fn said<'a>(findings: impl Iterator<Item = &'a Finding>) -> Vec<String> {
        findings.map(ToString::to_string).collect()
    }

    #[test]
    fn added_lines_weigh_what_a_commit_writes() {
        let at = path("projects/p.md");
        let mut tree = Memory::default();
        tree.index.insert(at.clone(), page("\n## Milestones\n- [ ] 2026-1-2 — x\nSTO-1 is In Progress\n"));
        tree.index.insert(path("PERSONAL.md"), "hi\n".to_owned());
        tree.written.push(at.clone());
        let v = verdict(&tree);
        assert_eq!(said(v.errors()), Vec::<String>::new(), "nothing added: nothing refused");
        assert_eq!(v.warnings().count(), 2, "the unknown key and the milestone: {v:?}");
        tree.added.insert(at.clone(), (7..=12).collect());
        let v = verdict(&tree);
        let errors = said(v.errors());
        assert_eq!(errors.len(), 3, "{errors:?}");
        assert!(errors[0].starts_with("projects/p.md: unknown key 'mood'"), "{errors:?}");
        assert!(errors[1].starts_with("projects/p.md:12: state reading [key-near-status]"), "{errors:?}");
        assert!(errors[2].starts_with("projects/p.md:11: milestone line not understood"), "{errors:?}");
        assert_eq!(tree.listings.get(), 2, "one listing a snapshot");
    }

    #[test]
    fn a_raw_file_modified_is_refused_and_a_failed_read_is_no_snapshot() {
        let mut tree = Memory::default();
        tree.index.insert(path("PERSONAL.md"), "hi\n".to_owned());
        tree.raw.push(path("raw/a.md"));
        let v = verdict(&tree);
        let errors = said(v.errors());
        assert_eq!(errors.len(), 1);
        assert!(errors[0].starts_with("raw/a.md: raw/ is immutable"), "{errors:?}");
        assert!(errors[0].contains("(git -C /s restore --staged --worktree raw/a.md)"), "{errors:?}");
        tree.fail = Some("git diff: boom");
        let error = Snapshot::read(&tree).expect_err("no snapshot");
        let v = unreadable(&CryptState::Off, &error, &["store v99 is newer".to_owned()]);
        assert_eq!(said(v.errors()), ["cannot read the staged tree: git diff: boom", "store v99 is newer"]);
    }
}
