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
use serde::{Serialize, Serializer};

use crate::file::File;
use crate::identity::{Kind, Workspace};
use crate::suggest::{areas, suggest};

pub const CLAIM: Rule = Rule::new("workspaces.claim");
pub const CLAIMED_TWICE: Rule = Rule::new("workspaces.claimed-twice");

pub const FIELD: &str = "repos";

pub type Pages = [(RelPath, Page)];

static IDENTITY: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [r"^~(/[^/].*)?$", r"^git:[0-9a-f]{7,40}(//.+)?$", r"^[a-z0-9-]+(\.[a-z0-9-]+)+/[^/\s].*$"]
        .iter()
        .map(|p| Regex::new(p).unwrap_or_else(|e| unreachable!("a valid pattern: {e}")))
        .collect()
});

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

fn repos(page: &Page) -> &[String] {
    match page.get(FIELD) {
        Some(Value::List(items)) => items,
        _ => &[],
    }
}

pub fn findings(path: &RelPath, page: &Page) -> Vec<Finding> {
    repos(page)
        .iter()
        .filter_map(|claim| {
            claim_problem(claim).map(|why| Finding::error(CLAIM, path, format!("repos entry '{claim}' {why}")))
        })
        .collect()
}

fn status_of(page: &Page) -> String {
    page.get("status").map_or_else(|| "None".to_owned(), Value::to_python_str)
}

pub fn finished(path: &RelPath, page: &Page) -> bool {
    let finished = [Status::Done, Status::Archived].map(Status::name);
    page.text("status").is_some_and(|s| finished.contains(&s))
        || path.as_str().strip_prefix(Bucket::Archive.dir()).is_some_and(|rest| rest.starts_with('/'))
}

pub fn claims_one(path: &RelPath, page: &Page) -> bool {
    !finished(path, page) && !repos(page).is_empty()
}

pub fn claims(pages: &Pages) -> BTreeMap<String, Vec<&(RelPath, Page)>> {
    let mut out: BTreeMap<String, Vec<&(RelPath, Page)>> = BTreeMap::new();
    for entry in pages.iter().filter(|(path, page)| !finished(path, page)) {
        for claim in repos(&entry.1) {
            out.entry(strip(claim).trim_end_matches('/').to_owned()).or_default().push(entry);
        }
    }
    out
}

fn named(owners: &[&(RelPath, Page)]) -> String {
    owners.iter().map(|(path, _)| reference(path.as_str())).collect::<Vec<_>>().join(", ")
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Track {
    Already,
    Adds,
}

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

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Where {
    Store { state: &'static str, dir: String },
    Workspace(Located),
}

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

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum State {
    Tracked {
        claim: String,
        #[serde(serialize_with = "by_reference")]
        page: RelPath,
        status: Option<Value>,
        next: Option<Value>,
        others: Vec<String>,
    },
    Ignored {
        claim: String,
    },
    Snoozed {
        claim: String,
        until: String,
    },
    Undecided {
        candidates: Vec<String>,
        areas: Vec<String>,
    },
}

fn by_reference<S: Serializer>(page: &RelPath, to: S) -> Result<S::Ok, S::Error> {
    to.serialize_str(reference(page.as_str()))
}

impl Where {
    pub fn store(dir: &Path) -> Where {
        Where::Store { state: "store", dir: dir.display().to_string() }
    }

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
            let (path, owner) = owners[0];
            return Ok(located(State::Tracked {
                claim: claim.clone(),
                page: path.clone(),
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

    pub fn lines(&self, store: &Path) -> Vec<String> {
        let Where::Workspace(at) = self else {
            return vec![format!("inside the pinax store itself ({})", store.display())];
        };
        let sub = if at.sub.is_empty() { String::new() } else { format!("  (subfolder {})", at.sub) };
        let mut lines = vec![format!("workspace  {}{sub}", at.workspace)];
        match &at.state {
            State::Tracked { claim, page, status, .. } => {
                let status = status.as_ref().map_or_else(|| "None".to_owned(), Value::to_python_str);
                let page = reference(page.as_str());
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
