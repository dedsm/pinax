//! N1 and N2, the rules that keep a person's name out of the store's paths and history, and the carry rule (brain.py
//! 6043–6127, `_v20_findings`' N1, N2 and carry, with 5898–5922 `_n2_pairs` and `_n2_message`, 6019–6033
//! `_n1_message` and 6035–6040 `_carry_missing`).
//!
//! N1: a sensitive page sits at its neutral path; `check` judges every one, the gate those the commit writes. N2: a
//! commit never stages a sensitive page together with a person it names (in `with` or `subject`; a meeting page names
//! nobody itself, but its path carries its series' id, so it stands for the people its series is with), which would
//! tie the id to the person in one commit; a root commit is exempt. The carry rule: a meeting page carries every topic
//! still open after its series' meetings held before it (ticked or struck, the carried line still counts); `check`
//! warns of every one that does not, and the gate refuses one dated after the latest other held meeting (a planned
//! page, or one being marked held), warning of the older. The rest of brain's v20 findings come with what they judge:
//! one evidence page per subject with the evidence (ST33).

use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::finding::{Finding, Rule, Severity};
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::{Page, ref_values, stem, strip};
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::ShapeTag;

use pinax_kernel::py::repr;
use pinax_kernel::store::StoreFiles;

use crate::evidence::{FORM, Subject, is_evidence, parse, section, subject_key};
use crate::neutral::is_neutral;
use crate::sensitive::{Sensitive, at_neutral_path, kind};
use crate::state::{OpenFold, SeriesState, is_series};
use crate::successors::Carried;
use crate::topics::{Topic, topics_of};

/// A sensitive page away from its neutral path.
pub const N1: Rule = Rule::new("meetings.n1");
/// A sensitive page and a person it names staged in one commit.
pub const N2: Rule = Rule::new("meetings.n2");
/// A meeting page that does not carry an open topic of its series.
pub const CARRY: Rule = Rule::new("meetings.carry");
/// Two evidence pages for one subject.
pub const ONE_PAGE: Rule = Rule::new("meetings.evidence-page");
/// A line under `## Evidence` not of the evidence form.
pub const EVIDENCE_FORM: Rule = Rule::new("meetings.evidence-form");
/// A committed evidence line edited, removed or moved, or its page deleted or untagged.
pub const PREPEND_ONLY: Rule = Rule::new("meetings.prepend-only");

/// The evidence rules over `pages` (the store's pages with frontmatter, their texts in `files`), among those `judged`
/// names (all when none does): two evidence pages for one subject, then `lost` (the gate's errors of committed lines
/// with no successor, `successors`), then on each evidence page judged, in the pages' order, the committed lines it
/// carries (`carried`, the gate's; empty in `check`) kept last, and each other line of the evidence form.
pub fn evidence(
    pages: &[(RelPath, Page)],
    files: &dyn StoreFiles,
    judged: Option<&BTreeSet<RelPath>>,
    (carried, lost): (&Carried, Vec<Finding>),
) -> Vec<Finding> {
    let index = RefIndex::of(pages);
    let is_judged = |path: &RelPath| judged.is_none_or(|j| j.contains(path));
    let evidence: Vec<&(RelPath, Page)> = pages.iter().filter(|(_, p)| is_evidence(p)).collect();
    let mut subjects: BTreeMap<Subject, Vec<&RelPath>> = BTreeMap::new();
    for (path, page) in &evidence {
        subjects.entry(subject_key(page, &index)).or_default().push(path);
    }
    let mut found = Vec::new();
    for paths in subjects.values_mut().filter(|ps| ps.len() > 1 && ps.iter().any(|p| is_judged(p))) {
        paths.sort();
        let names: Vec<&str> = paths.iter().map(|p| p.as_str()).collect();
        found.push(Finding::bare(
            Severity::Error,
            ONE_PAGE,
            format!(
                "two evidence pages for the same subject: {} — keep one and move the lines of the other into it",
                names.join(", ")
            ),
        ));
    }
    found.extend(lost);
    for (path, _) in evidence.into_iter().filter(|(p, _)| is_judged(p)) {
        let Ok(text) = files.read_text(path) else { continue };
        let lines = section(&text);
        let mut checked: Vec<(usize, &str)> = lines.clone();
        for (from, old) in carried.get(path).into_iter().flatten() {
            let kept = lines
                .len()
                .checked_sub(old.len())
                .is_some_and(|at| lines[at..].iter().map(|(_, l)| *l).eq(old.iter().map(String::as_str)));
            if kept {
                // a line already committed cannot be fixed in place: only what the commit adds is judged for its form
                checked.truncate(checked.len().saturating_sub(old.len()));
            } else {
                let moved = if from == path { String::new() } else { format!(" (from {from})") };
                found.push(Finding::error(
                    PREPEND_ONLY,
                    path,
                    format!(
                        "evidence is prepend-only — an existing line{moved} was edited, removed or moved; new lines go \
                         on top (`pinax evidence \"…\"`)"
                    ),
                ));
                checked.retain(|(_, l)| !old.iter().any(|o| o == l));
            }
        }
        for (line, text) in checked {
            if parse(text).is_none() {
                let why = format!("evidence line is not `{FORM}`: {}", repr(strip(text)));
                found.push(Finding::error(EVIDENCE_FORM, path, why).at_line(line));
            }
        }
    }
    found
}

/// The carry rule over `pages` (the store's pages with frontmatter): each meeting page among those `judged` names (all
/// when none does) that lacks a topic still open after its series' meetings held before it; in the gate (`staged`)
/// an error for a page dated after the latest other held meeting, else a warning. By series path, then meeting.
pub fn carry(pages: &[(RelPath, Page)], judged: Option<&BTreeSet<RelPath>>, staged: bool) -> Vec<Finding> {
    let index = RefIndex::of(pages);
    let mut series: Vec<&(RelPath, Page)> = pages.iter().filter(|(_, p)| is_series(p)).collect();
    series.sort_by_key(|(p, _)| p);
    let mut found = Vec::new();
    for node in series {
        let st = SeriesState::of(node, pages, &index);
        let sid = stem(node.0.as_str());
        // each meeting's topics read once; the open topics folded over the held ones in date order, so a meeting
        // is judged against the fold of those held before its date
        let topics: Vec<Vec<Topic>> =
            st.meetings.iter().map(|m| topics_of(m.page.body(), &m.date.to_string())).collect();
        let mut fold = OpenFold::default();
        let mut folded = 0;
        for (at, meeting) in st.meetings.iter().enumerate() {
            while folded < st.meetings.len() && st.meetings[folded].date < meeting.date {
                if st.meetings[folded].held() {
                    fold.add(topics[folded].clone());
                }
                folded += 1;
            }
            if judged.is_some_and(|j| !j.contains(meeting.path)) {
                continue;
            }
            let on = meeting.date.to_string();
            let have: BTreeSet<&str> = topics[at].iter().map(|t| t.id.as_str()).collect();
            let missing: Vec<String> = fold
                .open()
                .into_iter()
                .filter(|t| !have.contains(t.id.as_str()))
                .map(|t| format!("↩ {} — {}", t.id, t.text))
                .collect();
            if missing.is_empty() {
                continue;
            }
            let why = format!(
                "missing open topic(s) from earlier meetings of [[{sid}]]: {} — `pinax meet {sid} --date {on}` restores \
                 them; strike a topic (~~text~~) to drop it on purpose",
                missing.join("; ")
            );
            let held_before = st.held().filter(|m| m.path != meeting.path).map(|m| m.date).max();
            let owed = staged && held_before.is_none_or(|held| meeting.date > held);
            found.push(if owed {
                Finding::error(CARRY, meeting.path, why)
            } else {
                Finding::warning(CARRY, meeting.path, why)
            });
        }
    }
    found
}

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
