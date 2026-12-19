//! The activity clock (brain.py 6993–7168, 7605–7926 less the cache and the time budget, ST20; `cmd_activity`
//! 11990–12016): the date of each page's last substantive activity, and the text and JSON `pinax activity` prints.
//!
//! "Quiet" means nobody did anything with a page, and a stamp ritual must not reset it: setting `verified`, `next` or
//! `due` is bookkeeping, not work. A page's activity is the newest of (a) a commit that changed its substance (a body
//! line outside the generated regions, or its `status:` line); (b) the same change, uncommitted (dated today); (c) a
//! log line naming it, added by a commit that did not change only the page's frontmatter; (d) its `created` date.
//! Dates are author dates (a rebase rewrites committer dates). Mechanical commits (Pinax's and brain's: a `sync:`
//! subject or another the kernel's message language names mechanical, or a mechanical trailer whose value is `true`)
//! and merge commits do not count; the merged commits do. Without the history (no repository, a shallow clone, a git
//! read that fails) the clock is degraded and every page is dated by its `created` alone.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use pinax_capture::log::{ARCHIVE_DIR, LOG};
use pinax_kernel::date::Date;
use pinax_kernel::message::is_mechanical_commit;
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::{Page, Value};
use pinax_pages::schema::Bucket;
use serde::Serialize;

use crate::ports::{BlobId, ChangeKind, Commit, History, HistoryError, Repository};
use crate::substance::{decode, log_net, log_targets, raw_body, stems, substance};

/// How many commits' blobs are read in one batch.
const CHUNK: usize = 200;

/// The remedy for a degraded clock (brain's `TOKEN_TABLE['clock']`).
pub const REMEDY: &str = "run `pinax activity --warm` (a shallow clone: git fetch --unshallow)";

/// Whether the clock read the history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Ok,
    /// It could not, and why: every date is the page's `created`.
    Degraded(Degraded),
}

/// Why the clock could not read the history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Degraded {
    /// The store is no git repository.
    NotARepository,
    /// A shallow clone: its history is incomplete.
    Shallow,
    /// git could not say what the repository holds (its words).
    GitFailed(String),
    /// A read of the history failed (`git <verb>: <why>`, or a blob that does not decrypt).
    ReadFailed(String),
}

impl fmt::Display for Degraded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Degraded::NotARepository => f.write_str("not a git repository"),
            Degraded::Shallow => f.write_str("shallow clone: the history is incomplete"),
            Degraded::GitFailed(why) => write!(f, "git failed: {why}"),
            Degraded::ReadFailed(why) => f.write_str(why),
        }
    }
}

/// What dates a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Evidence {
    /// Its `created` date.
    Created,
    /// A commit that changed its substance.
    Commit(String),
    /// A log line naming it, added by a commit.
    LogEntry(String),
    /// A substantive change not committed yet.
    Uncommitted,
    /// For an area: a descendant's activity.
    Descendant(RelPath, Box<Evidence>),
}

impl fmt::Display for Evidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let short = |id: &str| id.chars().take(7).collect::<String>();
        match self {
            Evidence::Created => f.write_str("created"),
            Evidence::Commit(id) => write!(f, "commit {}", short(id)),
            Evidence::LogEntry(id) => write!(f, "log entry in commit {}", short(id)),
            Evidence::Uncommitted => f.write_str("uncommitted change"),
            Evidence::Descendant(path, evidence) => write!(f, "descendant {path}: {evidence}"),
        }
    }
}

/// A page's activity: its date, and what dates it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dated {
    pub date: Date,
    pub evidence: Evidence,
}

/// What the clock found: its state, and each page's activity (a page with no date has none).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Activity {
    pub state: State,
    pub dates: BTreeMap<RelPath, Dated>,
}

/// A page the clock dates: its path, and its frontmatter when it has any.
pub type Dating<'a> = (&'a RelPath, Option<&'a Page>);

/// What a history entry records of a page: its date, whether a commit or a log line dated it, and the commit.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    date: Date,
    log: bool,
    commit: String,
}

/// Every path of the store the history read covers: the page buckets, log.md and the log's archives.
pub fn clock_paths() -> Vec<&'static str> {
    Bucket::ALL.iter().map(|b| b.dir()).chain([LOG, ARCHIVE_DIR]).collect()
}

/// The page buckets.
fn page_buckets() -> Vec<&'static str> {
    Bucket::ALL.iter().map(|b| b.dir()).collect()
}

fn is_page_path(p: &RelPath) -> bool {
    let p = p.as_str();
    p.ends_with(".md") && p.split_once('/').is_some_and(|(top, _)| Bucket::of_dir(top).is_some())
}

/// log.md, or a markdown file anywhere under the archives' folder (brain's `_is_log_path`, which reads deeper than
/// the archives `rotate-log` writes: a line moved into any of them is no new entry).
fn is_log_path(p: &RelPath) -> bool {
    let p = p.as_str();
    p == LOG || (p.starts_with(&format!("{ARCHIVE_DIR}/")) && p.ends_with(".md"))
}

/// Dates `path` by `entry` when it is newer than what dates it already (or as new, unless `strict`).
fn bump(dates: &mut BTreeMap<RelPath, Entry>, path: &RelPath, entry: Entry, strict: bool) {
    let newer = match dates.get(path) {
        None => true,
        Some(cur) => entry.date > cur.date || (!strict && entry.date == cur.date),
    };
    if newer {
        dates.insert(path.clone(), entry);
    }
}

/// The plaintext of `id` from `blobs` as text, or a read error naming it.
fn blob_text(blobs: &BTreeMap<BlobId, Vec<u8>>, id: &BlobId) -> Result<String, HistoryError> {
    blobs.get(id).map(|b| decode(b)).ok_or_else(|| HistoryError(format!("git cat-file: {}: missing", id.0)))
}

/// Folds `commits` (oldest first) into each page's history entry.
fn apply(history: &dyn History, commits: &[Commit]) -> Result<BTreeMap<RelPath, Entry>, HistoryError> {
    let mut pages: BTreeSet<RelPath> = BTreeSet::new();
    let mut dates: BTreeMap<RelPath, Entry> = BTreeMap::new();
    for chunk in commits.chunks(CHUNK) {
        let mut need = Vec::new();
        for change in chunk.iter().flat_map(|c| &c.changes) {
            let (page, log) = (is_page_path(&change.path), is_log_path(&change.path));
            if !(page || log) {
                continue;
            }
            // A deleted log file's lines count as removed (a move out of it).
            if let (Some(old), true) = (&change.old, change.kind == ChangeKind::Modified || log) {
                need.push((old.clone(), change.path.clone()));
            }
            if let Some(new) = &change.new {
                need.push((new.clone(), change.path.clone()));
            }
        }
        let blobs = history.blobs(&need)?;
        let mut cache: BTreeMap<BlobId, (crate::substance::Substance, Option<String>)> = BTreeMap::new();
        let mut read = |id: Option<&BlobId>| -> Result<(crate::substance::Substance, Option<String>), HistoryError> {
            let Some(id) = id else { return Ok((substance(None), None)) };
            if let Some(found) = cache.get(id) {
                return Ok(found.clone());
            }
            let t = blob_text(&blobs, id)?;
            let found = (substance(Some(&t)), raw_body(Some(&t)));
            cache.insert(id.clone(), found.clone());
            Ok(found)
        };
        for commit in chunk {
            let mut touched: BTreeMap<RelPath, bool> = BTreeMap::new();
            let mut fm_only: BTreeSet<RelPath> = BTreeSet::new();
            let mut logs = Vec::new();
            for change in &commit.changes {
                let path = &change.path;
                if is_log_path(path) {
                    let old = change.old.as_ref().filter(|_| change.kind != ChangeKind::Added);
                    let new = change.new.as_ref().filter(|_| change.kind != ChangeKind::Deleted);
                    logs.push((
                        old.map(|id| blob_text(&blobs, id)).transpose()?,
                        new.map(|id| blob_text(&blobs, id)).transpose()?,
                    ));
                } else if is_page_path(path) {
                    match change.kind {
                        ChangeKind::Deleted => {
                            pages.remove(path);
                            dates.remove(path);
                        }
                        ChangeKind::Added => {
                            pages.insert(path.clone());
                            let (new, _) = read(change.new.as_ref())?;
                            touched.insert(path.clone(), substance(None) != new);
                        }
                        ChangeKind::Modified => {
                            pages.insert(path.clone());
                            let (old, old_body) = read(change.old.as_ref())?;
                            let (new, new_body) = read(change.new.as_ref())?;
                            // Not substantive, and the body byte for byte the same: the change was confined to the
                            // frontmatter (the status line is substance).
                            if old == new && old_body == new_body {
                                fm_only.insert(path.clone());
                            }
                            touched.insert(path.clone(), old != new);
                        }
                    }
                }
            }
            if is_mechanical_commit(&commit.subject, &commit.trailers) {
                continue;
            }
            for (path, changed) in &touched {
                if *changed {
                    bump(&mut dates, path, Entry { date: commit.date, log: false, commit: commit.id.clone() }, false);
                }
            }
            if logs.is_empty() {
                continue;
            }
            let stems = stems(&pages);
            for line in log_net(&logs) {
                for path in log_targets(&line, &pages, &stems) {
                    // Not when the commit changed only the page's frontmatter: a review stamp with a "reviewed [[p]]"
                    // entry is no work. A body link rewrite or a reflow with an entry still counts.
                    if fm_only.contains(path) {
                        continue;
                    }
                    bump(&mut dates, path, Entry { date: commit.date, log: true, commit: commit.id.clone() }, true);
                }
            }
        }
    }
    Ok(dates)
}

/// The pages whose working copy differs substantively from HEAD.
fn uncommitted(history: &dyn History) -> Result<BTreeSet<RelPath>, HistoryError> {
    let changed: Vec<_> = history
        .uncommitted(&page_buckets())?
        .into_iter()
        .filter(|c| c.kind != ChangeKind::Deleted && is_page_path(&c.path))
        .collect();
    let wanted: Vec<(BlobId, RelPath)> = changed
        .iter()
        .filter(|c| c.kind != ChangeKind::Added)
        .filter_map(|c| c.old.clone().map(|id| (id, c.path.clone())))
        .collect();
    let blobs = history.blobs(&wanted)?;
    let mut fresh = BTreeSet::new();
    for change in changed {
        let Some(working) = history.working(&change.path) else { continue };
        let old = match change.old.as_ref().filter(|_| change.kind != ChangeKind::Added) {
            Some(id) => Some(blob_text(&blobs, id)?),
            None => None,
        };
        if substance(old.as_deref()) != substance(Some(&decode(&working))) {
            fresh.insert(change.path);
        }
    }
    Ok(fresh)
}

/// The history's entries and the pages changed in the working tree, or why the clock is degraded.
fn history_read(history: &dyn History) -> Result<(BTreeMap<RelPath, Entry>, BTreeSet<RelPath>), Degraded> {
    match history.repository() {
        Repository::NotARepository => Err(Degraded::NotARepository),
        Repository::Failed(why) => Err(Degraded::GitFailed(why)),
        Repository::Shallow => Err(Degraded::Shallow),
        // No commit yet: nothing but `created`.
        Repository::Empty => Ok((BTreeMap::new(), BTreeSet::new())),
        Repository::Ready => {
            let read = || -> Result<_, HistoryError> {
                let commits = history.commits(&clock_paths())?;
                let dates = apply(history, &commits)?;
                Ok((dates, uncommitted(history)?))
            };
            read().map_err(|HistoryError(why)| Degraded::ReadFailed(why))
        }
    }
}

/// Each page of `pages`' last activity, with the clock's state, `today` dating an uncommitted change.
pub fn read(history: &dyn History, pages: &[Dating<'_>], today: Date) -> Activity {
    let (state, hist, fresh) = match history_read(history) {
        Ok((hist, fresh)) => (State::Ok, hist, fresh),
        Err(why) => (State::Degraded(why), BTreeMap::new(), BTreeSet::new()),
    };
    let mut dates = BTreeMap::new();
    for (path, page) in pages {
        let created = page.and_then(|p| p.get("created")).map(Value::to_python_str);
        let mut best =
            created.and_then(|c| c.parse::<Date>().ok()).map(|date| Dated { date, evidence: Evidence::Created });
        if let Some(h) = hist.get(*path)
            && best.as_ref().is_none_or(|b| h.date >= b.date)
        {
            let evidence =
                if h.log { Evidence::LogEntry(h.commit.clone()) } else { Evidence::Commit(h.commit.clone()) };
            best = Some(Dated { date: h.date, evidence });
        }
        if fresh.contains(*path) {
            best = Some(Dated { date: today, evidence: Evidence::Uncommitted });
        }
        if let Some(best) = best {
            dates.insert((*path).clone(), best);
        }
    }
    Activity { state, dates }
}

/// The line a reader of quiet prints when the clock is degraded (none when it is ok): `q --stale` on stderr.
pub fn warning(activity: &Activity) -> Option<String> {
    match &activity.state {
        State::Ok => None,
        State::Degraded(why) => {
            Some(format!("activity clock degraded ({why}): quiet is judged on `created` only — {REMEDY}"))
        }
    }
}

/// `pinax activity`'s text: the degraded clock's note for stderr (none when it is ok), and one line per dated page
/// for stdout, `<date>  <path>  (<evidence>)`, by path.
pub fn text(activity: &Activity) -> (Option<String>, String) {
    let note = match &activity.state {
        State::Ok => None,
        State::Degraded(why) => Some(format!("clock degraded: {why}")),
    };
    let lines = activity.dates.iter().map(|(path, d)| format!("{}  {path}  ({})\n", d.date, d.evidence)).collect();
    (note, lines)
}

/// The clock's state as the JSON outputs name it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ClockJson {
    pub state: &'static str,
    pub kind: &'static str,
    pub detail: Option<String>,
}

/// One page's activity as `pinax activity --json` prints it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DatedJson {
    pub date: String,
    pub evidence: String,
}

/// `pinax activity --json`'s document (uncontracted, brain's shape): the clock, and each dated page by path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ActivityJson {
    pub clock: ClockJson,
    pub pages: BTreeMap<String, DatedJson>,
}

/// The clock's state as JSON.
pub fn clock_json(activity: &Activity) -> ClockJson {
    let (state, detail) = match &activity.state {
        State::Ok => ("ok", None),
        State::Degraded(why) => ("degraded", Some(why.to_string())),
    };
    ClockJson { state, kind: "activity", detail }
}

/// `pinax activity --json`'s document.
pub fn json(activity: &Activity) -> ActivityJson {
    let pages = activity
        .dates
        .iter()
        .map(|(path, d)| (path.to_string(), DatedJson { date: d.date.to_string(), evidence: d.evidence.to_string() }))
        .collect();
    ActivityJson { clock: clock_json(activity), pages }
}
