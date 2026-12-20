//! Performance reviews: `new --perf-review`, and `pinax perf` (brain.py 4206–4367 `cmd_new`'s perf branch, 6307–6552:
//! `_perf_window`, `_perf_collect`, `_perf_region`, `_write_perf_region`, `_perf_new` and `cmd_perf`).
//!
//! A review page (tagged `perf-review`, one per review date, named by its `due`) gathers its subject's evidence and
//! milestones for its window: from the previous review of the same subject (exclusive), else from its subject's
//! evidence page's creation, else from its own, to its `due`. Yours (no `subject`, or `me`) gathers the work pages
//! that started or finished in the window under its parent and the log entries that name them; a person's, the
//! meetings held with them. Both gather the owed and waiting tasks of the subject, and the promises kept, from dstask.
//!
//! `pinax perf` prints the generated Evidence region, and `--write` keeps it under the page's `## Evidence` heading
//! (never two, none once the review is done). Nothing here writes: what `--write` writes comes back as a value.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use pinax_config::resolved::Resolved;
use pinax_kernel::date::{Date, LocalDateTime};
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_links::graph::ancestors;
use pinax_pages::fields::{coerce, field};
use pinax_pages::new::{NewError, Request, Store};
use pinax_pages::page::{Page, Value, stem, strip};
use pinax_pages::resolve::{RefIndex, ref_target};
use pinax_pages::schema::{Kind, ShapeTag, Status, is_work};
use pinax_pages::shapes::ShapeCreator;
use pinax_promises::people::{People, Tags};
use pinax_promises::task::{ReadState, Task, TaskId, TaskRead};
use regex::{NoExpand, Regex};

use crate::cycles::{Cycle, due_of};
use crate::evidence::{Line, Subject, after_leading_comment, pages_of, parse, section, subject_key};
use crate::meet::{title, with_body};
use crate::neutral::{derive, taken};
use crate::state::{Node, SeriesState, is_series};
use crate::topics::{clean, heading_range};

/// The end of a generated region.
const GEN_END: &str = "<!-- END generated -->";

/// A BadValue refusal saying `why`.
fn bad(why: impl Into<String>) -> Refusal {
    Refusal::new(RefusalCode::BadValue, why)
}

/// Whether `page` is a perf review.
pub fn is_review(page: &Page) -> bool {
    ShapeTag::PerfReview.on(page)
}

/// Whether the review `page` is finished: done or archived, and so frozen.
pub fn finished(page: &Page) -> bool {
    matches!(page.text("status"), Some("done" | "archived"))
}

// ------------------------------------------------------------------ new --perf-review

/// The perf-review flags of `new`, as given.
#[derive(Clone, Copy, Debug, Default)]
pub struct Flags<'a> {
    /// `--perf-review`.
    pub perf_review: bool,
    /// `--due`.
    pub due: Option<&'a str>,
    /// `--subject`: a person, or `me`.
    pub subject: Option<&'a str>,
}

/// The review `flags` ask `new <kind>` for, created at `at` (today `today`), or none when `--perf-review` is not
/// given; refused, in brain's order, when it is asked of a kind but a resource, when it has no `--due`, and when the
/// subject is a value its field refuses.
pub fn asked(kind: Kind, flags: &Flags<'_>, at: LocalDateTime, today: Date) -> Result<Option<PerfReview>, Refusal> {
    if !flags.perf_review {
        return Ok(None);
    }
    if kind != Kind::Resource {
        return Err(bad("--perf-review applies to `new resource`"));
    }
    if flags.due.is_none_or(str::is_empty) {
        return Err(bad("--perf-review needs --due YYYY-MM-DD (a review page is one per review date)"));
    }
    let subject = match strip(flags.subject.unwrap_or_default()) {
        "" | "me" => None,
        person => {
            let f = field("subject").unwrap_or_else(|| unreachable!("subject is a field of the registry"));
            Some(coerce(f, person, today)?)
        }
    };
    Ok(Some(PerfReview { subject, at }))
}

/// A perf-review page to create: about the person `subject` (coerced), or about you; and when it is created.
#[derive(Clone, Debug)]
pub struct PerfReview {
    subject: Option<Value>,
    at: LocalDateTime,
}

impl ShapeCreator for PerfReview {
    fn tag(&self) -> ShapeTag {
        ShapeTag::PerfReview
    }

    fn default_status(&self) -> Option<Status> {
        Some(Status::Planned)
    }

    fn fields(&self, _store: &Store<'_>) -> Result<Vec<(&'static str, Value)>, NewError> {
        Ok(self.subject.iter().map(|s| ("subject", s.clone())).collect())
    }

    fn slug(&self, given: &str, store: &Store<'_>) -> Result<Option<String>, NewError> {
        if self.subject.is_none() {
            if given.is_empty() {
                return Err(
                    bad("--perf-review for yourself needs a slug (a page about a person takes a neutral ID)").into()
                );
            }
            return Ok(None);
        }
        if !given.is_empty() {
            return Err(bad("a sensitive page gets a neutral ID: omit the slug").into());
        }
        Ok(Some(derive(ShapeTag::PerfReview.name(), self.at, &taken(store.listed))))
    }

    fn title(&self) -> Option<&'static str> {
        self.subject.is_some().then_some("Performance review")
    }

    fn starts(&self) -> bool {
        false
    }
}

/// What `perf --new` asks `new` for: the review the cycle `cycle` calls for, of `person` (none for yours), with the
/// shape it is created as.
pub fn requested(
    cycle: &Cycle<'_>,
    person: Option<&Node>,
    at: LocalDateTime,
) -> Result<(Request, PerfReview), Refusal> {
    let subject = person
        .map(|(path, _)| {
            let f = field("subject").unwrap_or_else(|| unreachable!("subject is a field of the registry"));
            coerce(f, stem(path.as_str()), at.date())
        })
        .transpose()?;
    let request = Request {
        kind: Kind::Resource,
        slug: person.is_none().then(|| format!("review-{}", cycle.date)),
        title: Some(format!("Performance review — {}", cycle.date)),
        status: Some(Status::Planned),
        attention: None,
        summary: None,
        next: None,
        due: Some(cycle.date.to_string()),
        horizon: None,
        parent: None,
        tags: None,
    };
    Ok((request, PerfReview { subject, at }))
}

/// The person page `named` names (none for you: no name, or `me`) among the pages `index` resolves; refused when it is
/// no person page.
pub fn person_named<'a>(named: Option<&str>, index: &RefIndex<'a>) -> Result<Option<&'a Node>, Refusal> {
    let Some(named) = named.filter(|n| !n.is_empty() && *n != "me") else { return Ok(None) };
    index
        .resolve(named)
        .filter(|(_, p)| ShapeTag::Person.on(p))
        .map(Some)
        .ok_or_else(|| bad(format!("'{named}' is not a person page")))
}

/// The cycle `perf --new` is asked about: the one of `person` (none for yours) among `cycles`; refused when none is
/// declared for them, and when a review already covers its date.
pub fn cycle_for<'a, 'c>(person: Option<&Node>, cycles: &'c [Cycle<'a>]) -> Result<&'c Cycle<'a>, Refusal> {
    let key = person.map_or(Subject::Me, |(path, _)| Subject::Person(path.to_string()));
    let Some(cycle) = cycles.iter().find(|c| c.subject == key) else {
        let who = match person {
            None => "you (reviews.cycle and reviews.anchor in pinax.toml)".to_owned(),
            Some((path, _)) => format!("{} (review_cycle and review_anchor on their page)", stem(path.as_str())),
        };
        return Err(bad(format!("no review cycle declared for {who}")));
    };
    if cycle.covered {
        return Err(bad(format!("the review due {} already has a page", cycle.date)));
    }
    Ok(cycle)
}

// ------------------------------------------------------------------ the window

/// The days a review gathers: from `from` (not `from` itself when `exclusive`) to `to`, both days in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    pub from: Date,
    pub exclusive: bool,
    pub to: Date,
}

impl Window {
    /// Whether `date` is in it.
    pub fn holds(&self, date: Option<Date>) -> bool {
        date.is_some_and(|d| (if self.exclusive { d > self.from } else { d >= self.from }) && d <= self.to)
    }
}

/// The window of the review `review`, due `due`, of the subject `key` among `pages`: from the latest earlier review of
/// the same subject, exclusive; else from the creation of the subject's evidence page, else of the review itself.
pub fn window(review: &Node, pages: &[Node], index: &RefIndex<'_>, key: &Subject, due: Date) -> Window {
    let earlier = pages
        .iter()
        .filter(|(path, p)| is_review(p) && *path != review.0 && subject_key(p, index) == *key)
        .filter_map(|(_, p)| due_of(p))
        .filter(|d| *d < due)
        .max();
    if let Some(from) = earlier {
        return Window { from, exclusive: true, to: due };
    }
    let created = |page: &Page| page.text("created").and_then(|c| c.parse::<Date>().ok());
    let evidence = pages_of(pages, index, key).first().and_then(|(_, p)| created(p));
    Window { from: evidence.or_else(|| created(&review.1)).unwrap_or(due), exclusive: false, to: due }
}

// ------------------------------------------------------------------ what a review gathers

/// The store a review is gathered from: its pages with frontmatter, their references, its configuration, the entry
/// lines of `log.md` and then of `log-archive/`, and what dstask holds, open and resolved, on `today`.
#[derive(Clone, Copy)]
pub struct World<'a> {
    pub pages: &'a [Node],
    pub index: &'a RefIndex<'a>,
    pub config: &'a Resolved,
    pub log: &'a [LogLine],
    /// Each page's milestones, ticked and all, as the Pages context counts them.
    pub milestones: &'a BTreeMap<RelPath, (usize, usize)>,
    pub open: &'a TaskRead,
    pub resolved: &'a TaskRead,
    pub today: Date,
}

/// A work page that started or finished in the window.
#[derive(Clone, Debug)]
pub struct WorkPage<'a> {
    pub path: &'a RelPath,
    pub title: String,
    pub kind: Option<String>,
    pub status: Option<String>,
    pub started: Option<String>,
    pub finished: Option<String>,
    /// The milestones ticked, and all of them.
    pub milestones: (usize, usize),
}

/// An entry of the log: its date and its text.
#[derive(Clone, Debug)]
pub struct LogLine {
    pub date: Date,
    pub text: String,
}

/// A log entry in the window that names a work page.
#[derive(Clone, Debug)]
pub struct LogEntry {
    pub date: Date,
    pub path: String,
    pub text: String,
}

/// A meeting held in the window with the review's subject.
#[derive(Clone, Debug)]
pub struct Held {
    pub date: Date,
    pub path: String,
    pub series: String,
}

/// A task's id as dstask printed it: a number, other text, or none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineId {
    Number(i64),
    Text(String),
    Missing,
}

/// A task as the review lists it.
#[derive(Clone, Debug)]
pub struct TaskLine {
    pub uuid: String,
    pub id: LineId,
    pub summary: String,
    pub since: Option<Date>,
    pub resolved: Option<Date>,
}

impl TaskLine {
    fn of(task: &Task) -> TaskLine {
        TaskLine {
            uuid: task.uuid.clone(),
            id: match &task.id {
                TaskId::Number(n) => LineId::Number(*n),
                TaskId::Text(t) => LineId::Text(t.clone()),
                TaskId::Missing => LineId::Missing,
            },
            summary: task.summary.clone(),
            since: task.created,
            resolved: task.resolved,
        }
    }
}

/// What dstask says of the subject's promises: how reading it went, and the tasks when it answered.
#[derive(Clone, Debug)]
pub struct Promises {
    pub state: ReadState,
    pub detail: Option<String>,
    pub owed: Vec<TaskLine>,
    pub waiting: Vec<TaskLine>,
    pub kept: Vec<TaskLine>,
    pub late: Vec<TaskLine>,
}

/// Everything a review gathers.
#[derive(Clone, Debug)]
pub struct Collected<'a> {
    pub review: &'a RelPath,
    /// `me`, or the person's stem.
    pub subject: String,
    pub window: Window,
    pub evidence: Vec<Line>,
    pub pages: Vec<WorkPage<'a>>,
    pub log: Vec<LogEntry>,
    pub meetings: Vec<Held>,
    pub tasks: Promises,
    pub today: Date,
}

/// A link in a log entry, as brain reads it. Written here because the Links context's scanner is not among Meetings'
/// reads, and a perf review reads one shape (`[[target]]`, an alias or heading cut off by `ref_target`) of one line.
static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\[([^\]]+)\]\]").expect("a valid pattern"));

/// The review `review` (a perf review with a valid `due`, which the caller has checked) gathered from `world`.
pub fn collect<'a>(review: &'a Node, due: Date, world: &World<'a>) -> Collected<'a> {
    let (pages, index) = (world.pages, world.index);
    let key = subject_key(&review.1, index);
    let person = match &key {
        Subject::Me => None,
        Subject::Person(path) => pages.iter().find(|(p, _)| p.as_str() == path),
    };
    let win = window(review, pages, index, &key, due);
    let evidence = pages_of(pages, index, &key)
        .first()
        .map(|(_, p)| {
            section(p.body()).into_iter().filter_map(|(_, l)| parse(l)).filter(|l| win.holds(Some(l.date))).collect()
        })
        .unwrap_or_default();
    let mut found_pages = Vec::new();
    let mut log = Vec::new();
    let mut meetings = Vec::new();
    match person {
        None => (found_pages, log) = work_of(review, &win, world),
        Some(person) => {
            for series in pages.iter().filter(|(_, p)| is_series(p)) {
                let state = SeriesState::of(series, pages, index);
                if !state.people.iter().any(|(p, _)| *p == person.0) {
                    continue;
                }
                meetings.extend(state.held().filter(|m| win.holds(Some(m.date))).map(|m| Held {
                    date: m.date,
                    path: m.path.to_string(),
                    series: series.0.to_string(),
                }));
            }
            meetings.sort_by(|a, b| (a.date, &a.path).cmp(&(b.date, &b.path)));
        }
    }
    let subject = person.map_or_else(|| "me".to_owned(), |(p, _)| stem(p.as_str()).to_owned());
    Collected {
        review: &review.0,
        subject,
        window: win,
        evidence,
        pages: found_pages,
        log,
        meetings,
        tasks: promises(person, &win, world),
        today: world.today,
    }
}

/// The work pages under the parent of `review` that started or finished in `win`, and the log entries in `win` that
/// name one of them (newest first).
fn work_of<'a>(review: &Node, win: &Window, world: &World<'a>) -> (Vec<WorkPage<'a>>, Vec<LogEntry>) {
    let (pages, index) = (world.pages, world.index);
    let Some(parent) = index.parent_of(&review.1) else { return (Vec::new(), Vec::new()) };
    let date = |page: &Page, key: &str| page.text(key).and_then(|d| d.parse::<Date>().ok());
    let mut under: Vec<&'a Node> = pages
        .iter()
        .filter(|node| node.0 != review.0 && is_work(&node.1) && ancestors(node, index).iter().any(|a| a.0 == parent.0))
        .collect();
    under.sort_by(|a, b| a.0.cmp(&b.0));
    let found: Vec<WorkPage<'a>> = under
        .into_iter()
        .filter(|(_, p)| win.holds(date(p, "started")) || win.holds(date(p, "finished")))
        .map(|(path, p)| {
            let text = |key: &str| p.text(key).filter(|t| !t.is_empty()).map(str::to_owned);
            WorkPage {
                path,
                title: title(path, p).to_owned(),
                kind: text("kind"),
                status: text("status"),
                started: text("started"),
                finished: text("finished"),
                milestones: world.milestones.get(path).copied().unwrap_or((0, 0)),
            }
        })
        .collect();
    let names: Vec<String> = found.iter().map(|p| p.path.as_str().trim_end_matches(".md").to_owned()).collect();
    let mut log = Vec::new();
    for entry in world.log {
        let day = entry.date;
        if !win.holds(Some(day)) {
            continue;
        }
        let mut targets: Vec<&str> = Vec::new();
        for link in LINK.captures_iter(&entry.text) {
            let target = ref_target(link.get(1).map_or("", |m| m.as_str()));
            if !targets.contains(&target) {
                targets.push(target);
            }
        }
        for target in targets {
            let full = names.iter().find(|n| n.as_str() == target).or_else(|| {
                // a stem names the page whose stem it is
                names.iter().rev().find(|n| n.rsplit('/').next() == Some(target))
            });
            if let Some(full) = full {
                log.push(LogEntry { date: day, path: format!("{full}.md"), text: entry.text.clone() });
            }
        }
    }
    log.sort_by_key(|a| std::cmp::Reverse(a.date));
    (found, log)
}

/// What dstask holds that is the subject's: those of a person tagged with theirs, all of yours; when either command
/// could not say, how it went and no list.
fn promises(person: Option<&Node>, win: &Window, world: &World<'_>) -> Promises {
    let mut out = Promises {
        state: ReadState::Ok,
        detail: None,
        owed: Vec::new(),
        waiting: Vec::new(),
        kept: Vec::new(),
        late: Vec::new(),
    };
    if let Some(bad) = [world.open, world.resolved].into_iter().find(|r| r.state() != ReadState::Ok) {
        out.state = bad.state();
        out.detail = bad.detail();
        return out;
    }
    let tags = Tags::of(world.config);
    let people = People::of(world.pages, world.config);
    let own = person.map(|(path, page)| {
        page.text("dstask_tag").filter(|t| !t.is_empty()).map_or_else(|| stem(path.as_str()).to_owned(), str::to_owned)
    });
    let mine = |task: &Task| own.as_ref().is_none_or(|tag| task.tags.contains(tag));
    let mut open: Vec<&Task> = world.open.tasks().iter().filter(|t| mine(t)).collect();
    open.sort_by(|a, b| (a.created, &a.uuid).cmp(&(b.created, &b.uuid)));
    for task in open {
        if tags.owed(task) {
            out.owed.push(TaskLine::of(task));
            let alerts = people.owed_alert(&people.of_task(task), task.age(world.today)).is_some();
            if person.is_none() && alerts {
                out.late.push(TaskLine::of(task));
            }
        }
        if tags.waiting(task) {
            out.waiting.push(TaskLine::of(task));
        }
    }
    let mut resolved: Vec<&Task> = world.resolved.tasks().iter().filter(|t| mine(t)).collect();
    resolved.sort_by(|a, b| (a.resolved, &a.uuid).cmp(&(b.resolved, &b.uuid)));
    out.kept = resolved.into_iter().filter(|t| tags.owed(t) && win.holds(t.resolved)).map(TaskLine::of).collect();
    if person.is_none() {
        out.owed.clear();
        out.waiting.clear();
    }
    out
}

// ------------------------------------------------------------------ the region

impl Collected<'_> {
    /// The generated Evidence region: only what was collected, dated, and what dstask could not say.
    pub fn region(&self) -> String {
        let win = &self.window;
        let from = if win.exclusive { format!("after {}", win.from) } else { format!("from {}", win.from) };
        let mut out =
            vec![format!("<!-- BEGIN generated: pinax perf — {from} to {}, collected {} -->", win.to, self.today)];
        out.push("Evidence:".to_owned());
        if self.evidence.is_empty() {
            out.push("- none in the window".to_owned());
        }
        out.extend(self.evidence.iter().map(|e| {
            let page = e.page.as_ref().map(|p| format!(" — [[{p}]]")).unwrap_or_default();
            let from = e.from.as_ref().map(|f| format!(" (from [[{f}]])")).unwrap_or_default();
            format!("- {} — {}{page}{from}", e.date, e.text)
        }));
        if !self.meetings.is_empty() {
            out.push("Meetings held:".to_owned());
            out.extend(self.meetings.iter().map(|m| format!("- {} — [[{}]]", m.date, m.path.trim_end_matches(".md"))));
        }
        if !self.pages.is_empty() {
            out.push("Pages that started or finished:".to_owned());
            for p in &self.pages {
                let bits = [
                    p.started.as_ref().map(|s| format!("started {s}")),
                    p.finished.as_ref().map(|f| format!("finished {f}")),
                    (p.milestones.1 > 0).then(|| format!("milestones {}/{}", p.milestones.0, p.milestones.1)),
                ];
                let bits: Vec<String> = bits.into_iter().flatten().collect();
                out.push(format!("- [[{}]] — {}", p.path.as_str().trim_end_matches(".md"), bits.join(", ")));
            }
        }
        if !self.log.is_empty() {
            out.push("Log entries:".to_owned());
            out.extend(self.log.iter().map(|e| format!("- {} — [[{}]]", e.date, e.path.trim_end_matches(".md"))));
        }
        let tasks = &self.tasks;
        if tasks.state != ReadState::Ok {
            out.push(format!(
                "dstask {} ({}) on {}: promises not collected",
                tasks.state.name(),
                tasks.detail.as_deref().unwrap_or_default(),
                self.today
            ));
        } else {
            for (label, lines) in
                [("Kept", &tasks.kept), ("Late", &tasks.late), ("They owe", &tasks.waiting), ("I owe", &tasks.owed)]
            {
                if lines.is_empty() {
                    continue;
                }
                out.push(format!("{label}:"));
                out.extend(lines.iter().map(|x| {
                    let since = x.since.map(|d| format!(" (since {d})")).unwrap_or_default();
                    let resolved = x.resolved.map(|d| format!(" (resolved {d})")).unwrap_or_default();
                    format!("- {}{since}{resolved}", x.summary)
                }));
            }
        }
        out.push(GEN_END.to_owned());
        out.join("\n")
    }

    /// What `pinax perf` prints: the region without its two marker lines.
    pub fn text(&self) -> String {
        let region = self.region();
        let lines: Vec<&str> = region.split('\n').collect();
        lines[1..lines.len() - 1].join("\n")
    }
}

/// A review's generated region, across lines.
static REGION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<!-- BEGIN generated: pinax perf[^\n]*?-->.*?<!-- END generated -->").expect("a valid pattern")
});

/// The review body `body` with `region` as its generated Evidence region: the one there replaced, else put under
/// `## Evidence` (before `## Outcome`, or at the end, when the heading is missing).
pub fn with_region(body: &str, region: &str) -> String {
    if REGION.is_match(body) {
        return REGION.replace(body, NoExpand(region)).into_owned();
    }
    let mut lines: Vec<String> = body.split('\n').map(str::to_owned).collect();
    let cleaned = clean(body);
    let clean: Vec<&str> = cleaned.split('\n').collect();
    let region: Vec<String> = region.split('\n').map(str::to_owned).collect();
    if let Some((heading, end)) = heading_range(&clean, "Evidence") {
        let at = after_leading_comment(&lines, heading + 1, end);
        let added: Vec<String> = if at == heading + 1 {
            std::iter::once(String::new()).chain(region).collect()
        } else {
            region.into_iter().chain(std::iter::once(String::new())).collect()
        };
        lines.splice(at..at, added);
        return lines.join("\n");
    }
    let block: Vec<String> = ["## Evidence".to_owned(), String::new()]
        .into_iter()
        .chain(region)
        .chain(std::iter::once(String::new()))
        .collect();
    if let Some((outcome, _)) = heading_range(&clean, "Outcome") {
        lines.splice(outcome..outcome, block);
    } else {
        while lines.last().is_some_and(|l| strip(l).is_empty()) {
            lines.pop();
        }
        lines.push(String::new());
        lines.extend(block);
    }
    lines.join("\n")
}

/// The review `review` with `region` kept in its body and `updated` today: the text to write.
pub fn written(review: &Page, region: &str, today: Date) -> String {
    let mut page = review.clone();
    page.set("updated", Value::Text(today.to_string()));
    with_body(&page, &with_region(review.body(), region))
}

// ------------------------------------------------------------------ pinax perf --list

/// One review of a subject, as `--list` gives it.
#[derive(Clone, Copy, Debug)]
pub struct ReviewRow<'a> {
    pub node: &'a Node,
    /// Its `due`, when it is a real date.
    pub due: Option<Date>,
    /// The days from today to it.
    pub days_until: Option<i64>,
}

/// A subject's first open review: its row, its window, and how many of the subject's evidence lines are in it.
#[derive(Clone, Copy, Debug)]
pub struct NextReview<'a> {
    pub row: ReviewRow<'a>,
    pub window: Window,
    pub in_window: usize,
}

/// A subject's evidence: its page, how many lines of the evidence form it holds, and the first of them as stored.
#[derive(Clone, Debug)]
pub struct EvidenceSummary<'a> {
    pub page: &'a Node,
    pub count: usize,
    pub latest: Option<(Date, String)>,
}

/// One subject of `--list`: you, or a person, with their evidence, their reviews, the first one still open and where
/// their cycle stands (the next date and whether it is missing).
#[derive(Clone, Debug)]
pub struct SubjectEntry<'a> {
    /// The person page; none for you.
    pub person: Option<&'a Node>,
    pub evidence: Option<EvidenceSummary<'a>>,
    pub reviews: Vec<ReviewRow<'a>>,
    pub next: Option<NextReview<'a>>,
    pub cycle: Option<(Date, bool)>,
}

impl SubjectEntry<'_> {
    /// Who it is: `Me`, or the person's title, else their stem.
    pub fn title(&self) -> String {
        self.person.map_or_else(|| "Me".to_owned(), |(path, page)| title(path, page).to_owned())
    }
}

/// Every subject that has a cycle, a review or evidence, on `today`: you first, then the people (person pages only)
/// by title (none sorting first), then path.
pub fn subjects<'a>(pages: &'a [Node], index: &RefIndex<'a>, config: &Resolved, today: Date) -> Vec<SubjectEntry<'a>> {
    let cycles = crate::cycles::cycles(pages, index, config, today);
    let reviews: Vec<&'a Node> = pages.iter().filter(|(_, p)| is_review(p)).collect();
    let mut keys: Vec<(Subject, Option<&'a Node>)> = Vec::new();
    let people = pages.iter().filter(|(_, p)| ShapeTag::Person.on(p));
    let mut people: Vec<&'a Node> = people.collect();
    people.sort_by(|a, b| {
        (a.1.text("title").unwrap_or_default(), &a.0).cmp(&(b.1.text("title").unwrap_or_default(), &b.0))
    });
    let has = |key: &Subject| {
        cycles.iter().any(|c| c.subject == *key)
            || reviews.iter().any(|(_, p)| subject_key(p, index) == *key)
            || !pages_of(pages, index, key).is_empty()
    };
    if has(&Subject::Me) {
        keys.push((Subject::Me, None));
    }
    for person in people {
        let key = Subject::Person(person.0.to_string());
        if has(&key) {
            keys.push((key, Some(person)));
        }
    }
    keys.into_iter()
        .map(|(key, person)| {
            let mut rows: Vec<ReviewRow<'a>> = reviews
                .iter()
                .filter(|(_, p)| subject_key(p, index) == key)
                .map(|&node| {
                    let due = due_of(&node.1);
                    ReviewRow { node, due, days_until: due.map(|d| d.days_since(today)) }
                })
                .collect();
            rows.sort_by(|a, b| (a.due.is_none(), a.due, &a.node.0).cmp(&(b.due.is_none(), b.due, &b.node.0)));
            let named = person.map(|(path, _)| path.as_str());
            let listing = crate::evidence::listing(pages, index, named).ok();
            let lines: Vec<(Date, &str)> =
                listing.iter().flat_map(|l| l.lines.iter()).map(|l| (l.date, l.text.as_str())).collect();
            let evidence = listing.as_ref().and_then(|l| l.page).map(|page| EvidenceSummary {
                page,
                count: lines.len(),
                latest: lines.first().map(|(d, t)| (*d, (*t).to_owned())),
            });
            let next = rows.iter().find(|r| r.due.is_some() && !finished(&r.node.1)).and_then(|row| {
                let window = window(row.node, pages, index, &key, row.due?);
                Some(NextReview {
                    row: *row,
                    window,
                    in_window: lines.iter().filter(|(d, _)| window.holds(Some(*d))).count(),
                })
            });
            let cycle = cycles.iter().find(|c| c.subject == key).map(|c| (c.date, c.missing));
            SubjectEntry { person, evidence, reviews: rows, next, cycle }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGION: &str = "<!-- BEGIN generated: pinax perf — from 2026-12-01 to 2027-01-08, collected 2027-01-05 -->\nEvidence:\n- none in the window\n<!-- END generated -->";

    #[test]
    fn the_region_goes_under_the_evidence_heading_before_outcome_else_at_the_end() {
        let under = with_region("\n## Evidence\n\n## Outcome\n", REGION);
        assert_eq!(under, format!("\n## Evidence\n\n{REGION}\n\n## Outcome\n"));
        let before = with_region("\n## Assessment\n\n## Outcome\n\nx\n", REGION);
        assert_eq!(before, format!("\n## Assessment\n\n## Evidence\n\n{REGION}\n\n## Outcome\n\nx\n"));
        let last = with_region("\n## Assessment\n\nonly this\n\n", REGION);
        assert_eq!(last, format!("\n## Assessment\n\nonly this\n\n## Evidence\n\n{REGION}\n"));
    }

    #[test]
    fn a_region_there_is_replaced_never_added_to() {
        let once = with_region("## Evidence\n\n## Outcome\n", REGION);
        let newer = REGION.replace("2027-01-05", "2027-01-06");
        let twice = with_region(&once, &newer);
        assert_eq!(twice.matches("BEGIN generated").count(), 1);
        assert!(twice.contains("collected 2027-01-06"));
    }

    #[test]
    fn a_window_holds_its_end_and_its_start_unless_it_is_exclusive() {
        let day = |d: &str| d.parse::<Date>().ok();
        let open = Window {
            from: day("2026-12-10").expect("a date"),
            exclusive: false,
            to: day("2027-01-08").expect("a date"),
        };
        let after = Window { exclusive: true, ..open };
        assert!(open.holds(day("2026-12-10")) && !after.holds(day("2026-12-10")));
        assert!(open.holds(day("2027-01-08")) && !open.holds(day("2027-01-09")) && !open.holds(None));
    }
}
