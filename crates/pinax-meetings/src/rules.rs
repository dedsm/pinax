//! N1 and N2, the rules that keep a person's name out of the store's paths and history (brain.py 6043–6077,
//! `_v20_findings`' N1 and N2, with 5898–5922 `_n2_pairs` and `_n2_message`, and 6019–6033 `_n1_message`).
//!
//! N1: a sensitive page sits at its neutral path; `check` judges every one, the gate those the commit writes. N2: a
//! commit never stages a sensitive page together with a person it names (in `with` or `subject`; a meeting page names
//! nobody itself, but its path carries its series' id, so it stands for the people its series is with), which would
//! tie the id to the person in one commit; a root commit is exempt. The rest of brain's v20 findings come with what
//! they judge: the carry rule with the topics (ST32), one evidence page per subject with the evidence (ST33).

use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::finding::{Finding, Rule, Severity};
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::{Page, ref_values, stem, strip};
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::ShapeTag;

use crate::neutral::is_neutral;
use crate::sensitive::{Sensitive, at_neutral_path, kind};

/// A sensitive page away from its neutral path.
pub const N1: Rule = Rule::new("meetings.n1");
/// A sensitive page and a person it names staged in one commit.
pub const N2: Rule = Rule::new("meetings.n2");

/// N1 over `pages` (the store's pages with frontmatter): each sensitive page away from its neutral path, among those
/// `judged` names (all when none does), by path.
pub fn n1(pages: &[(RelPath, Page)], judged: Option<&BTreeSet<RelPath>>) -> Vec<Finding> {
    let index = RefIndex::of(pages);
    let mut found: Vec<Finding> = pages
        .iter()
        .filter(|(path, _)| judged.is_none_or(|j| j.contains(path)))
        .filter_map(|(path, page)| {
            let kind = kind(page, &index)?;
            (!at_neutral_path(path, page, kind, &index))
                .then(|| Finding::error(N1, path, n1_message(path, page, &index)))
        })
        .collect();
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

/// Why the page at `path` breaks N1, and its remedy.
fn n1_message(path: &RelPath, page: &Page, index: &RefIndex<'_>) -> String {
    let head = "a sensitive page needs a neutral ID";
    let series = index.parent_of(page).filter(|(_, s)| !ShapeTag::Series.on(page) && ShapeTag::Series.on(s));
    match series {
        Some((series, _)) if is_neutral(stem(series.as_str())) => {
            let id = stem(series.as_str());
            format!(
                "{head} — a meeting page of [[{id}]] sits at resources/{id}/<YYYY-MM-DD>-{id}.md: `pinax mv {} \
                 --neutral` moves it there",
                stem(path.as_str())
            )
        }
        Some((series, _)) => {
            format!("{head} — `pinax mv {} --neutral` renames its series and every meeting page", stem(series.as_str()))
        }
        None => format!("{head} — `pinax mv {} --neutral`", stem(path.as_str())),
    }
}

/// N2's pairs over `pages`: for each sensitive page in `touched`, each person page in `changed` it names (a meeting
/// page, the people its series names), as {person page: {sensitive pages}}.
pub fn pairs(
    pages: &[(RelPath, Page)],
    touched: &BTreeSet<RelPath>,
    changed: &BTreeSet<RelPath>,
) -> BTreeMap<RelPath, BTreeSet<RelPath>> {
    let index = RefIndex::of(pages);
    let mut named: BTreeMap<RelPath, BTreeSet<RelPath>> = BTreeMap::new();
    for (path, page) in pages.iter().filter(|(path, _)| touched.contains(path)) {
        let Some(kind) = kind(page, &index) else { continue };
        let owner = if kind == Sensitive::Meeting { index.parent_of(page).map(|(_, s)| s) } else { Some(page) };
        let Some(owner) = owner else { continue };
        for name in ["with", "subject"] {
            for reference in ref_values(owner.get(name)).into_iter().filter(|r| strip(r) != "me") {
                if let Some((person, _)) = index.resolve(reference).filter(|(p, _)| changed.contains(p)) {
                    named.entry(person.clone()).or_default().insert(path.clone());
                }
            }
        }
    }
    named
}

/// N2 over a commit: `pages` as it records them, the pages it writes (`touched`) and every path it changes
/// (`changed`, deletions included), `head` whether there is a commit before it.
pub fn n2(
    pages: &[(RelPath, Page)],
    touched: &BTreeSet<RelPath>,
    changed: &BTreeSet<RelPath>,
    head: bool,
) -> Option<Finding> {
    if !head || changed.is_empty() {
        return None;
    }
    let named = pairs(pages, touched, changed);
    if named.is_empty() {
        return None;
    }
    let sensitive: BTreeSet<&RelPath> = named.values().flatten().collect();
    let list = |paths: &mut dyn Iterator<Item = &RelPath>| paths.map(RelPath::as_str).collect::<Vec<_>>().join(", ");
    let why = format!(
        "{} and {} are staged in one commit — commit them separately: together they tie the neutral ID to the person \
         (after a `pinax mv`, commit in the order it printed)",
        list(&mut sensitive.into_iter()),
        list(&mut named.keys())
    );
    Some(Finding::bare(Severity::Error, N2, why))
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;
    use pinax_pages::resolve::store_pages;

    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    /// The page `front` makes, read as the store reads one (Pages' `store_pages` over the kernel's in-memory store).
    fn page(front: &str) -> Page {
        let at = path("resources/x.md");
        let store = MemoryStore::new().with(at.clone(), format!("---\n{front}---\n"));
        store_pages(&[at], &store).pop().expect("a page").1
    }

    fn store() -> Vec<(RelPath, Page)> {
        vec![
            (path("resources/pat.md"), page("tags: [person]\n")),
            (path("resources/n-0000a1.md"), page("tags: [series]\nwith:\n  - \"[[pat]]\"\n")),
            (path("resources/n-0000a1/2026-12-09-n-0000a1.md"), page("parent: \"[[n-0000a1]]\"\n")),
            (path("resources/sync.md"), page("tags: [series]\nwith:\n  - \"[[pat]]\"\n")),
        ]
    }

    fn set(paths: &[&str]) -> BTreeSet<RelPath> {
        paths.iter().map(|p| path(p)).collect()
    }

    #[test]
    fn n1_finds_a_readable_series_among_the_pages_judged() {
        let pages = store();
        let found: Vec<String> = n1(&pages, None).iter().map(ToString::to_string).collect();
        assert_eq!(found, ["resources/sync.md: a sensitive page needs a neutral ID — `pinax mv sync --neutral`"]);
        assert!(n1(&pages, Some(&set(&["resources/pat.md"]))).is_empty());
    }

    #[test]
    fn n2_pairs_a_meeting_with_its_series_people_and_spares_a_root_commit() {
        let pages = store();
        let touched = set(&["resources/n-0000a1/2026-12-09-n-0000a1.md", "resources/pat.md"]);
        let found = n2(&pages, &touched, &touched, true).expect("a pair").to_string();
        assert!(found.starts_with("resources/n-0000a1/2026-12-09-n-0000a1.md and resources/pat.md are staged"));
        assert!(n2(&pages, &touched, &touched, false).is_none());
        let apart = set(&["resources/n-0000a1.md"]);
        assert!(n2(&pages, &apart, &apart, true).is_none());
    }
}
