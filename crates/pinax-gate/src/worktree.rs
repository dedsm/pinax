//! The check of the working tree (brain.py 3109–3342, `cmd_check` without `--staged`).
//!
//! G1 first: a locked or plain store is one error and nothing else is read. Then the configuration's findings
//! (judged first and on every run, paths named included: what it declares decides how pages are read), and a
//! pinax.toml git would not carry. Then each page judged: the pages named, or every page of the store, each read
//! from the working tree; a page named that is not there, or not in a bucket, is passed over. While the store is not
//! stamped at the CLI's format, the errors a pending migration is about are warnings, marked deferred, after the
//! page's own warnings; then the page's state readings, warnings here (the staged gate, E16, refuses what a commit
//! adds), and, on a page with frontmatter, its milestone lines not understood. When no page is named, the whole
//! store's pass follows: the link lint (a broken link is never deferred), the parent cycles, horizon nesting, `with`
//! and `subject` naming person pages, and PERSONAL.md.
//!
//! The rules the check runs that the Gate does not read (milestones and horizon nesting, the Pages context's) and
//! the text the lints of a page read (its verbatim spans and generated regions blanked, the Links context's) come
//! through `Owners`, which the root wires to their owners.

use std::collections::BTreeSet;

use pinax_encryption::state::CryptState;
use pinax_kernel::finding::{Finding, FindingSource, Severity};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, Revisions, StoreFiles};
use pinax_links::graph::cycle_findings;
use pinax_links::lint::{StillCiphertext, lint};
use pinax_pages::frontmatter::parse;
use pinax_pages::page::Page;
use pinax_pages::statelint::readings;
use pinax_pages::validate::{self, Store, judged, personal, refers_to, validate_page};

use crate::sources::{store_state, unread, untracked_config};
use crate::verdict::Verdict;

/// What a deferred error says after its message.
const DEFERRED: &str = "  [deferred until the store is synced]";

/// The rules of other contexts a check runs that the Gate does not read, and what they read a page as; the root
/// wires each to its owner.
pub trait Owners {
    /// `text` as the lints of what the author wrote read it: its generated regions and verbatim spans blanked, each
    /// line where it was.
    fn authored(&self, text: &str) -> String;
    /// The findings on the milestones of the page at `path` with frontmatter `page`, its text `text` and, as the lints
    /// read it, `authored`.
    fn milestones(&self, path: &RelPath, page: &Page, text: &str, authored: &str) -> Vec<Finding>;
    /// The horizon nesting errors over `pages`, the store's pages with frontmatter.
    fn horizon(&self, pages: &[(RelPath, Page)]) -> Vec<Finding>;
}

/// What a check judges.
#[derive(Clone, Copy, Debug)]
pub enum Target<'a> {
    /// Every page, then the whole store's pass.
    Store,
    /// These pages alone, by their paths in the store.
    Paths(&'a [RelPath]),
}

/// The working tree a check reads, and what it knows of the store.
pub struct Worktree<'a> {
    /// The store's crypt state.
    pub state: &'a CryptState,
    /// The store's files.
    pub files: &'a dyn StoreFiles,
    /// The files git sees (or a walk finds).
    pub listed: &'a [RelPath],
    /// The store's paths in the index.
    pub revisions: &'a dyn Revisions,
    /// The configuration's findings.
    pub config: &'a dyn FindingSource,
    /// The fields the store declares (`schema.extra_fields`).
    pub extra: &'a BTreeSet<String>,
    /// Whether the store is stamped at the CLI's format.
    pub synced: bool,
    /// The rules other contexts own.
    pub owners: &'a dyn Owners,
}

/// G1: the verdict on a store in `state` when that state stops the check (locked or plain), before anything else of
/// the store is read; none when the store may be judged.
pub fn stopped(state: &CryptState) -> Option<Verdict> {
    store_state(state).map(Verdict::stopped_at)
}

/// The verdict on `target` in the working tree `tree` (G1 included, for a caller that read the store first).
pub fn check(tree: &Worktree<'_>, target: Target<'_>) -> Verdict {
    if let Some(stopped) = stopped(tree.state) {
        return stopped;
    }
    let mut verdict = Verdict::default();
    verdict.extend(tree.config.findings());
    verdict.extend(untracked_config(tree.state, tree.files, tree.revisions, tree.listed));
    let all;
    let paths = match target {
        Target::Paths(paths) => paths,
        Target::Store => {
            all = validate::pages(tree.listed);
            &all
        }
    };
    let store = Store { files: tree.files, listed: tree.listed };
    let mut pages: Vec<(RelPath, Page)> = Vec::new();
    for path in paths {
        let Some(required) = judged(path) else { continue };
        let text = match tree.files.read_text(path) {
            Ok(text) => text,
            Err(ReadError::Missing) => continue,
            Err(error) => {
                verdict.extend([unread(path, &error)]);
                continue;
            }
        };
        let page = parse(&text);
        verdict.extend(judge_page(validate_page(path, page.as_ref(), required, tree.extra, store), tree.synced));
        let authored = tree.owners.authored(&text);
        verdict.extend(readings(&text, &authored).iter().map(|r| r.finding(path, Severity::Warning)));
        if let Some(page) = page {
            verdict.extend(tree.owners.milestones(path, &page, &text, &authored));
            pages.push((path.clone(), page));
        }
    }
    if let Target::Store = target {
        match lint(tree.listed, tree.files) {
            Ok(report) => verdict.extend(report.findings()),
            Err(StillCiphertext(path)) => verdict.extend([unread(&path, &ReadError::Locked)]),
        }
        verdict.extend(cycle_findings(&pages));
        verdict.extend(tree.owners.horizon(&pages));
        verdict.extend(refers_to(&pages));
        verdict.extend(personal(tree.files));
    }
    verdict
}

/// One page's findings as the check reports them: its errors, then its warnings, then, while the store is not
/// synced, the errors a pending migration is about, as deferred warnings.
fn judge_page(found: Vec<Finding>, synced: bool) -> Vec<Finding> {
    let (deferred, kept): (Vec<Finding>, Vec<Finding>) =
        found.into_iter().partition(|f| !synced && f.is_error() && f.rule.migrates);
    let deferred = deferred
        .into_iter()
        .map(|f| Finding { message: format!("{}{DEFERRED}", f.message), ..f.as_severity(Severity::Warning) });
    kept.into_iter().chain(deferred).collect()
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::{MemoryRevisions, MemoryStore};

    use super::*;

    struct NoConfig;

    /// The rules of other contexts, none of them finding anything; a page's text read as written.
    struct NoOwners;

    impl Owners for NoOwners {
        fn authored(&self, text: &str) -> String {
            text.to_owned()
        }

        fn milestones(&self, _: &RelPath, _: &Page, _: &str, _: &str) -> Vec<Finding> {
            Vec::new()
        }

        fn horizon(&self, _: &[(RelPath, Page)]) -> Vec<Finding> {
            Vec::new()
        }
    }

    impl FindingSource for NoConfig {
        fn findings(&self) -> Vec<Finding> {
            Vec::new()
        }
    }

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn page(kind: &str) -> String {
        format!("---\ntitle: T\nkind: {kind}\nstatus: idea\ncreated: 2026-01-01\nupdated: 2026-01-01\n---\n")
    }

    fn verdict(
        files: &MemoryStore,
        listed: &[RelPath],
        state: &CryptState,
        synced: bool,
        target: Target<'_>,
    ) -> Verdict {
        let tree = Worktree {
            state,
            files,
            listed,
            revisions: &MemoryRevisions::new(),
            config: &NoConfig,
            extra: &BTreeSet::new(),
            synced,
            owners: &NoOwners,
        };
        check(&tree, target)
    }

    fn said<'a>(findings: impl Iterator<Item = &'a Finding>) -> Vec<String> {
        findings.map(ToString::to_string).collect()
    }

    #[test]
    fn a_plain_store_stops_the_check() {
        let v = verdict(&MemoryStore::new(), &[], &CryptState::Plain, true, Target::Store);
        assert!(v.stopped());
        assert_eq!(v.failures(true), 1);
    }

    #[test]
    fn a_migration_s_errors_are_deferred_after_the_page_s_warnings() {
        let at = path("projects/k.md");
        let files = MemoryStore::new().with(at.clone(), page("adr")).with(path("PERSONAL.md"), "hi\n");
        let listed = [at.clone(), path("PERSONAL.md")];
        let kind = "projects/k.md: kind 'adr' not in ['goal', 'initiative', 'project', 'area', 'resource', 'moc']";
        let v = verdict(&files, &listed, &CryptState::Off, true, Target::Store);
        assert_eq!(said(v.errors()), [kind]);
        let v = verdict(&files, &listed, &CryptState::Off, false, Target::Store);
        assert_eq!(said(v.errors()), Vec::<String>::new());
        assert_eq!(said(v.warnings()), [format!("{kind}{DEFERRED}")]);
    }

    #[test]
    fn paths_named_skip_the_store_s_pass_and_what_is_not_there() {
        let files = MemoryStore::new().with(path("projects/p.md"), format!("{}[[nope]]\n", page("project")));
        let named = [path("projects/p.md"), path("projects/gone.md"), path("raw/x.md")];
        let v = verdict(&files, &named, &CryptState::Off, true, Target::Paths(&named));
        assert_eq!(v.failures(true), 0, "{v:?}");
        let v = verdict(&files, &named, &CryptState::Off, true, Target::Store);
        let errors = said(v.errors());
        assert_eq!(errors, ["projects/p.md: broken link [[nope]] — no such page"]);
        assert_eq!(said(v.warnings()).len(), 1, "PERSONAL.md is missing");
    }
}
