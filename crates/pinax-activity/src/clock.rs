//! The activity clock (brain.py 6993–7347, 7605–7926; `_warm` and `cmd_activity` 11985–12016): the date of each
//! page's last substantive activity, the cache it keeps of what it folded, and the text and JSON `pinax activity`
//! prints.
//!
//! "Quiet" means nobody did anything with a page, and a stamp ritual must not reset it: setting `verified`, `next` or
//! `due` is bookkeeping, not work. A page's activity is the newest of (a) a commit that changed its substance (a body
//! line outside the generated regions, or its `status:` line); (b) the same change, uncommitted (dated today); (c) a
//! log line naming it, added by a commit that did not change only the page's frontmatter; (d) its `created` date.
//! Dates are author dates (a rebase rewrites committer dates). Mechanical commits (Pinax's and brain's: a `sync:`
//! subject or another the kernel's message language names mechanical, or a mechanical trailer whose value is `true`)
//! and merge commits do not count; the merged commits do. A page moved keeps its date: the clock pairs a commit's
//! deleted and added pages itself (`renames`). Without the history (no repository, a shallow clone, a git read that
//! fails, or one that runs past the time budget) the clock is degraded and every page is dated by its `created` alone.
//!
//! What the history read folds is kept between runs in the cache (`activity-v2.json`, its place the adapter's): the
//! head it read up to, the page set there (each page's blob id) and each page's history entry: paths, dates and ids
//! only, never page text, for the store is encrypted. A read reuses it at the same head, extends it from its head when
//! that is an ancestor of HEAD, and recomputes it otherwise, or when it is not a cache of these rules and these paths.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::time::Duration;

use pinax_capture::log::{ARCHIVE_DIR, LOG};
use pinax_kernel::clock::Clock;
use pinax_kernel::date::Date;
use pinax_kernel::message::is_mechanical_commit;
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::{Page, Value};
use pinax_pages::schema::Bucket;
use serde::{Deserialize, Serialize};

use crate::ports::{ActivityCache, BlobId, ChangeKind, Commit, History, HistoryError, Overrun, Repository};
use crate::renames;
use crate::substance::{Substance, decode, log_net, log_targets, raw_body, stems, substance};

/// How many commits' blobs are read in one batch.
const CHUNK: usize = 200;

/// The version of the clock's rules, which names its cache file: a cache of other rules is never read (brain's
/// `ACTIVITY_ALGO`).
pub const ALGO: u32 = 2;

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
    /// The read ran past its time budget, this one.
    Overrun(Duration),
}

impl fmt::Display for Degraded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Degraded::NotARepository => f.write_str("not a git repository"),
            Degraded::Shallow => f.write_str("shallow clone: the history is incomplete"),
            Degraded::GitFailed(why) => write!(f, "git failed: {why}"),
            Degraded::ReadFailed(why) => f.write_str(why),
            // Python's `{:g}` of the seconds: 2 s, 0.5 s.
            Degraded::Overrun(budget) => write!(f, "time budget exceeded ({} s)", budget.as_secs_f64()),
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

/// Where the clock reads from: the store's history, the cache it keeps of it, the clock that says today and how long
/// the read has taken, and the read's time budget (none: no limit, the full build).
#[derive(Clone, Copy)]
pub struct Sources<'a> {
    pub history: &'a dyn History,
    pub cache: &'a dyn ActivityCache,
    pub clock: &'a dyn Clock,
    pub budget: Option<Duration>,
}

/// What a history entry records of a page: its date, whether a commit or a log line dated it, and the commit.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    date: Date,
    log: bool,
    commit: String,
}

/// What the history read folds, commit by commit: the page set after the last commit read (each page's blob id), and
/// each page's history entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Folded {
    pages: BTreeMap<RelPath, BlobId>,
    dates: BTreeMap<RelPath, Entry>,
}

/// Every path of the store the history read covers: the page buckets, log.md and the log's archives.
pub fn clock_paths() -> Vec<&'static str> {
    Bucket::ALL.iter().map(|b| b.dir()).chain([LOG, ARCHIVE_DIR]).collect()
}

/// The name of the cache file of these rules.
pub fn cache_name() -> String {
    format!("activity-v{ALGO}.json")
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
    blobs.get(id).map(|b| decode(b)).ok_or_else(|| HistoryError::Failed(format!("git cat-file: {}: missing", id.0)))
}

/// The time a read has left: the clock's time elapsed against the budget's end.
struct Timer<'a> {
    clock: &'a dyn Clock,
    /// The time elapsed at which the budget runs out; none: no limit.
    until: Option<Duration>,
}

impl<'a> Timer<'a> {
    fn start(clock: &'a dyn Clock, budget: Option<Duration>) -> Timer<'a> {
        Timer { clock, until: budget.map(|b| clock.elapsed() + b) }
    }

    /// The time left (none: no limit), or `Overrun` when there is none (brain's `_remaining`).
    fn left(&self) -> Result<Option<Duration>, Overrun> {
        let Some(until) = self.until else { return Ok(None) };
        match until.checked_sub(self.clock.elapsed()) {
            Some(left) if !left.is_zero() => Ok(Some(left)),
            _ => Err(Overrun),
        }
    }
}

/// Folds `commits` (oldest first, after what `folded` holds) into the page set and each page's history entry.
fn apply(
    history: &dyn History,
    commits: &[Commit],
    folded: &mut Folded,
    timer: &Timer<'_>,
) -> Result<(), HistoryError> {
    for chunk in commits.chunks(CHUNK) {
        let mut need = Vec::new();
        for commit in chunk {
            let adds_a_page = commit.changes.iter().any(|c| c.kind == ChangeKind::Added && is_page_path(&c.path));
            for change in &commit.changes {
                let (page, log) = (is_page_path(&change.path), is_log_path(&change.path));
                if !(page || log) {
                    continue;
                }
                // A deleted log file's lines count as removed (a move out of it); a deleted page is read when the
                // commit adds one, which it may have moved to.
                let old_wanted = match change.kind {
                    ChangeKind::Modified => true,
                    ChangeKind::Deleted => log || adds_a_page,
                    ChangeKind::Added => false,
                };
                if let (Some(old), true) = (&change.old, old_wanted) {
                    need.push((old.clone(), change.path.clone()));
                }
                if let (Some(new), false) = (&change.new, change.kind == ChangeKind::Deleted) {
                    need.push((new.clone(), change.path.clone()));
                }
            }
        }
        let blobs = history.blobs(&need, timer.left()?)?;
        let mut cache: BTreeMap<BlobId, (Substance, Option<String>)> = BTreeMap::new();
        let mut read = |id: Option<&BlobId>| -> Result<(Substance, Option<String>), HistoryError> {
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
            timer.left()?;
            let (mut dels, mut adds, mut mods, mut logs) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            let mut gone = Vec::new();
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
                    match (change.kind, &change.old, &change.new) {
                        (ChangeKind::Deleted, Some(old), _) => dels.push((path.clone(), old.clone())),
                        (ChangeKind::Deleted, None, _) => gone.push(path.clone()),
                        (ChangeKind::Added, _, Some(new)) => adds.push((path.clone(), new.clone())),
                        (ChangeKind::Modified, old, Some(new)) => mods.push((path.clone(), old.clone(), new.clone())),
                        // git names no blob: no page to read.
                        (ChangeKind::Added | ChangeKind::Modified, _, None) => {}
                    }
                }
            }
            let pairs =
                if dels.is_empty() || adds.is_empty() { Vec::new() } else { renames::pair(&dels, &adds, &blobs) };
            let paired_d: BTreeSet<&RelPath> = pairs.iter().map(|(d, _)| d).collect();
            let paired_a: BTreeSet<&RelPath> = pairs.iter().map(|(_, a)| a).collect();
            // page path -> whether this commit changed its substance; the pages whose change was frontmatter only.
            let mut touched: BTreeMap<RelPath, bool> = BTreeMap::new();
            let mut fm_only: BTreeSet<RelPath> = BTreeSet::new();
            for path in dels.iter().map(|(p, _)| p).chain(&gone) {
                folded.pages.remove(path);
                if !paired_d.contains(path) {
                    folded.dates.remove(path);
                }
            }
            let old_id: BTreeMap<&RelPath, &BlobId> = dels.iter().map(|(p, id)| (p, id)).collect();
            let new_id: BTreeMap<&RelPath, &BlobId> = adds.iter().map(|(p, id)| (p, id)).collect();
            for (d, a) in &pairs {
                if let Some(entry) = folded.dates.remove(d) {
                    folded.dates.insert(a.clone(), entry);
                }
                folded.pages.insert(a.clone(), new_id[a].clone());
                let (old, old_body) = read(Some(old_id[d]))?;
                let (new, new_body) = read(Some(new_id[a]))?;
                // Not substantive, and the body byte for byte the same: the change was confined to the frontmatter
                // (the status line is substance).
                if old == new && old_body == new_body {
                    fm_only.insert(a.clone());
                }
                touched.insert(a.clone(), old != new);
            }
            for (path, new) in adds.iter().filter(|(p, _)| !paired_a.contains(p)) {
                folded.pages.insert(path.clone(), new.clone());
                let (found, _) = read(Some(new))?;
                touched.insert(path.clone(), substance(None) != found);
            }
            for (path, old, new) in &mods {
                folded.pages.insert(path.clone(), new.clone());
                let (old, old_body) = read(old.as_ref())?;
                let (new, new_body) = read(Some(new))?;
                if old == new && old_body == new_body {
                    fm_only.insert(path.clone());
                }
                touched.insert(path.clone(), old != new);
            }
            if is_mechanical_commit(&commit.subject, &commit.trailers) {
                continue;
            }
            for (path, changed) in &touched {
                if *changed {
                    let entry = Entry { date: commit.date, log: false, commit: commit.id.clone() };
                    bump(&mut folded.dates, path, entry, false);
                }
            }
            if logs.is_empty() {
                continue;
            }
            let pages: BTreeSet<RelPath> = folded.pages.keys().cloned().collect();
            let stems = stems(&pages);
            for line in log_net(&logs) {
                for path in log_targets(&line, &pages, &stems) {
                    // Not when the commit changed only the page's frontmatter: a review stamp with a "reviewed [[p]]"
                    // entry is no work. A body link rewrite or a reflow with an entry still counts.
                    if fm_only.contains(path) {
                        continue;
                    }
                    let entry = Entry { date: commit.date, log: true, commit: commit.id.clone() };
                    bump(&mut folded.dates, path, entry, true);
                }
            }
        }
    }
    Ok(())
}

/// The pages whose working copy differs substantively from HEAD.
fn uncommitted(history: &dyn History, timer: &Timer<'_>) -> Result<BTreeSet<RelPath>, HistoryError> {
    let changed: Vec<_> = history
        .uncommitted(&page_buckets(), timer.left()?)?
        .into_iter()
        .filter(|c| c.kind != ChangeKind::Deleted && is_page_path(&c.path))
        .collect();
    let wanted: Vec<(BlobId, RelPath)> = changed
        .iter()
        .filter(|c| c.kind != ChangeKind::Added)
        .filter_map(|c| c.old.clone().map(|id| (id, c.path.clone())))
        .collect();
    let blobs = history.blobs(&wanted, timer.left()?)?;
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

/// The cache file's document (brain's, its keys sorted): the rules' version, the paths the history read covers, the
/// head it read up to, the page set there and each page's history entry, `[date, "commit" | "log", commit id]`.
#[derive(Debug, Serialize, Deserialize)]
struct CacheDoc {
    algo: u32,
    dates: BTreeMap<String, (String, String, String)>,
    head: String,
    pages: BTreeMap<String, String>,
    paths: Vec<String>,
}

/// The cache's evidence word for a commit's entry, and for a log line's.
const COMMIT: &str = "commit";
const LOG_ENTRY: &str = "log";

/// What the cache holds: the head it was read up to and what was folded there; none when there is no cache, or it is
/// not one of these rules and these paths, or any of it does not parse (brain's `_cache_read`).
fn cache_read(cache: &dyn ActivityCache) -> Option<(String, Folded)> {
    let doc: CacheDoc = serde_json::from_slice(&cache.read(&cache_name())?).ok()?;
    if doc.algo != ALGO || doc.paths != clock_paths() {
        return None;
    }
    let mut folded = Folded::default();
    for (path, id) in doc.pages {
        folded.pages.insert(RelPath::new(&path).ok()?, BlobId(id));
    }
    for (path, (date, kind, commit)) in doc.dates {
        let log = match kind.as_str() {
            COMMIT => false,
            LOG_ENTRY => true,
            _ => return None,
        };
        folded.dates.insert(RelPath::new(&path).ok()?, Entry { date: date.parse().ok()?, log, commit });
    }
    Some((doc.head, folded))
}

/// The cache's bytes for `folded`, read up to `head`: paths, dates and object ids only, never page text.
fn cache_bytes(head: &str, folded: &Folded) -> Vec<u8> {
    let doc = CacheDoc {
        algo: ALGO,
        dates: folded
            .dates
            .iter()
            .map(|(p, e)| {
                let kind = if e.log { LOG_ENTRY } else { COMMIT };
                (p.to_string(), (e.date.to_string(), kind.to_owned(), e.commit.clone()))
            })
            .collect(),
        head: head.to_owned(),
        pages: folded.pages.iter().map(|(p, id)| (p.to_string(), id.0.clone())).collect(),
        paths: clock_paths().into_iter().map(str::to_owned).collect(),
    };
    serde_json::to_vec(&doc).expect("a map of strings serializes")
}

/// The history's entries and the pages changed in the working tree, or why the clock is degraded (brain's
/// `_clock_history` and `_clock_uncommitted`). The cache is written once the history is read, before the working tree
/// is: a working-tree read that fails leaves a cache that is still right.
fn history_read(sources: &Sources<'_>) -> Result<(BTreeMap<RelPath, Entry>, BTreeSet<RelPath>), Degraded> {
    let timer = Timer::start(sources.clock, sources.budget);
    let overrun = || Degraded::Overrun(sources.budget.unwrap_or_default());
    let failed = |e: HistoryError| match e {
        HistoryError::Failed(why) => Degraded::ReadFailed(why),
        HistoryError::Overrun => overrun(),
    };
    let history = sources.history;
    let left = || timer.left().map_err(|Overrun| overrun());
    match history.repository(left()?).map_err(|Overrun| overrun())? {
        Repository::NotARepository => Err(Degraded::NotARepository),
        Repository::Failed(why) => Err(Degraded::GitFailed(why)),
        Repository::Shallow => Err(Degraded::Shallow),
        // No commit yet: nothing but `created`.
        Repository::Empty => Ok((BTreeMap::new(), BTreeSet::new())),
        Repository::Ready { head } => {
            let folded = match cache_read(sources.cache) {
                Some((cached, folded)) if cached == head => folded,
                found => {
                    let mut since = None;
                    let mut folded = Folded::default();
                    if let Some((cached, kept)) = found
                        && history.is_ancestor(&cached, &head, left()?).map_err(|Overrun| overrun())?
                    {
                        since = Some(cached);
                        folded = kept;
                    }
                    let commits = history.commits(since.as_deref(), &clock_paths(), left()?).map_err(failed)?;
                    apply(history, &commits, &mut folded, &timer).map_err(failed)?;
                    sources.cache.write(&cache_name(), &cache_bytes(&head, &folded));
                    folded
                }
            };
            Ok((folded.dates, uncommitted(history, &timer).map_err(failed)?))
        }
    }
}

/// Each page of `pages`' last activity, with the clock's state; today (the clock's) dates an uncommitted change.
pub fn read(sources: &Sources<'_>, pages: &[Dating<'_>]) -> Activity {
    let today = sources.clock.today();
    let (state, hist, fresh) = match history_read(sources) {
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

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};

    use pinax_kernel::date::LocalDateTime;

    use super::*;
    use crate::ports::Change;

    fn path(p: &str) -> RelPath {
        RelPath::new(p).expect("a store path")
    }

    fn date(d: &str) -> Date {
        d.parse().expect("a date")
    }

    /// A clock on 2026-12-09 whose time elapsed moves on by `step` each time it is read.
    struct Ticking {
        elapsed: Cell<Duration>,
        step: Duration,
    }

    impl Clock for Ticking {
        fn now(&self) -> LocalDateTime {
            LocalDateTime::new(date("2026-12-09"), 9, 0, 0).expect("a time")
        }

        fn elapsed(&self) -> Duration {
            let now = self.elapsed.get();
            self.elapsed.set(now + self.step);
            now
        }
    }

    fn ticking(step_ms: u64) -> Ticking {
        Ticking { elapsed: Cell::new(Duration::ZERO), step: Duration::from_millis(step_ms) }
    }

    /// A history in memory: its commits (each read from the one after `since`), its blobs, its head, and what was
    /// asked of it.
    #[derive(Default)]
    struct Memory {
        head: String,
        commits: Vec<Commit>,
        blobs: BTreeMap<BlobId, Vec<u8>>,
        asked: RefCell<Vec<String>>,
        limits: RefCell<Vec<Option<Duration>>>,
    }

    impl History for Memory {
        fn repository(&self, within: Option<Duration>) -> Result<Repository, Overrun> {
            self.limits.borrow_mut().push(within);
            Ok(Repository::Ready { head: self.head.clone() })
        }

        fn commits(
            &self,
            since: Option<&str>,
            _: &[&str],
            within: Option<Duration>,
        ) -> Result<Vec<Commit>, HistoryError> {
            self.asked.borrow_mut().push(format!("log {}", since.unwrap_or("-")));
            self.limits.borrow_mut().push(within);
            let from = since.and_then(|s| self.commits.iter().position(|c| c.id == s)).map_or(0, |at| at + 1);
            Ok(self.commits[from..].to_vec())
        }

        fn is_ancestor(&self, ancestor: &str, _: &str, _: Option<Duration>) -> Result<bool, Overrun> {
            self.asked.borrow_mut().push(format!("ancestor {ancestor}"));
            Ok(self.commits.iter().any(|c| c.id == ancestor))
        }

        fn blobs(
            &self,
            wanted: &[(BlobId, RelPath)],
            within: Option<Duration>,
        ) -> Result<BTreeMap<BlobId, Vec<u8>>, HistoryError> {
            self.limits.borrow_mut().push(within);
            Ok(wanted.iter().filter_map(|(id, _)| self.blobs.get(id).map(|b| (id.clone(), b.clone()))).collect())
        }

        fn uncommitted(&self, _: &[&str], within: Option<Duration>) -> Result<Vec<Change>, HistoryError> {
            self.limits.borrow_mut().push(within);
            Ok(Vec::new())
        }

        fn working(&self, _: &RelPath) -> Option<Vec<u8>> {
            None
        }
    }

    #[derive(Default)]
    struct Kept(RefCell<BTreeMap<String, Vec<u8>>>);

    impl ActivityCache for Kept {
        fn read(&self, name: &str) -> Option<Vec<u8>> {
            self.0.borrow().get(name).cloned()
        }

        fn write(&self, name: &str, bytes: &[u8]) {
            self.0.borrow_mut().insert(name.to_owned(), bytes.to_vec());
        }
    }

    fn blob(c: char) -> BlobId {
        BlobId(c.to_string().repeat(40))
    }

    fn commit(id: &str, day: &str, changes: Vec<Change>) -> Commit {
        Commit { id: id.repeat(40), date: date(day), subject: "projects: 1 file".into(), trailers: vec![], changes }
    }

    fn added(p: &str, id: char) -> Change {
        Change { kind: ChangeKind::Added, old: None, new: Some(blob(id)), path: path(p) }
    }

    fn modified(p: &str, old: char, new: char) -> Change {
        Change { kind: ChangeKind::Modified, old: Some(blob(old)), new: Some(blob(new)), path: path(p) }
    }

    /// px added on 2026-11-01 and worked on on 2026-11-10.
    fn history() -> Memory {
        Memory {
            head: "b".repeat(40),
            commits: vec![
                commit("a", "2026-11-01", vec![added("projects/px.md", '1')]),
                commit("b", "2026-11-10", vec![modified("projects/px.md", '1', '2')]),
            ],
            blobs: [(blob('1'), b"# PX\n\nnotes\n".to_vec()), (blob('2'), b"# PX\n\nnotes\nmore\n".to_vec())].into(),
            ..Memory::default()
        }
    }

    fn px_date(history: &Memory, cache: &Kept, clock: &dyn Clock, budget: Option<Duration>) -> (State, Option<Date>) {
        let px = path("projects/px.md");
        let found = read(&Sources { history, cache, clock, budget }, &[(&px, None)]);
        (found.state, found.dates.get(&px).map(|d| d.date))
    }

    #[test]
    fn a_read_past_its_budget_is_degraded_and_writes_no_cache() {
        let (history, cache) = (history(), Kept::default());
        // Each read of the elapsed time moves it on by a second: the two-second budget runs out mid-read.
        let clock = ticking(1000);
        let (state, px) = px_date(&history, &cache, &clock, Some(Duration::from_secs(2)));
        assert_eq!(state, State::Degraded(Degraded::Overrun(Duration::from_secs(2))));
        assert_eq!(px, None);
        assert_eq!(Degraded::Overrun(Duration::from_secs(2)).to_string(), "time budget exceeded (2 s)");
        assert_eq!(Degraded::Overrun(Duration::from_millis(300)).to_string(), "time budget exceeded (0.3 s)");
        assert!(cache.0.borrow().is_empty());
    }

    #[test]
    fn each_read_is_given_the_time_left_and_none_without_a_budget() {
        let (history, cache) = (history(), Kept::default());
        let clock = ticking(10);
        let (state, px) = px_date(&history, &cache, &clock, Some(Duration::from_secs(2)));
        assert_eq!((state, px), (State::Ok, Some(date("2026-11-10"))));
        let limits = history.limits.borrow().clone();
        assert!(
            limits.len() >= 3 && limits.iter().all(|l| l.is_some_and(|l| l < Duration::from_secs(2))),
            "{limits:?}"
        );
        assert!(limits.windows(2).all(|w| w[1] < w[0]), "the time left only shrinks: {limits:?}");
        let (history, cache) = (crate::clock::tests::history(), Kept::default());
        // A clock that runs fast never overruns a read with no budget.
        let (state, _) = px_date(&history, &cache, &ticking(1_000_000), None);
        assert_eq!(state, State::Ok);
        assert!(history.limits.borrow().iter().all(Option::is_none));
    }

    #[test]
    fn the_cache_is_reused_at_its_head_extended_from_an_ancestor_and_recomputed_otherwise() {
        let clock = ticking(0);
        let (mut history, cache) = (history(), Kept::default());
        assert_eq!(px_date(&history, &cache, &clock, None).1, Some(date("2026-11-10")));
        assert_eq!(history.asked.take(), ["log -"]);
        // the same head: nothing read
        assert_eq!(px_date(&history, &cache, &clock, None).1, Some(date("2026-11-10")));
        assert_eq!(history.asked.take(), Vec::<String>::new());
        // a new commit: read from the cached head on
        history.commits.push(commit("c", "2026-12-01", vec![modified("projects/px.md", '2', '1')]));
        history.head = "c".repeat(40);
        assert_eq!(px_date(&history, &cache, &clock, None).1, Some(date("2026-12-01")));
        assert_eq!(history.asked.take(), [format!("ancestor {}", "b".repeat(40)), format!("log {}", "b".repeat(40))]);
        // a head the cache's is no ancestor of (a reset): read whole
        history.commits.truncate(1);
        history.head = "a".repeat(40);
        assert_eq!(px_date(&history, &cache, &clock, None).1, Some(date("2026-11-01")));
        assert_eq!(history.asked.take(), [format!("ancestor {}", "c".repeat(40)), "log -".to_owned()]);
    }

    #[test]
    fn the_cache_round_trips_and_refuses_what_is_not_its_own() {
        let mut folded = Folded::default();
        folded.pages.insert(path("projects/px.md"), blob('2'));
        folded
            .dates
            .insert(path("projects/px.md"), Entry { date: date("2026-11-10"), log: true, commit: "b".repeat(40) });
        let cache = Kept::default();
        cache.write(&cache_name(), &cache_bytes("head", &folded));
        assert_eq!(cache_read(&cache), Some(("head".to_owned(), folded)));
        let text = String::from_utf8(cache.read("activity-v2.json").expect("written")).expect("text");
        assert!(text.starts_with("{\"algo\":2,\"dates\":{\"projects/px.md\":[\"2026-11-10\",\"log\","), "{text}");
        for bad in [
            text.replace("\"algo\":2", "\"algo\":1"),
            text.replace("\"log\"", "\"rumour\""),
            text.replace("2026-11-10", "2026-11-31"),
            text.replace("\"projects/px.md\":[", "\"../px.md\":["),
            text.replace("\"log.md\",", ""),
            "{".to_owned(),
        ] {
            cache.write(&cache_name(), bad.as_bytes());
            assert_eq!(cache_read(&cache), None, "{bad}");
        }
    }
}
