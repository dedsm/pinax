use std::collections::BTreeSet;

use pinax_encryption::state::CryptState;
use pinax_kernel::finding::{Finding, FindingSource, Severity};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, Revisions, StoreFiles};
use pinax_links::blanking::texts;
use pinax_links::graph::cycle_findings;
use pinax_links::lint::{StillCiphertext, lint};
use pinax_pages::frontmatter::parse;
use pinax_pages::page::Page;
use pinax_pages::statelint::readings;
use pinax_pages::validate::{self, Store, judged, personal, refers_to, validate_page};
use pinax_pages::{horizon, milestones};

use crate::crypt_rules::{attribute_sources, worktree_markers};
use crate::ports::AttributeSources;
use crate::sources::{store_state, unread, untracked_config};
use crate::verdict::Verdict;

const DEFERRED: &str = "  [deferred until the store is synced]";

#[derive(Clone, Copy, Debug)]
pub enum Target<'a> {
    Store,
    Paths(&'a [RelPath]),
}

pub struct Worktree<'a> {
    pub state: &'a CryptState,
    pub files: &'a dyn StoreFiles,
    pub listed: &'a [RelPath],
    pub revisions: &'a dyn Revisions,
    pub config: &'a dyn FindingSource,
    pub extra: &'a BTreeSet<String>,
    pub synced: bool,
    pub markdown: &'a [RelPath],
    pub attributes: &'a dyn Fn() -> AttributeSources,
    pub attr_source_set: bool,
}

pub fn stopped(state: &CryptState) -> Option<Verdict> {
    store_state(state).map(Verdict::stopped_at)
}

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
        let found = validate_page(path, page.as_ref(), required, tree.extra, store, None);
        verdict.extend(judge_page(found, tree.synced));
        let texts = texts(&text);
        verdict.extend(readings(&texts).iter().map(|r| r.finding(path, Severity::Warning)));
        if let Some(page) = page {
            verdict.extend(milestones::near_misses(&page, &texts).iter().map(|m| m.finding(path, Severity::Warning)));
            pages.push((path.clone(), page));
        }
    }
    if let Target::Store = target {
        verdict.extend(worktree_markers(tree.files, tree.markdown));
        if *tree.state == CryptState::Unlocked {
            verdict.extend(attribute_sources(&(tree.attributes)(), tree.attr_source_set));
        }
        match lint(tree.listed, tree.files) {
            Ok(report) => verdict.extend(report.findings()),
            Err(StillCiphertext(path)) => verdict.extend([unread(&path, &ReadError::Locked)]),
        }
        verdict.extend(cycle_findings(&pages));
        verdict.extend(horizon::findings(&pages));
        verdict.extend(refers_to(&pages));
        verdict.extend(personal(tree.files));
    }
    verdict
}

pub(crate) fn judge_page(found: Vec<Finding>, synced: bool) -> Vec<Finding> {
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
            markdown: listed,
            attributes: &|| panic!("no attribute sources outside an unlocked store"),
            attr_source_set: false,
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
