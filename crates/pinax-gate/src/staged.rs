//! The check of the staged tree, the commit gate (brain.py 3109–3342, `cmd_check` with `--staged`; 3438–3450).
//!
//! It judges what the commit records, never the working file another session may have moved on: the snapshot is read
//! once from the StagedTree port, failing closed. Added lines are weighed against HEAD's (D-009).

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
use pinax_pages::validate::{
    self, Added, RAW_DIR, Store, added_lines, fills_gitkeep, is_gitkeep, judged, personal, refers_to, validate_page,
};
use pinax_pages::{horizon, milestones};

use crate::crypt_rules::{self, has_markers, marker_finding};
use crate::ports::{AttributeSources, Change, StagedTree, StagedTreeError};
use crate::sources::unread;
use crate::verdict::Verdict;
use crate::worktree::{judge_page, stopped};

/// A staged tree that could not be read.
pub const UNREADABLE_TREE: Rule = Rule::new("gate.staged-tree");

/// A raw/ file the commit modifies in place.
pub const RAW_IMMUTABLE: Rule = Rule::new("gate.raw-immutable");

/// A store version that refuses the commit (the Store lifecycle context's verdict, which the caller gives worded).
pub const VERSION_SKEW: Rule = Rule::new("gate.version-skew");

fn unreadable_tree(error: &StagedTreeError) -> Finding {
    Finding::bare(Severity::Error, UNREADABLE_TREE, format!("cannot read the staged tree: {error}"))
}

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

/// The verdict of the encryption rules (G2–G5) on the index `tree` reads, in a store in `state`, with the
/// repository's attribute `sources` and whether GIT_ATTR_SOURCE is set: none when the store is not unlocked (G1
/// judges it) or every rule holds; otherwise every finding, and the gate stops there.
pub fn encryption(
    state: &CryptState,
    tree: &dyn StagedTree,
    sources: impl FnOnce() -> AttributeSources,
    attr_source_set: bool,
) -> Option<Verdict> {
    if *state != CryptState::Unlocked {
        return None;
    }
    let found = crypt_rules::encryption(tree, &sources(), attr_source_set);
    (!found.is_empty()).then(|| Verdict::stopped_with(found))
}

/// The raw/ files among `modified` whose edit the gate refuses: each but a `.gitkeep`'s fill. A copy that cannot be
/// read is no fill, so it is refused as an edit, as before the fill passed.
fn captures_edited(tree: &dyn StagedTree, modified: Vec<RelPath>) -> Vec<RelPath> {
    let fill = |p: &RelPath| {
        let one = std::slice::from_ref(p);
        let before = tree.head_texts(one).ok().and_then(|mut t| t.remove(p));
        let after = || tree.texts(one).ok().and_then(|mut t| t.remove(p));
        before.is_some_and(|b| b.is_empty() && after().is_some_and(|a| fills_gitkeep(&b, &a)))
    };
    modified.into_iter().filter(|p| !(is_gitkeep(p) && fill(p))).collect()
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
    touched: Vec<RelPath>,
    removed: Vec<RelPath>,
    has_head: bool,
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
        // Every markdown file the commit writes: its pages' rules and G7 read the lines it adds.
        let held: Vec<RelPath> = written.iter().filter(|p| texts.contains_key(*p)).cloned().collect();
        let heads = tree.head_texts(&held)?;
        let added =
            held.iter().map(|p| (p.clone(), added_lines(heads.get(p).map(String::as_str), &texts[p]))).collect();
        let raw_modified = captures_edited(tree, tree.changed(Change::Modified, Some(RAW_DIR))?);
        let new_files = tree.changed(Change::Added, None)?;
        // What the commit writes and removes, read as brain reads it (ACMT, without renames): each path the index
        // holds as HEAD does not (a new path, a file moved whole, another object, another type), and each path HEAD
        // holds that the index does not.
        let index = tree.entries()?;
        let head = tree.head()?;
        let has_head = head.is_some();
        let head = head.unwrap_or_default();
        let touched = index.iter().filter(|(p, entry)| head.get(*p) != Some(*entry)).map(|(p, _)| p.clone()).collect();
        let removed = head.keys().filter(|p| !index.contains_key(*p)).cloned().collect();
        Ok(Snapshot { listed, texts, written, added, raw_modified, new_files, touched, removed, has_head })
    }

    /// The paths the index holds.
    pub fn listed(&self) -> &[RelPath] {
        &self.listed
    }

    /// The paths the commit adds; the text of each page among them (`.md`) is the snapshot's.
    pub fn new_files(&self) -> &[RelPath] {
        &self.new_files
    }

    /// The markdown files the commit adds, copies or modifies, whose pages it judges; the text of each is the
    /// snapshot's.
    pub fn written(&self) -> &[RelPath] {
        &self.written
    }

    /// Each path the index holds as HEAD does not (a new path, a file moved whole, another object or another type):
    /// what the commit writes, sorted.
    pub fn touched(&self) -> &[RelPath] {
        &self.touched
    }

    /// The paths HEAD holds that the index does not: what the commit removes, sorted.
    pub fn removed(&self) -> &[RelPath] {
        &self.removed
    }

    /// Whether there is a HEAD: false for a root commit.
    pub fn has_head(&self) -> bool {
        self.has_head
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
    verdict.extend(
        snap.written
            .iter()
            .filter(|p| {
                snap.texts.get(*p).is_some_and(|text| has_markers(text, Some(snap.added.get(*p).unwrap_or(&no_lines))))
            })
            .map(marker_finding),
    );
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

    use pinax_encryption::fixed::{GITATTRIBUTES, GITIGNORE};

    use pinax_pages::validate::GITKEEP;

    use super::*;
    use crate::ports::{Entry, InfoAttributes, ObjectId, Undecryptable};

    #[derive(Default)]
    struct Memory {
        index: BTreeMap<RelPath, String>,
        written: Vec<RelPath>,
        head: BTreeMap<RelPath, String>,
        raw: Vec<RelPath>,
        undecodable: Vec<RelPath>,
        fail: Option<&'static str>,
        listings: Cell<usize>,
        entries: BTreeMap<RelPath, Entry>,
        blobs: BTreeMap<ObjectId, Vec<u8>>,
        undecryptable: BTreeMap<ObjectId, Undecryptable>,
    }

    fn no_sources() -> AttributeSources {
        AttributeSources {
            index: Ok(Vec::new()),
            untracked: Ok(Vec::new()),
            info: Ok(InfoAttributes { path: "/s/.git/info/attributes".into(), text: Ok(None) }),
            attr_tree: Ok(None),
        }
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
            if let Some(p) = paths.iter().find(|p| self.undecodable.contains(p)) {
                return Err(StagedTreeError(format!("{p}: not UTF-8")));
            }
            Ok(paths.iter().filter_map(|p| self.index.get(p).map(|t| (p.clone(), t.clone()))).collect())
        }

        fn at_head(&self, _path: &RelPath) -> Result<Option<String>, StagedTreeError> {
            Ok(None)
        }

        fn head_texts(&self, paths: &[RelPath]) -> Result<BTreeMap<RelPath, String>, StagedTreeError> {
            if let Some(why) = self.fail {
                return Err(StagedTreeError(why.to_owned()));
            }
            Ok(paths.iter().filter_map(|p| self.head.get(p).map(|t| (p.clone(), t.clone()))).collect())
        }

        fn entries(&self) -> Result<BTreeMap<RelPath, Entry>, StagedTreeError> {
            Ok(self.entries.clone())
        }

        fn head_ids(&self) -> Result<BTreeMap<RelPath, ObjectId>, StagedTreeError> {
            Ok(BTreeMap::new())
        }

        fn head(&self) -> Result<Option<BTreeMap<RelPath, Entry>>, StagedTreeError> {
            Ok(None)
        }

        fn blob_bytes(&self, ids: &[ObjectId]) -> Result<BTreeMap<ObjectId, Vec<u8>>, StagedTreeError> {
            Ok(ids.iter().filter_map(|id| self.blobs.get(id).map(|b| (id.clone(), b.clone()))).collect())
        }

        fn undecryptable(&self, blobs: &[(ObjectId, RelPath)]) -> Vec<Option<Undecryptable>> {
            blobs.iter().map(|(id, _)| self.undecryptable.get(id).copied()).collect()
        }

        fn attribute_sources(&self) -> AttributeSources {
            no_sources()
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
        let text = page("\n## Milestones\n- [ ] 2026-1-2 — x\nSTO-1 is In Progress\n");
        tree.index.insert(at.clone(), text.clone());
        tree.index.insert(path("PERSONAL.md"), "hi\n".to_owned());
        tree.written.push(at.clone());
        tree.head.insert(at.clone(), text);
        let v = verdict(&tree);
        assert_eq!(said(v.errors()), Vec::<String>::new(), "nothing added: nothing refused");
        assert_eq!(v.warnings().count(), 2, "the unknown key and the milestone: {v:?}");
        // HEAD's page lacks the unknown key (line 7) and the body (9–12).
        let head = "---\ntitle: T\nkind: project\nstatus: idea\ncreated: 2026-01-01\nupdated: 2026-01-01\n---\n";
        tree.head.insert(at.clone(), head.to_owned());
        let v = verdict(&tree);
        let errors = said(v.errors());
        assert_eq!(errors.len(), 3, "{errors:?}");
        assert!(errors[0].starts_with("projects/p.md: unknown key 'mood'"), "{errors:?}");
        assert!(errors[1].starts_with("projects/p.md:12: state reading [key-near-status]"), "{errors:?}");
        assert!(errors[2].starts_with("projects/p.md:11: milestone line not understood"), "{errors:?}");
        assert_eq!(tree.listings.get(), 2, "one listing a snapshot");
    }

    #[test]
    fn of_the_raw_files_modified_only_an_empty_gitkeep_given_its_text_passes() {
        let mut tree = Memory::default();
        for (at, head, now) in [
            ("raw/.gitkeep", "", GITKEEP),
            ("raw/a/.gitkeep", "", "mine\n"),
            ("raw/b/.gitkeep", "mine\n", GITKEEP),
            ("raw/c.gitkeep", "", GITKEEP),
            ("raw/d.md", "", GITKEEP),
            ("raw/e/.gitkeep", "", GITKEEP),
        ] {
            tree.raw.push(path(at));
            tree.head.insert(path(at), head.to_owned());
            tree.index.insert(path(at), now.to_owned());
        }
        tree.undecodable.push(path("raw/e/.gitkeep"));
        let refused = Snapshot::read(&tree).expect("a copy that cannot be read is no failed snapshot").raw_modified;
        let want = ["raw/a/.gitkeep", "raw/b/.gitkeep", "raw/c.gitkeep", "raw/d.md", "raw/e/.gitkeep"];
        assert_eq!(refused, want.map(path));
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

    fn id(n: u8) -> ObjectId {
        ObjectId::parse(&format!("{n:040x}")).expect("an id")
    }

    #[test]
    fn the_encryption_rules_judge_the_raw_index_and_stop_the_gate() {
        let mut tree = Memory::default();
        let mut put = |path: &str, regular: bool, n: u8, bytes: &[u8]| {
            tree.entries.insert(RelPath::new(path).expect("a path"), Entry { regular, id: id(n) });
            tree.blobs.insert(id(n), bytes.to_vec());
        };
        put(".gitattributes", true, 1, GITATTRIBUTES.as_bytes());
        put(".gitignore", true, 2, GITIGNORE.as_bytes());
        put("projects/a.md", true, 3, b"\0GITCRYPT\0aaaa");
        put("projects/b.md", true, 4, b"\0GITCRYPT\0bbbb");
        let sources = no_sources;
        assert_eq!(encryption(&CryptState::Unlocked, &tree, sources, false), None, "every rule holds");
        assert_eq!(encryption(&CryptState::Plain, &tree, sources, true), None, "G1 judges a plain store");
        tree.undecryptable.insert(id(4), Undecryptable::Twice);
        tree.entries.insert(RelPath::new("vendor").expect("a path"), Entry { regular: false, id: id(9) });
        tree.entries.insert(RelPath::new("projects/c.md").expect("a path"), Entry { regular: true, id: id(5) });
        tree.blobs.insert(id(5), b"plain".to_vec());
        tree.entries.remove(&RelPath::new(".gitignore").expect("a path"));
        let v = encryption(&CryptState::Unlocked, &tree, sources, true).expect("a refusal");
        assert!(v.stopped());
        let said: Vec<String> = v.errors().map(ToString::to_string).collect();
        assert_eq!(said.len(), 5, "{said:?}");
        assert!(said[0].starts_with("projects/c.md: staged in plaintext"), "{said:?}");
        assert!(said[1].starts_with("vendor: not a regular file"), "{said:?}");
        assert!(said[2].starts_with("projects/b.md: encrypted twice"), "{said:?}");
        assert!(said[3].starts_with(".gitignore: must equal the bytes pinax writes"), "{said:?}");
        assert!(said[4].starts_with("GIT_ATTR_SOURCE is set"), "{said:?}");
    }

    #[test]
    fn a_marker_the_commit_adds_to_any_markdown_file_is_refused() {
        let at = path("notes/n.md");
        let mut tree = Memory::default();
        tree.index.insert(at.clone(), "a\n>>>>>>> theirs\n".to_owned());
        tree.index.insert(path("PERSONAL.md"), "hi\n".to_owned());
        tree.written.push(at.clone());
        tree.head.insert(at.clone(), "a\n>>>>>>> theirs\n".to_owned());
        assert_eq!(verdict(&tree).errors().count(), 0, "a marker the commit does not add");
        tree.head.insert(at, "a\n".to_owned());
        assert_eq!(said(verdict(&tree).errors()), ["notes/n.md: unresolved conflict markers"]);
    }
}
