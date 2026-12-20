//! What Meetings adds to `mv` (brain.py 4785–4892 and 4946–5048: `_refuse_neutral_again`, N2's `_mv_n2_conflict`
//! and `_print_mv_commit_plan`, `_mv_neutral`, `_meeting_path`, `_refuse_sensitive_move`).
//!
//! `Guard` is the RelocationHook of an ordinary move: a sensitive page is never moved or renamed by hand (a neutral id
//! needs no renaming; a readable stem is replaced by `--neutral`), and a rename whose rewrite would stage a sensitive
//! page together with a person it names gets N2's commit order printed after it. `neutral` is `mv --neutral`: a
//! readable series gets a fresh id (its folder and every meeting page follow it, wherever they sat), a readable report
//! too, and a meeting page of a neutral series moves to its one path there; the rename itself is Links'
//! (`pinax_links::relocate::rename`), each link keeping its form.
//!
//! N2 and renames: when the pages a rename rewrites (or renames) include a sensitive page and a person it names, N2
//! refuses them as one commit, and splitting them by hand breaks a link either way. The order that works: (1) the
//! renamed pages at their new paths, (2) the other pages rewritten, (3) the sensitive pages rewritten, (4) the old
//! paths' deletions; the old and the new page both exist for commits 1–3, so every link resolves, and no commit holds
//! a sensitive page and a person page. A page that cannot stand beside its own copy for a commit (one evidence page
//! per subject, one meeting page per series and date, one page per workspace claim) has no such order: the move is
//! refused before anything is written, saying how to do it in three commits.

use std::collections::BTreeSet;

use pinax_kernel::date::{Date, LocalDateTime};
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::ReadError;
use pinax_links::generated::written;
use pinax_links::hooks::{Moving, RelocationHook, Said};
use pinax_links::relocate::{RelocateError, Renaming, rename};
use pinax_pages::page::{Page, stem};
use pinax_pages::plan::Store;
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::ShapeTag;

use crate::neutral::{derive, is_neutral, taken};
use crate::rules::pairs;
use crate::sensitive::{self, Sensitive, at_neutral_path, kind, meeting_date, meeting_path};

/// A BadValue refusal saying `why`.
fn bad(why: impl Into<String>) -> Refusal {
    Refusal::new(RefusalCode::BadValue, why)
}

/// The page at `path` among `pages`.
fn page_at<'a>(pages: &'a [(RelPath, Page)], path: &RelPath) -> Option<&'a Page> {
    pages.iter().find(|(p, _)| p == path).map(|(_, page)| page)
}

/// Whether a page claims a workspace, as the Workspaces context judges it (the composition root hands it over:
/// Meetings reads no Workspaces).
pub type Claims<'a> = &'a dyn Fn(&RelPath, &Page) -> bool;

/// Meetings' part of an ordinary move, over the store's pages with frontmatter as they are before it.
pub struct Guard<'a> {
    pub pages: &'a [(RelPath, Page)],
    pub claims: Claims<'a>,
}

impl RelocationHook for Guard<'_> {
    fn refuse(&self, from: &RelPath) -> Option<Refusal> {
        let index = RefIndex::of(self.pages);
        let page = page_at(self.pages, from)?;
        let kind = kind(page, &index)?;
        let name = stem(from.as_str());
        Some(bad(if at_neutral_path(from, page, kind, &index) {
            format!(
                "{from} is a sensitive page with a neutral ID: a neutral ID never needs renaming — change what it says \
                 with `pinax set {name} title …`"
            )
        } else {
            format!(
                "{from}: a sensitive page needs a neutral ID — `pinax mv {name} --neutral` (it is never given a readable stem)"
            )
        }))
    }

    fn moving(&self, moving: &Moving<'_>) -> Result<Said, Refusal> {
        let Some(page) = page_at(self.pages, moving.from) else { return Ok(Said::default()) };
        let renames = [(moving.from.clone(), moving.to.clone())];
        let again = format!("pinax mv {} {}", stem(moving.from.as_str()), without_md(moving.to));
        let out = commit_plan(self.pages, (moving.from, page), &renames, moving.rewritten, &again, self.claims)?;
        Ok(Said { out, err: Vec::new() })
    }
}

/// `path` without `.md`.
fn without_md(path: &RelPath) -> &str {
    path.as_str().strip_suffix(".md").unwrap_or(path.as_str())
}

/// N2's commit order for renaming `page` (and the others of `renames`, each an old path and its new one), the files
/// `rewritten` (by their new paths) rewritten, over `pages` as they are before it: its lines, none when no commit
/// would stage a sensitive page with a person it names; refused when `page` cannot stand beside its renamed copy (an
/// evidence page, a meeting page, a page that `claims` a workspace), `again` being the command that renames it.
fn commit_plan(
    pages: &[(RelPath, Page)],
    (from, page): (&RelPath, &Page),
    renames: &[(RelPath, RelPath)],
    rewritten: &[RelPath],
    again: &str,
    claims: Claims<'_>,
) -> Result<Vec<String>, Refusal> {
    let old = |path: &RelPath| renames.iter().find(|(_, new)| new == path).map_or(path, |(old, _)| old).clone();
    let hits: BTreeSet<RelPath> = rewritten.iter().map(old).collect();
    let mut touched = hits.clone();
    touched.insert(from.clone());
    touched.extend(renames.iter().map(|(old, _)| old.clone()));
    let named = pairs(pages, &touched, &touched);
    if named.is_empty() {
        return Ok(Vec::new());
    }
    let index = RefIndex::of(pages);
    let kind = kind(page, &index);
    let no_copy = if ShapeTag::Evidence.on(page) {
        Some("one evidence page per subject")
    } else if kind == Some(Sensitive::Meeting) {
        Some("one meeting page per series and date")
    } else if claims(from, page) {
        Some("one page per workspace claim")
    } else {
        None
    };
    if let Some(reason) = no_copy.filter(|_| !ShapeTag::Person.on(page)) {
        let people: Vec<&str> = named.keys().filter(|p| hits.contains(*p)).map(RelPath::as_str).collect();
        let sensitive: BTreeSet<&str> = named.values().flatten().map(RelPath::as_str).collect();
        let (list, words) = (people.join(", "), people.join(" "));
        let sensitive = sensitive.into_iter().collect::<Vec<_>>().join(", ");
        return Err(bad(format!(
            "{from}: renaming it rewrites links in {list} and in {sensitive} — a sensitive page and a person it names, \
             which N2 refuses in one commit — and it cannot stand beside its renamed copy for a commit ({reason}). Do \
             it in three commits:\n  1. remove the [[{name}]] link(s) from {list}, then `pinax commit {words}`\n  2. \
             `{again}` again, then `pinax commit` what it changed\n  3. link {list} to the new name again, then \
             `pinax commit {words}`",
            name = stem(from.as_str())
        )));
    }
    let sensitive = sensitive::set(pages);
    let added: Vec<&RelPath> = renames.iter().map(|(_, new)| new).collect();
    let generated = written();
    let mut rest: Vec<&RelPath> = Vec::new();
    for path in rewritten {
        if !added.contains(&path) && !generated.contains(path) && !rest.contains(&path) {
            rest.push(path);
        }
    }
    let steps: [Vec<&RelPath>; 4] = [
        added,
        rest.iter().copied().filter(|p| !sensitive.contains_key(*p)).collect(),
        rest.iter().copied().filter(|p| sensitive.contains_key(*p)).collect(),
        renames.iter().map(|(old, _)| old).collect(),
    ];
    let mut lines = vec![
        "N2: these changes stage a sensitive page together with a person it names, so they cannot be one commit — \
         commit them in this order (each one passes the gate):"
            .to_owned(),
    ];
    for step in steps.iter().filter(|s| !s.is_empty()) {
        lines.push(format!("  pinax commit {}", step.iter().map(|p| p.as_str()).collect::<Vec<_>>().join(" ")));
    }
    Ok(lines)
}

/// `mv --neutral`, computed: the rename, what to say, and what is left to do.
#[derive(Clone, Debug)]
pub struct Neutral {
    /// What to write and remove (Links' rename).
    pub renaming: Renaming,
    /// The lines for stdout before reindex's: each page renamed, then the links rewritten.
    pub said: Vec<String>,
    /// The series' old folder, to remove once its pages have left it (when it is empty).
    pub folder: Option<RelPath>,
    /// N2's commit order, printed after reindex's lines.
    pub plan: Vec<String>,
    /// The page's old stem and its new one, when they differ (the retag hints').
    pub stems: Option<(String, String)>,
}

/// `mv --neutral` of the page at `from` in `store`, `pages` its pages with frontmatter, at `at` (today `today`).
pub fn neutral(
    from: &RelPath,
    store: &Store<'_>,
    pages: &[(RelPath, Page)],
    at: LocalDateTime,
    today: Date,
    claims: Claims<'_>,
) -> Result<Neutral, RelocateError> {
    let index = RefIndex::of(pages);
    let page = page_at(pages, from);
    let kind = page.and_then(|page| kind(page, &index));
    let (Some(page), Some(kind)) = (page, kind) else {
        return Err(bad(format!(
            "{from} is not a sensitive page: only series, their meetings, and reviews or evidence about a person get \
             neutral IDs"
        ))
        .into());
    };
    if at_neutral_path(from, page, kind, &index) {
        return Err(bad(format!(
            "{from} already has its neutral ID: a neutral ID never needs renaming — change what it says with `pinax \
             set {} title …`",
            stem(from.as_str())
        ))
        .into());
    }
    let old = stem(from.as_str()).to_owned();
    let (old, new, renames) = if kind == Sensitive::Meeting {
        let series = index.parent_of(page).map(|(s, _)| stem(s.as_str()));
        let Some(id) = series.filter(|s| is_neutral(s)) else {
            return Err(bad(format!(
                "{from} is a meeting page: its series gets the neutral ID (pinax mv {} --neutral), and every meeting \
                 page follows it",
                series.unwrap_or("<series>")
            ))
            .into());
        };
        (id.to_owned(), id.to_owned(), vec![(from.clone(), placed(from, page, id)?)])
    } else {
        let shape = if kind == Sensitive::Series {
            ShapeTag::Series
        } else if ShapeTag::PerfReview.on(page) {
            ShapeTag::PerfReview
        } else {
            ShapeTag::Evidence
        };
        let id = derive(shape.name(), at, &taken(store.listed));
        let to = RelPath::new(&format!("resources/{id}.md")).expect("a store path");
        let mut renames = vec![(from.clone(), to)];
        if kind == Sensitive::Series {
            let mut meetings: Vec<&(RelPath, Page)> =
                pages.iter().filter(|(p, m)| p != from && index.parent_of(m).is_some_and(|(s, _)| s == from)).collect();
            meetings.sort_by(|a, b| a.0.cmp(&b.0));
            for (path, meeting) in meetings {
                renames.push((path.clone(), placed(path, meeting, &id)?));
            }
        }
        (old, id, renames)
    };
    for (_, to) in &renames {
        if renames.iter().filter(|(_, t)| t == to).count() > 1 {
            return Err(bad(format!(
                "two meeting pages would both move to {to}: one page per series per date — merge them first"
            ))
            .into());
        }
        if !matches!(store.files.read_prefix(to, 0), Err(ReadError::Missing)) {
            return Err(bad(format!("destination already exists: {to}")).into());
        }
    }
    let renaming = rename(&renames, store, today)?;
    let again = format!("pinax mv {old} --neutral");
    let plan = commit_plan(pages, (from, page), &renames, &renaming.rewritten, &again, claims)?;
    let mut said: Vec<String> = renames.iter().map(|(s, d)| format!("renamed {s} → {d}")).collect();
    let names: Vec<&str> = renaming.rewritten.iter().map(RelPath::as_str).collect();
    let listed = if names.is_empty() { String::new() } else { format!(": {}", names.join(", ")) };
    said.push(format!("{} link(s) rewritten in {} file(s){listed}", renaming.total, names.len()));
    let folder = (old != new).then(|| RelPath::new(&format!("resources/{old}")).ok()).flatten();
    let stems = (old != new).then_some((old, new));
    Ok(Neutral { renaming, said, folder, plan, stems })
}

/// Where the meeting page `page` at `path` of the series `id` belongs: its date from its file name, else its
/// `created`; a page with neither cannot be placed.
fn placed(path: &RelPath, page: &Page, id: &str) -> Result<RelPath, Refusal> {
    let created = || page.text("created").and_then(|c| c.parse().ok());
    let date = meeting_date(path).or_else(created).ok_or_else(|| {
        bad(format!(
            "{path} is a meeting page with no date (none in its file name, no valid `created`): set `created` to the \
             meeting's date, then run this again"
        ))
    })?;
    Ok(meeting_path(id, date))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use pinax_kernel::store::MemoryStore;
    use pinax_pages::resolve::store_pages;

    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn today() -> Date {
        "2026-12-16".parse().expect("a date")
    }

    const PERSON: &str = "---\ntitle: pat\ntags: [person]\n---\n";
    const SERIES: &str = "---\ntitle: Sync\ntags: [series]\nwith:\n  - \"[[pat]]\"\n---\n";

    #[test]
    fn a_series_gets_an_id_and_its_meeting_follows() {
        let files = [
            ("resources/pat.md", PERSON),
            ("resources/sync.md", SERIES),
            ("resources/sync/2026-12-09-sync.md", "---\ntitle: M\nparent: \"[[sync]]\"\n---\n"),
        ];
        let listed: Vec<RelPath> = files.iter().map(|(p, _)| path(p)).collect();
        let store = files.iter().fold(MemoryStore::new(), |s, (p, t)| s.with(path(p), *t));
        let extra = BTreeSet::new();
        let store = Store { files: &store, listed: &listed, extra: &extra };
        let pages = store_pages(&listed, store.files);
        let at = LocalDateTime::new(today(), 9, 0, 0).expect("a time");
        let done = neutral(&path("resources/sync.md"), &store, &pages, at, today(), &|_, _| false).expect("renamed");
        let (old, id) = done.stems.clone().expect("a new stem");
        assert_eq!(old, "sync");
        assert!(is_neutral(&id));
        assert_eq!(
            done.said[1],
            format!("renamed resources/sync/2026-12-09-sync.md → resources/{id}/2026-12-09-{id}.md")
        );
        let meeting = &done.renaming.writes.iter().find(|(p, _)| p.as_str().contains("2026-12-09")).expect("moved").1;
        assert!(meeting.contains(&format!("parent: \"[[{id}]]\"\n")), "its parent link follows: {meeting}");
        assert_eq!(done.folder, Some(path("resources/sync")));
        assert!(done.plan.is_empty(), "the person page is not rewritten");
    }
}
