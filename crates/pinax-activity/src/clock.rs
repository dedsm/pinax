use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::time::Duration;

use pinax_kernel::clock::Clock;
use pinax_kernel::date::Date;
use pinax_kernel::message::is_mechanical_commit;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{LOG_ARCHIVE_DIR, LOG_FILE};
use pinax_pages::page::{Page, Value};
use pinax_pages::schema::Bucket;
use serde::{Deserialize, Serialize};

use crate::ports::{ActivityCache, BlobId, ChangeKind, Commit, History, HistoryError, Overrun, Repository};
use crate::renames;
use crate::substance::{Substance, decode, log_net, log_targets, raw_body, stems, substance};

const CHUNK: usize = 200;

pub const ALGO: u32 = 2;

pub const REMEDY: &str = "run `pinax activity --warm` (a shallow clone: git fetch --unshallow)";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Ok,
    Degraded(Degraded),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Degraded {
    NotARepository,
    Shallow,
    GitFailed(String),
    ReadFailed(String),
    Overrun(Duration),
}

impl fmt::Display for Degraded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Degraded::NotARepository => f.write_str("not a git repository"),
            Degraded::Shallow => f.write_str("shallow clone: the history is incomplete"),
            Degraded::GitFailed(why) => write!(f, "git failed: {why}"),
            Degraded::ReadFailed(why) => f.write_str(why),
            Degraded::Overrun(budget) => write!(f, "time budget exceeded ({} s)", budget.as_secs_f64()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Evidence {
    Created,
    Commit(String),
    LogEntry(String),
    Uncommitted,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dated {
    pub date: Date,
    pub evidence: Evidence,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Activity {
    pub state: State,
    pub dates: BTreeMap<RelPath, Dated>,
}

pub type Dating<'a> = (&'a RelPath, Option<&'a Page>);

#[derive(Clone, Copy)]
pub struct Sources<'a> {
    pub history: &'a dyn History,
    pub cache: &'a dyn ActivityCache,
    pub clock: &'a dyn Clock,
    pub budget: Option<Duration>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    date: Date,
    log: bool,
    commit: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Folded {
    pages: BTreeMap<RelPath, BlobId>,
    dates: BTreeMap<RelPath, Entry>,
}

pub fn clock_paths() -> Vec<&'static str> {
    Bucket::ALL.iter().map(|b| b.dir()).chain([LOG_FILE, LOG_ARCHIVE_DIR]).collect()
}

pub fn cache_name() -> String {
    format!("activity-v{ALGO}.json")
}

fn page_buckets() -> Vec<&'static str> {
    Bucket::ALL.iter().map(|b| b.dir()).collect()
}

fn is_page_path(p: &RelPath) -> bool {
    let p = p.as_str();
    p.ends_with(".md") && p.split_once('/').is_some_and(|(top, _)| Bucket::of_dir(top).is_some())
}

fn is_log_path(p: &RelPath) -> bool {
    let p = p.as_str();
    p == LOG_FILE || (p.starts_with(&format!("{LOG_ARCHIVE_DIR}/")) && p.ends_with(".md"))
}

fn bump(dates: &mut BTreeMap<RelPath, Entry>, path: &RelPath, entry: Entry, strict: bool) {
    let newer = match dates.get(path) {
        None => true,
        Some(cur) => entry.date > cur.date || (!strict && entry.date == cur.date),
    };
    if newer {
        dates.insert(path.clone(), entry);
    }
}

fn blob_text(blobs: &BTreeMap<BlobId, Vec<u8>>, id: &BlobId) -> Result<String, HistoryError> {
    blobs.get(id).map(|b| decode(b)).ok_or_else(|| HistoryError::Failed(format!("git cat-file: {}: missing", id.0)))
}

struct Timer<'a> {
    clock: &'a dyn Clock,
    until: Option<Duration>,
}

impl<'a> Timer<'a> {
    fn start(clock: &'a dyn Clock, budget: Option<Duration>) -> Timer<'a> {
        Timer { clock, until: budget.map(|b| clock.elapsed() + b) }
    }

    fn left(&self) -> Result<Option<Duration>, Overrun> {
        let Some(until) = self.until else { return Ok(None) };
        match until.checked_sub(self.clock.elapsed()) {
            Some(left) if !left.is_zero() => Ok(Some(left)),
            _ => Err(Overrun),
        }
    }
}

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
                        (ChangeKind::Added | ChangeKind::Modified, _, None) => {}
                    }
                }
            }
            let pairs =
                if dels.is_empty() || adds.is_empty() { Vec::new() } else { renames::pair(&dels, &adds, &blobs) };
            let paired_d: BTreeSet<&RelPath> = pairs.iter().map(|(d, _)| d).collect();
            let paired_a: BTreeSet<&RelPath> = pairs.iter().map(|(_, a)| a).collect();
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

#[derive(Debug, Serialize, Deserialize)]
struct CacheDoc {
    algo: u32,
    dates: BTreeMap<String, (String, String, String)>,
    head: String,
    pages: BTreeMap<String, String>,
    paths: Vec<String>,
}

const COMMIT: &str = "commit";
const LOG_ENTRY: &str = "log";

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

pub fn warning(activity: &Activity) -> Option<String> {
    match &activity.state {
        State::Ok => None,
        State::Degraded(why) => {
            Some(format!("activity clock degraded ({why}): quiet is judged on `created` only — {REMEDY}"))
        }
    }
}

pub fn text(activity: &Activity) -> (Option<String>, String) {
    let note = match &activity.state {
        State::Ok => None,
        State::Degraded(why) => Some(format!("clock degraded: {why}")),
    };
    let lines = activity.dates.iter().map(|(path, d)| format!("{}  {path}  ({})\n", d.date, d.evidence)).collect();
    (note, lines)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ClockJson {
    pub state: &'static str,
    pub kind: &'static str,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DatedJson {
    pub date: String,
    pub evidence: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ActivityJson {
    pub clock: ClockJson,
    pub pages: BTreeMap<String, DatedJson>,
}

pub fn clock_json(activity: &Activity) -> ClockJson {
    let (state, detail) = match &activity.state {
        State::Ok => ("ok", None),
        State::Degraded(why) => ("degraded", Some(why.to_string())),
    };
    ClockJson { state, kind: "activity", detail }
}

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
        assert_eq!(px_date(&history, &cache, &clock, None).1, Some(date("2026-11-10")));
        assert_eq!(history.asked.take(), Vec::<String>::new());
        history.commits.push(commit("c", "2026-12-01", vec![modified("projects/px.md", '2', '1')]));
        history.head = "c".repeat(40);
        assert_eq!(px_date(&history, &cache, &clock, None).1, Some(date("2026-12-01")));
        assert_eq!(history.asked.take(), [format!("ancestor {}", "b".repeat(40)), format!("log {}", "b".repeat(40))]);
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
