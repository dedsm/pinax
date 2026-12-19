//! `pinax review`'s JSON and text (brain.py 8922–9312: `_fmt`, `_fmt_goal`, `_fmt_horizon`, `_horizon_json`,
//! `_goal_json`, `_review_dated_json`, `cmd_review`, `_review_window`): the Attention context's one review view,
//! rendered twice. Its JSON is no versioned contract (brain's has no `schema` key): each page in it is `q --json`'s
//! page (`PageJson`), with what the review adds beside it; its text is brain's briefing, renamed by the glossary.

use std::fmt::Write as _;

use pinax_attention::briefing::Source;
use pinax_attention::item::ItemType;
use pinax_attention::review::{GoalLine, HorizonLine, Line, OVERSIZE_LINES, Overdue, ReviewView, Window};
use pinax_pages::page::{Page, Value, reference};
use pinax_pages::query::PageJson;
use serde::Serialize;

use crate::day::{ItemJson, TaskJson};
use crate::day_text::item_line;

/// A raw file is heavy from this many KiB.
const DIGEST_MIN_KIB: u64 = pinax_attention::hygiene::DIGEST_MIN_BYTES / 1024;

/// How many open tasks the text lists.
const TASKS_SHOWN: usize = 10;

/// How many never-verified pages the text names.
const UNVERIFIED_SHOWN: usize = 8;

fn page_json(line: &Line) -> PageJson {
    PageJson::of(&line.path, &line.page)
}

/// A count of done milestones of a total.
#[derive(Clone, Debug, Serialize)]
pub struct MilestonesJson {
    pub done: usize,
    pub total: usize,
}

fn milestones_json(m: Option<(usize, usize)>) -> Option<MilestonesJson> {
    m.map(|(done, total)| MilestonesJson { done, total })
}

/// A page with its quiet days.
#[derive(Clone, Debug, Serialize)]
pub struct QuietJson {
    #[serde(flatten)]
    pub page: PageJson,
    pub quiet_days: Option<i64>,
}

/// A goal of the quarter (brain's `_goal_json`).
#[derive(Clone, Debug, Serialize)]
pub struct GoalJson {
    #[serde(flatten)]
    pub page: PageJson,
    pub quiet_days: Option<i64>,
    pub milestones: Option<MilestonesJson>,
    pub orphaned: bool,
    pub stalled: bool,
    pub children: Vec<QuietJson>,
}

/// A goal's next milestone.
#[derive(Clone, Debug, Serialize)]
pub struct NextJson {
    pub date: String,
    pub text: String,
}

/// A goal beyond the quarter (brain's `_horizon_json`).
#[derive(Clone, Debug, Serialize)]
pub struct HorizonJson {
    #[serde(flatten)]
    pub page: PageJson,
    pub horizon: &'static str,
    pub days_until: Option<i64>,
    pub milestones: Option<MilestonesJson>,
    pub next_milestone: Option<NextJson>,
}

/// An overdue item (brain's `_review_dated_json`): its page's keys (for a milestone, its page's; null for a task), its
/// title for a milestone or a task, then its type, id, date and days until it, and a task's own parts.
#[derive(Clone, Debug, Serialize)]
pub struct OverdueJson {
    #[serde(rename = "ref")]
    pub reference: Option<String>,
    pub slug: Option<String>,
    pub title: Option<Value>,
    pub kind: Option<Value>,
    pub status: Option<Value>,
    pub attention: Option<Value>,
    pub progress: Option<Value>,
    pub next: Option<Value>,
    pub due: Option<Value>,
    pub updated: Option<Value>,
    pub verified: Option<Value>,
    pub summary: Option<Value>,
    #[serde(rename = "type")]
    pub kind_of: &'static str,
    pub id: String,
    pub date: Option<String>,
    pub days_until: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task: Option<TaskJson>,
}

impl OverdueJson {
    fn of(o: &Overdue) -> OverdueJson {
        let item = &o.item;
        let page = o.page.as_ref().map(page_json);
        let p = |f: fn(&PageJson) -> Option<Value>| page.as_ref().and_then(f);
        let own_title = matches!(item.kind_of, ItemType::Milestone | ItemType::Task);
        let title = if own_title { Some(Value::Text(item.title.clone())) } else { p(|j| j.title.clone()) };
        let summary = if own_title { Some(Value::Text(item.title.clone())) } else { p(|j| j.summary.clone()) };
        OverdueJson {
            reference: page.as_ref().map(|j| j.reference.clone()),
            slug: page.as_ref().map(|j| j.slug.clone()),
            title,
            kind: p(|j| j.kind.clone()),
            status: p(|j| j.status.clone()),
            attention: p(|j| j.attention.clone()),
            progress: p(|j| j.progress.clone()),
            next: p(|j| j.next.clone()),
            due: p(|j| j.due.clone()),
            updated: p(|j| j.updated.clone()),
            verified: p(|j| j.verified.clone()),
            summary,
            kind_of: item.kind_of.name(),
            id: item.id.clone(),
            date: item.date.map(|d| d.to_string()),
            days_until: item.days_until,
            task: if item.kind_of == ItemType::Task { ItemJson::of(item).task } else { None },
        }
    }
}

/// A page with its lines.
#[derive(Clone, Debug, Serialize)]
pub struct LinesJson {
    #[serde(flatten)]
    pub page: PageJson,
    pub lines: usize,
}

/// A heavy raw file no digest compiles.
#[derive(Clone, Debug, Serialize)]
pub struct UndigestedJson {
    pub path: String,
    pub kib: u64,
    pub age_days: Option<i64>,
}

/// How a source stood: its state and why.
#[derive(Clone, Debug, Serialize)]
pub struct StateJson {
    pub state: &'static str,
    pub detail: Option<String>,
}

impl StateJson {
    fn of(source: &Source) -> StateJson {
        StateJson { state: source.state.name(), detail: source.detail.clone() }
    }
}

/// `pinax review --json`.
#[derive(Clone, Debug, Serialize)]
pub struct ReviewDoc {
    pub date: String,
    pub focus_pointer: Option<String>,
    pub goals: Vec<GoalJson>,
    pub horizon: Vec<HorizonJson>,
    pub focus: Vec<PageJson>,
    pub working: Vec<PageJson>,
    pub tracking: Vec<PageJson>,
    pub blocked: Vec<PageJson>,
    pub unverified: Vec<PageJson>,
    pub overdue: Vec<OverdueJson>,
    pub quiet: Vec<QuietJson>,
    pub clock: StateJson,
    pub oversized: Vec<LinesJson>,
    pub unreadable: Vec<String>,
    pub undigested: Vec<UndigestedJson>,
    pub digest_drift: Vec<PageJson>,
    pub dstask_open: usize,
    pub dstask: StateJson,
    pub inbox_pending: usize,
}

impl ReviewDoc {
    pub fn new(view: &ReviewView) -> ReviewDoc {
        let pages = |lines: &[Line]| lines.iter().map(page_json).collect();
        let quiet = |l: &Line| QuietJson { page: page_json(l), quiet_days: l.quiet };
        ReviewDoc {
            date: view.date.to_string(),
            focus_pointer: view.focus_pointer.clone(),
            goals: view
                .goals
                .iter()
                .map(|g| GoalJson {
                    page: page_json(&g.goal),
                    quiet_days: g.goal.quiet,
                    milestones: milestones_json(g.milestones),
                    orphaned: g.orphaned,
                    stalled: g.stalled,
                    children: g.children.iter().map(quiet).collect(),
                })
                .collect(),
            horizon: view
                .horizon
                .iter()
                .map(|h| HorizonJson {
                    page: page_json(&h.goal),
                    horizon: h.horizon.into(),
                    days_until: h.days_until,
                    milestones: milestones_json(h.milestones),
                    next_milestone: h
                        .next_milestone
                        .as_ref()
                        .map(|m| NextJson { date: m.date.to_string(), text: m.text.clone() }),
                })
                .collect(),
            focus: pages(&view.focus),
            working: pages(&view.working),
            tracking: pages(&view.tracking),
            blocked: pages(&view.blocked),
            unverified: pages(&view.unverified),
            overdue: view.overdue.iter().map(OverdueJson::of).collect(),
            quiet: view.quiet.iter().map(quiet).collect(),
            clock: StateJson::of(&view.clock),
            oversized: view.oversized.iter().map(|(l, n)| LinesJson { page: page_json(l), lines: *n }).collect(),
            unreadable: view.unreadable.iter().map(ToString::to_string).collect(),
            undigested: view
                .undigested
                .iter()
                .map(|u| UndigestedJson { path: u.path.to_string(), kib: u.kib, age_days: u.age_days })
                .collect(),
            digest_drift: pages(&view.digest_drift),
            dstask_open: view.tasks.len(),
            dstask: StateJson::of(&view.dstask),
            inbox_pending: view.inbox_pending,
        }
    }
}

/// The text of `key` on `page`, as Python prints it; empty when the page lacks it.
fn field(page: &Page, key: &str) -> String {
    page.get(key).map(Value::to_python_str).unwrap_or_default()
}

/// The text of `key` when the page holds a value Python reads as true.
fn truthy(page: &Page, key: &str) -> Option<String> {
    page.get(key).filter(|v| !v.is_falsy()).map(Value::to_python_str)
}

fn reference_of(line: &Line) -> &str {
    reference(line.path.as_str())
}

/// `<ref> <status>`, padded to the column.
fn head(line: &Line, width: usize) -> String {
    format!("{:<width$} {:<8}", reference_of(line), field(&line.page, "status"))
}

/// One page of the briefing (brain's `_fmt`): its quiet days when shown, its due date, its progress, then its next
/// step on a line of its own.
fn page_line(line: &Line, width: usize) -> String {
    let mut bits = head(line, width);
    if let Some(q) = line.quiet {
        let _ = write!(bits, " quiet {q}d");
    }
    if let Some(due) = truthy(&line.page, "due") {
        let _ = write!(bits, " · due {due}");
    }
    if let Some(progress) = truthy(&line.page, "progress") {
        let _ = write!(bits, " · {progress}");
    }
    let mut out = bits.trim_end().to_owned();
    if let Some(next) = truthy(&line.page, "next") {
        let _ = write!(out, "\n    → {next}");
    }
    out
}

/// One goal's block (brain's `_fmt_goal`): the goal's line with its flags, its next move, then each live child.
fn goal_block(g: &GoalLine, width: usize) -> String {
    let page = &g.goal.page;
    let mut bits = head(&g.goal, width);
    if let Some(attention) = truthy(page, "attention") {
        let _ = write!(bits, " · `{attention}`");
    }
    if let Some(parent) = &g.parent {
        let _ = write!(bits, " · ↑ {parent}");
    }
    if let Some(due) = truthy(page, "due") {
        let _ = write!(bits, " · due {due}");
    }
    if let Some(q) = g.goal.quiet {
        let _ = write!(bits, " · quiet {q}d");
    }
    if let Some((done, total)) = g.milestones {
        let _ = write!(bits, " · milestones {done}/{total}");
    }
    if g.orphaned {
        bits.push_str("  ⚠ ORPHANED");
    }
    if g.stalled {
        bits.push_str("  ⚠ STALLED");
    }
    let mut lines = vec![bits.trim_end().to_owned()];
    if let Some(next) = truthy(page, "next") {
        lines.push(format!("    → {next}"));
    }
    for c in &g.children {
        let age = c.quiet.map(|q| format!(" quiet {q}d")).unwrap_or_default();
        lines.push(format!("    {}{age}", head(c, width)).trim_end().to_owned());
    }
    lines.join("\n")
}

/// One goal beyond the quarter (brain's `_fmt_horizon`).
fn horizon_line(h: &HorizonLine, width: usize) -> String {
    let page = &h.goal.page;
    let horizon: &str = h.horizon.into();
    let mut out = format!("{} · {horizon}", head(&h.goal, width));
    if let Some(due) = truthy(page, "due") {
        let _ = write!(out, " · due {due}");
        if let Some(d) = h.days_until {
            let _ = write!(out, " ({d}d)");
        }
    }
    if let Some((done, total)) = h.milestones {
        let _ = write!(out, " · milestones {done}/{total}");
    }
    if let Some(m) = &h.next_milestone {
        let _ = write!(out, " · next milestone {} — {}", m.date, m.text);
    }
    if let Some(next) = truthy(page, "next") {
        let _ = write!(out, "\n    → {next}");
    }
    out
}

/// A section: a blank line, its title, then its lines indented, or `(none)` when `none` asks for it.
fn section(out: &mut Vec<String>, title: String, lines: Vec<String>, none: bool) {
    if lines.is_empty() && !none {
        return;
    }
    out.push(String::new());
    out.push(title);
    if lines.is_empty() {
        out.push("  (none)".to_owned());
    }
    out.extend(lines.into_iter().map(|l| format!("  {l}")));
}

/// The review's text (brain's `cmd_review`), ending with a newline.
pub fn text(view: &ReviewView) -> String {
    let w = view.width;
    let mut out = vec![format!("pinax — {}", view.date)];
    if let Some(pointer) = &view.focus_pointer {
        out.extend([String::new(), format!("▶ Focus  {pointer}")]);
    }
    let n = |title: &str, count: usize| format!("{title} ({count})");
    section(&mut out, n("Goals", view.goals.len()), view.goals.iter().map(|g| goal_block(g, w)).collect(), false);
    section(
        &mut out,
        n("Horizon", view.horizon.len()),
        view.horizon.iter().map(|h| horizon_line(h, w)).collect(),
        false,
    );
    for (title, lines) in [("Focus", &view.focus), ("Working", &view.working), ("Tracking", &view.tracking)] {
        section(&mut out, n(title, lines.len()), lines.iter().map(|l| page_line(l, w)).collect(), false);
    }
    section(&mut out, n("Blocked", view.blocked.len()), view.blocked.iter().map(|l| page_line(l, w)).collect(), true);
    let overdue = view
        .overdue
        .iter()
        .map(|o| match (&o.page, o.is_page()) {
            (Some(page), true) => page_line(page, w),
            _ => item_line(&ItemJson::of(&o.item), None),
        })
        .collect();
    section(&mut out, n("Overdue", view.overdue.len()), overdue, true);
    if let Some(warning) = &view.clock_warning {
        out.extend([String::new(), warning.clone()]);
    }
    let over = view.stale.map(|d| format!(" > {d}d")).unwrap_or_default();
    let quiet = view.quiet.iter().map(|l| page_line(l, w)).collect();
    section(&mut out, n(&format!("Gone quiet{over}"), view.quiet.len()), quiet, true);
    if !view.unverified.is_empty() {
        let shown: Vec<&str> = view.unverified.iter().take(UNVERIFIED_SHOWN).map(reference_of).collect();
        let more = view.unverified.len() - shown.len();
        let more = if more > 0 { format!(", … {more} more") } else { String::new() };
        section(
            &mut out,
            n("Never verified", view.unverified.len()),
            vec![format!("{}{more}", shown.join(", "))],
            false,
        );
    }
    let oversized = view.oversized.iter().map(|(l, lines)| format!("{:<w$} {lines} lines", reference_of(l))).collect();
    section(&mut out, n(&format!("Oversized > {OVERSIZE_LINES} lines"), view.oversized.len()), oversized, false);
    if !view.unreadable.is_empty() {
        let named: Vec<&str> = view.unreadable.iter().map(|p| p.as_str()).collect();
        section(&mut out, n("Unreadable", view.unreadable.len()), vec![named.join(", ")], false);
    }
    let undigested = view.undigested.iter().map(|u| format!("{} ({} KiB)", u.path, u.kib)).collect();
    let title = format!(
        "Undigested raw ≥ {DIGEST_MIN_KIB} KiB ({}) — pinax new resource <slug> --digest-of <file> --parent <page>",
        view.undigested.len()
    );
    section(&mut out, title, undigested, false);
    let drift = view.digest_drift.iter().map(|l| reference_of(l).to_owned()).collect();
    let title = format!("Digest source changed ({}) — raw/ is immutable; see pinax check", view.digest_drift.len());
    section(&mut out, title, drift, false);
    if let Some(warning) = &view.now_warning {
        out.extend([String::new(), warning.clone()]);
    }
    section(&mut out, format!("Log (last {})", view.log.len()), view.log.clone(), false);
    if !matches!(view.dstask.state.name(), "ok" | "off") {
        let detail = view.dstask.detail.as_deref().filter(|d| !d.is_empty());
        let detail = detail.map(|d| format!(": {d}")).unwrap_or_default();
        out.extend([String::new(), format!("dstask {}{detail}", view.dstask.state.name())]);
    }
    let mut tasks: Vec<String> = view
        .tasks
        .iter()
        .take(TASKS_SHOWN)
        .map(|t| format!("{:>3}  {:<16} {}", t.id.to_string(), format!("+{}", t.tags.join(" +")), t.summary))
        .collect();
    if view.tasks.len() > TASKS_SHOWN {
        tasks.push(format!("… {} more", view.tasks.len() - TASKS_SHOWN));
    }
    section(&mut out, format!("dstask ({} open)", view.tasks.len()), tasks, false);
    if view.inbox_pending > 0 {
        out.extend([String::new(), format!("Inbox: {} pending — process with /pinax", view.inbox_pending)]);
    }
    out.join("\n") + "\n"
}

/// `pinax review --since N --json` (brain's `_review_window`).
#[derive(Clone, Debug, Serialize)]
pub struct WindowDoc {
    pub window_start: String,
    pub window_end: String,
    pub started: Vec<PageJson>,
    pub finished: Vec<PageJson>,
    pub touched: Vec<PageJson>,
    pub untouched_live: Vec<PageJson>,
    pub log_entries: usize,
}

impl WindowDoc {
    pub fn new(w: &Window) -> WindowDoc {
        let pages = |lines: &[Line]| lines.iter().map(page_json).collect();
        WindowDoc {
            window_start: w.start.to_string(),
            window_end: w.end.to_string(),
            started: pages(&w.started),
            finished: pages(&w.finished),
            touched: pages(&w.touched),
            untouched_live: pages(&w.untouched_live),
            log_entries: w.log_entries,
        }
    }
}

/// The weekly cut's text, ending with a newline.
pub fn window_text(w: &Window) -> String {
    let names = |lines: &[Line]| {
        if lines.is_empty() {
            "(none)".to_owned()
        } else {
            lines.iter().map(reference_of).collect::<Vec<_>>().join(", ")
        }
    };
    let mut out = vec![
        format!("Window {} → {}", w.start, w.end),
        String::new(),
        format!("Started ({})    {}", w.started.len(), names(&w.started)),
        format!("Finished ({})   {}", w.finished.len(), names(&w.finished)),
        format!("Touched ({})    {}", w.touched.len(), names(&w.touched)),
        format!("Log entries  {}", w.log_entries),
        String::new(),
        format!("Live but untouched in window ({})", w.untouched_live.len()),
    ];
    if w.untouched_live.is_empty() {
        out.push("  (none)".to_owned());
    }
    out.extend(w.untouched_live.iter().map(|l| format!("  {}", reference_of(l))));
    out.join("\n") + "\n"
}
