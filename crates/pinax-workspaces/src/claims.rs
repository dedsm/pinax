//! Claims and where a folder stands (brain.py 13465–13489, 13565–13592, 13625–13756, and `cmd_check`'s claim
//! findings, 2616–2619 and 3312–3318): a live page claims a workspace by listing its identity in `repos:` (a page done,
//! archived or under `archive/` claims nothing, so finishing a project releases its repository), one live page per
//! workspace, and a claim must be an identity a shared store can use. `where` names the page that claims the most
//! specific of a folder's candidates, else the answer workspaces.md keeps, else the pages it looks like; its text,
//! its `--json` and `--all` are written here (the published output), as `track` and `ignore` refuse.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::LazyLock;

use pinax_kernel::date::Date;
use pinax_kernel::finding::{Finding, Rule, Severity};
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::ReadError;
use pinax_pages::page::{Page, Value, reference, strip};
use pinax_pages::schema::{Bucket, Status};
use regex::Regex;
use serde::Serialize;

use crate::file::File;
use crate::identity::{Kind, Workspace};
use crate::suggest::{areas, suggest};

/// A `repos:` entry that is no workspace identity a shared store can use.
pub const CLAIM: Rule = Rule::new("workspaces.claim");
/// A workspace two live pages claim.
pub const CLAIMED_TWICE: Rule = Rule::new("workspaces.claimed-twice");

/// The field a page claims workspaces in.
pub const FIELD: &str = "repos";

/// The store's pages with frontmatter, by path, in discovery's order.
pub type Pages = [(RelPath, Page)];

/// The forms a claim may take: the home or a path under it, a root commit (and a subfolder), a host and a path.
static IDENTITY: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [r"^~(/[^/].*)?$", r"^git:[0-9a-f]{7,40}(//.+)?$", r"^[a-z0-9-]+(\.[a-z0-9-]+)+/[^/\s].*$"]
        .iter()
        .map(|p| Regex::new(p).unwrap_or_else(|e| unreachable!("a valid pattern: {e}")))
        .collect()
});

/// Why `claim` (a `repos:` entry) is no identity a shared store can use, or none when it is one. An absolute path is
/// refused because it names a place on one machine.
pub fn claim_problem(claim: &str) -> Option<&'static str> {
    let c = strip(claim);
    if c.starts_with('/') {
        return Some("is an absolute path, which only means something on one machine — use ~/…");
    }
    if IDENTITY.iter().any(|re| re.is_match(c)) {
        return None;
    }
    Some(
        "is not a workspace identity — use host/owner/repo, git:<root-commit>, or ~/path (`pinax track` writes the \
         right form)",
    )
}

/// The `repos:` entries of `page`, when it holds a list.
fn repos(page: &Page) -> &[String] {
    match page.get(FIELD) {
        Some(Value::List(items)) => items,
        _ => &[],
    }
}

/// The errors of the page at `path`: each `repos:` entry that is no identity.
pub fn findings(path: &RelPath, page: &Page) -> Vec<Finding> {
    repos(page)
        .iter()
        .filter_map(|claim| {
            claim_problem(claim).map(|why| Finding::error(CLAIM, path, format!("repos entry '{claim}' {why}")))
        })
        .collect()
}

/// The page's status as Python prints it (`None` when it has none).
fn status_of(page: &Page) -> String {
    page.get("status").map_or_else(|| "None".to_owned(), Value::to_python_str)
}

/// Whether the page at `path` is finished: done, archived, or under `archive/`. A finished page claims nothing and
/// is suggested for nothing.
pub fn finished(path: &RelPath, page: &Page) -> bool {
    let finished = [Status::Done, Status::Archived].map(Status::name);
    page.text("status").is_some_and(|s| finished.contains(&s))
        || path.as_str().strip_prefix(Bucket::Archive.dir()).is_some_and(|rest| rest.starts_with('/'))
}

/// Whether the page at `path` claims a workspace: a live page (not finished) with `repos` entries (brain.py 13478
/// `_claims` of the one page).
pub fn claims_one(path: &RelPath, page: &Page) -> bool {
    !finished(path, page) && !repos(page).is_empty()
}

/// Each claimed identity, a trailing `/` dropped, with the live pages that claim it in the store's order.
pub fn claims(pages: &Pages) -> BTreeMap<String, Vec<&(RelPath, Page)>> {
    let mut out: BTreeMap<String, Vec<&(RelPath, Page)>> = BTreeMap::new();
    for entry in pages.iter().filter(|(path, page)| !finished(path, page)) {
        for claim in repos(&entry.1) {
            out.entry(strip(claim).trim_end_matches('/').to_owned()).or_default().push(entry);
        }
    }
    out
}

/// The pages `owners` as links name them, joined.
fn named(owners: &[&(RelPath, Page)]) -> String {
    owners.iter().map(|(path, _)| reference(path.as_str())).collect::<Vec<_>>().join(", ")
}

/// An error for each workspace more than one live page claims: one live page per workspace.
pub fn claimed_twice(pages: &Pages) -> Vec<Finding> {
    claims(pages)
        .into_iter()
        .filter(|(_, owners)| owners.len() > 1)
        .map(|(key, owners)| {
            let why = format!(
                "repos: '{key}' is claimed by {} — one live page per workspace (an area can claim a repo several \
                 projects share; a project can claim a subfolder with //path)",
                named(&owners)
            );
            Finding::bare(Severity::Error, CLAIMED_TWICE, why)
        })
        .collect()
}

/// What `track` does with the page: it claims the workspace already, or adds the claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Track {
    Already,
    Adds,
}

/// Whether the page at `path` may claim `key` among `pages`: a finished page claims nothing, and a workspace another
/// live page claims is refused (one page per workspace).
pub fn track(path: &RelPath, page: &Page, key: &str, pages: &Pages) -> Result<Track, Refusal> {
    if finished(path, page) {
        let why = format!("{path} is {} — a finished page claims nothing", status_of(page));
        return Err(Refusal::new(RefusalCode::BadValue, why));
    }
    let others: Vec<(RelPath, Page)> = pages.iter().filter(|(p, _)| p != path).cloned().collect();
    if let Some(owners) = claims(&others).get(key) {
        let why = format!(
            "'{key}' is already claimed by {} — one page per workspace; claim a subfolder with --subdir, or move the \
             claim",
            reference(owners[0].0.as_str())
        );
        return Err(Refusal::new(RefusalCode::BadValue, why));
    }
    Ok(if repos(page).iter().any(|c| c == key) { Track::Already } else { Track::Adds })
}

/// Whether `ignore` may record `key`: a workspace a live page claims is that page's to release first.
pub fn untracked(key: &str, pages: &Pages) -> Result<(), Refusal> {
    match claims(pages).get(key) {
        Some(owners) => Err(Refusal::new(
            RefusalCode::BadValue,
            format!(
                "'{key}' is tracked by {} — remove it from that page's `repos:` first",
                reference(owners[0].0.as_str())
            ),
        )),
        None => Ok(()),
    }
}

/// Where a folder stands: in the store itself, or in a workspace.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Where {
    /// The folder is the store, or inside it (`state` is always `store`).
    Store {
        state: &'static str,
        dir: String,
    },
    Workspace(Located),
}

/// A folder's workspace and its state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Located {
    pub dir: String,
    pub workspace: String,
    pub sub: String,
    pub kind: Kind,
    pub root: String,
    #[serde(flatten)]
    pub state: State,
}

/// A workspace's state, `claim` the candidate that decided it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum State {
    Tracked { claim: String, page: String, status: Option<Value>, next: Option<Value>, others: Vec<String> },
    Ignored { claim: String },
    Snoozed { claim: String, until: String },
    Undecided { candidates: Vec<String>, areas: Vec<String> },
}

impl Where {
    /// The store itself, `dir` the folder.
    pub fn store(dir: &Path) -> Where {
        Where::Store { state: "store", dir: dir.display().to_string() }
    }

    /// Where `dir` stands in `ws`, among the store's `pages`, workspaces.md read by `file` only when no page claims it,
    /// on `today`: the live page that claims its most specific candidate, else the first candidate workspaces.md
    /// ignores or snoozes past today, else undecided with the pages it looks like and the live areas.
    pub fn locate(
        dir: &Path,
        ws: &Workspace,
        pages: &Pages,
        file: impl FnOnce() -> Result<File, ReadError>,
        today: Date,
    ) -> Result<Where, ReadError> {
        let located = |state| {
            Where::Workspace(Located {
                dir: dir.display().to_string(),
                workspace: ws.key.clone(),
                sub: ws.sub.clone(),
                kind: ws.kind,
                root: ws.root.display().to_string(),
                state,
            })
        };
        let candidates = ws.candidates();
        let claimed = claims(pages);
        if let Some((claim, owners)) = candidates.iter().find_map(|c| claimed.get(c).map(|o| (c, o))) {
            let (_, owner) = owners[0];
            return Ok(located(State::Tracked {
                claim: claim.clone(),
                page: reference(owners[0].0.as_str()).to_owned(),
                status: owner.get("status").cloned(),
                next: owner.get("next").cloned(),
                others: owners[1..].iter().map(|(p, _)| reference(p.as_str()).to_owned()).collect(),
            }));
        }
        let file = file()?;
        for claim in &candidates {
            if file.ignored.contains_key(claim) {
                return Ok(located(State::Ignored { claim: claim.clone() }));
            }
            let until = file.snoozed.get(claim).and_then(|d| d.parse::<Date>().ok());
            if let Some(until) = until.filter(|until| *until >= today) {
                return Ok(located(State::Snoozed { claim: claim.clone(), until: until.to_string() }));
            }
        }
        Ok(located(State::Undecided { candidates: suggest(ws, pages), areas: areas(pages) }))
    }

    /// `where`'s text, `store` the store's path as it is named (its links resolved).
    pub fn lines(&self, store: &Path) -> Vec<String> {
        let Where::Workspace(at) = self else {
            return vec![format!("inside the pinax store itself ({})", store.display())];
        };
        let sub = if at.sub.is_empty() { String::new() } else { format!("  (subfolder {})", at.sub) };
        let mut lines = vec![format!("workspace  {}{sub}", at.workspace)];
        match &at.state {
            State::Tracked { claim, page, status, .. } => {
                let status = status.as_ref().map_or_else(|| "None".to_owned(), Value::to_python_str);
                lines.push(format!("tracked    by {page} ({status}) via '{claim}'"));
            }
            State::Ignored { claim } => lines.push(format!("ignored    via '{claim}' (workspaces.md)")),
            State::Snoozed { claim, until } => lines.push(format!("snoozed    until {until} via '{claim}'")),
            State::Undecided { candidates, .. } => {
                lines.push("undecided  — pinax track <page> | pinax ignore | pinax snooze".to_owned());
                if !candidates.is_empty() {
                    lines.push(format!("likely     {}", candidates.join(", ")));
                }
            }
        }
        lines
    }
}

/// `where --all`: every claim with the pages that make it, then every ignored and every snoozed workspace, each by
/// its identity.
pub fn all(pages: &Pages, file: &File) -> Vec<String> {
    let mut lines: Vec<String> =
        claims(pages).iter().map(|(key, owners)| format!("tracked   {key}  → {}", named(owners))).collect();
    lines.extend(file.ignored.iter().map(|(key, since)| {
        if since.is_empty() { format!("ignored   {key}") } else { format!("ignored   {key}  (since {since})") }
    }));
    lines.extend(file.snoozed.iter().map(|(key, until)| format!("snoozed   {key}  until {until}")));
    lines
}

#[cfg(test)]
pub(crate) mod tests {
    use pinax_kernel::store::MemoryStore;
    use pinax_pages::resolve::store_pages;

    use super::*;

    /// The store's pages read from `texts` (each path and its text), in discovery's order.
    pub(crate) fn read(texts: &[(&str, String)]) -> Vec<(RelPath, Page)> {
        let mut store = MemoryStore::new();
        let mut files = Vec::new();
        for (path, text) in texts {
            let path = RelPath::new(path).expect("a path");
            store = store.with(path.clone(), text.as_bytes());
            files.push(path);
        }
        store_pages(&files, &store)
    }

    fn page(path: &'static str, status: &str, claims: &[&str]) -> (&'static str, String) {
        let items: String = claims.iter().map(|c| format!("  - {c}\n")).collect();
        (path, format!("---\ntitle: T\nkind: project\nstatus: {status}\nrepos:\n{items}---\n"))
    }

    #[test]
    fn a_claim_is_an_identity_a_shared_store_can_use() {
        for ok in ["~", "~/a b", "git:3f9c2a1", "git:3f9c2a1b0c4d//sub/dir", "github.com/x/y", "a-b.c-d.io/p"] {
            assert_eq!(claim_problem(ok), None, "{ok}");
        }
        for bad in ["~/", "~//x", "git:3f9c", "git:XYZ1234", "Github.com/x/y", "localhost/x", "github.com//x", "x"] {
            assert!(claim_problem(bad).is_some_and(|w| w.starts_with("is not a workspace identity")), "{bad}");
        }
        assert!(claim_problem(" /srv/x").is_some_and(|w| w.starts_with("is an absolute path")));
    }

    #[test]
    fn a_finished_page_claims_nothing() {
        let pages = read(&[
            page("projects/a.md", "active", &["e.com/x/y/", "e.com/x/y"]),
            page("projects/b.md", "done", &["e.com/x/y"]),
            page("archive/c.md", "active", &["e.com/x/y"]),
            page("areas/d.md", "blocked", &["e.com/x/y"]),
        ]);
        let claimed = claims(&pages);
        let owners: Vec<&str> = claimed["e.com/x/y"].iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(owners, ["projects/a.md", "projects/a.md", "areas/d.md"]);
        assert_eq!(claimed_twice(&pages).len(), 1);
        let at = |path: &str| pages.iter().find(|(p, _)| p.as_str() == path).expect("the page");
        let (path, b) = at("projects/b.md");
        assert_eq!(
            track(path, b, "e.com/z", &pages).map_err(|r| r.message().to_owned()),
            Err("projects/b.md is done — a finished page claims nothing".to_owned())
        );
        let (path, d) = at("areas/d.md");
        assert_eq!(
            track(path, d, "e.com/x/y", &pages).map_err(|r| r.message().to_owned()),
            Err("'e.com/x/y' is already claimed by a — one page per workspace; claim a subfolder with --subdir, or \
                 move the claim"
                .to_owned())
        );
        let (path, a) = at("projects/a.md");
        assert_eq!(track(path, a, "e.com/x/y/", &pages), Ok(Track::Already));
        assert_eq!(untracked("e.com/x/y", &pages).map_err(|r| r.code()), Err(RefusalCode::BadValue));
    }
}
