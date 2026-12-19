//! The review (brain.py 8922–9312: `cmd_review`, `_review_window`, `_review_dated_json`, `_horizon_json`; 6929–6992
//! `_collect`, 6566–6583 `_read_focus` and `_recent_log`, 6859–6891 `_goal_rollup`): the read-only briefing, computed
//! once from the same reading and briefing `day` and `health` compute, so the three never disagree. It is the one view
//! the review's text and its JSON both render (the Views context's `review`): the focus pointer, the quarter's goals
//! with their live children, the horizon, the live work by attention, the blocked, the never verified, the overdue
//! (pages, milestones and tasks), the quiet past their threshold, the clock, the store's upkeep (oversized, unreadable,
//! undigested and drifted pages, the `now` page), the recent log, dstask's open tasks and the inbox.
//!
//! The weekly cut (`review --since N`) is its own view: what started, finished or was touched inside the window, the
//! log entries in it, and the live work left untouched.

use pinax_capture::inbox::captures;
use pinax_capture::log::entry_dates;
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_links::graph::parent_name;
use pinax_pages::page::{Page, reference};
use pinax_pages::query::Listed;
use pinax_pages::schema::{Horizon, is_live_work};
use pinax_promises::task::Task;

use crate::briefing::{Briefing, Reading, Source, unverified};
use crate::hygiene::{DIGEST_MIN_BYTES, now_warning};
use crate::item::{Item, ItemType, NextMilestone};

/// A page longer than this many lines wants splitting (brain's `OVERSIZE_LINES`).
pub const OVERSIZE_LINES: usize = 300;

/// A raw file is heavy, and the review lists it undigested, from this many KiB.
pub const DIGEST_MIN_KIB: u64 = DIGEST_MIN_BYTES / 1024;

/// The page column is never wider than this.
const WIDTH_MAX: usize = 34;

/// The line of index.md that names the current focus.
const FOCUS_MARK: &str = "**▶ Current focus:**";

/// A page as the review lists it: its path, its frontmatter, and its days since its activity when the review shows
/// them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub path: RelPath,
    pub page: Page,
    pub quiet: Option<i64>,
}

/// A goal of the quarter: the goal, its milestones (done, total) when it has any, its two flags, and its live
/// children.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoalLine {
    pub goal: Line,
    /// The name its `parent` gives, when it has one.
    pub parent: Option<String>,
    pub milestones: Option<(usize, usize)>,
    pub orphaned: bool,
    pub stalled: bool,
    pub children: Vec<Line>,
}

/// A goal beyond the quarter: the goal, its horizon, the days until it is due, its milestones and its next one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HorizonLine {
    pub goal: Line,
    pub horizon: Horizon,
    pub days_until: Option<i64>,
    pub milestones: Option<(usize, usize)>,
    pub next_milestone: Option<NextMilestone>,
}

/// An overdue item: the day's item, and its page (a milestone's too) when it has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overdue {
    pub item: Item,
    pub page: Option<Line>,
}

impl Overdue {
    /// Whether the review lists it as a page (a page or a review), else by the day's item line.
    pub fn is_page(&self) -> bool {
        matches!(self.item.kind_of, ItemType::Page | ItemType::Review) && self.page.is_some()
    }
}

/// A heavy raw file no digest compiles: its path, its size in KiB, and its age by the date its name opens with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Undigested {
    pub path: RelPath,
    pub kib: u64,
    pub age_days: Option<i64>,
}

/// The review: what its text and its JSON both say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewView {
    pub date: Date,
    /// The page column's width: the longest reference among the pages, at most 34.
    pub width: usize,
    pub focus_pointer: Option<String>,
    pub goals: Vec<GoalLine>,
    pub horizon: Vec<HorizonLine>,
    pub focus: Vec<Line>,
    pub working: Vec<Line>,
    pub tracking: Vec<Line>,
    pub blocked: Vec<Line>,
    pub unverified: Vec<Line>,
    pub overdue: Vec<Overdue>,
    /// The pages quiet past their threshold, quietest first, each with its days.
    pub quiet: Vec<Line>,
    /// `--stale N`, which the quiet list's title names.
    pub stale: Option<i64>,
    pub clock: Source,
    /// The degraded clock's notice, shown above the quiet list.
    pub clock_warning: Option<String>,
    /// The pages past `OVERSIZE_LINES`, longest first, each with its lines.
    pub oversized: Vec<(Line, usize)>,
    pub unreadable: Vec<RelPath>,
    pub undigested: Vec<Undigested>,
    pub digest_drift: Vec<Line>,
    /// What is wrong with the `now` page, and what to do about it.
    pub now_warning: Option<String>,
    /// The newest log entries, each without its `- `.
    pub log: Vec<String>,
    pub dstask: Source,
    pub tasks: Vec<Task>,
    pub inbox_pending: usize,
}

/// What the review reads beside the reading: index.md's text, each page's lines (in the reading's order), and how many
/// log entries to show.
pub struct ReviewReads<'a> {
    pub index: Option<&'a str>,
    pub lines: &'a [usize],
    pub log: usize,
}

/// The focus pointer index.md names (brain's `_read_focus`).
fn focus_pointer(index: &str) -> Option<String> {
    index.lines().filter_map(|l| l.strip_prefix(FOCUS_MARK)).map(str::trim).find(|l| !l.is_empty()).map(str::to_owned)
}

/// The milestones a page has, (done, total), when it has any.
fn milestones(listed: &Listed) -> Option<(usize, usize)> {
    let total = listed.milestones.len();
    (total > 0).then(|| (listed.milestones.iter().filter(|m| m.ticked).count(), total))
}

/// The review of `reading`, whose briefing is `briefing`.
pub fn review(reading: &Reading<'_>, briefing: &Briefing, reads: &ReviewReads<'_>) -> ReviewView {
    let today = reading.today;
    let rollup = &briefing.rollup;
    let listed = |path: &RelPath| reading.pages.iter().find(|l| &l.path == path);
    // the days since a page's activity: its effective activity when it is live work, else its own
    let quiet_of = |path: &RelPath| match rollup.quiet_days.get(path) {
        Some(days) => *days,
        None => reading.activity.dates.get(path).map(|d| today.days_since(d.date)),
    };
    let line = |l: &Listed| Line { path: l.path.clone(), page: l.page.clone(), quiet: quiet_of(&l.path) };
    let line_at = |path: &RelPath| listed(path).map(line);
    let live: Vec<&Listed> = reading.pages.iter().filter(|l| is_live_work(&l.page)).collect();
    let attention = |want: Option<&str>| -> Vec<Line> {
        live.iter()
            .filter(|l| l.page.get("attention").filter(|v| !v.is_falsy()).map(|v| v.to_python_str()).as_deref() == want)
            .map(|l| line(l))
            .collect()
    };

    let goals = rollup
        .goals
        .iter()
        .filter_map(|g| {
            let goal = listed(&g.path)?;
            Some(GoalLine {
                goal: line(goal),
                parent: parent_name(&goal.page),
                milestones: milestones(goal),
                orphaned: g.orphaned,
                stalled: g.stalled,
                children: g.children.iter().filter_map(line_at).collect(),
            })
        })
        .collect();
    let horizon = briefing
        .sections
        .horizon
        .iter()
        .filter_map(|item| {
            let goal = listed(item.path.as_ref()?)?;
            Some(HorizonLine {
                goal: line(goal),
                horizon: Horizon::of(&goal.page),
                days_until: item.days_until,
                milestones: milestones(goal),
                next_milestone: item.next_milestone.clone(),
            })
        })
        .collect();
    let overdue = briefing
        .sections
        .overdue
        .iter()
        .map(|item| Overdue { item: item.clone(), page: item.path.as_ref().and_then(line_at) })
        .collect();
    let quiet = rollup
        .quiet
        .iter()
        .filter_map(|(path, days)| line_at(path).map(|l| Line { quiet: Some(*days), ..l }))
        .collect();
    let mut oversized: Vec<(Line, usize)> = reading
        .pages
        .iter()
        .zip(reads.lines)
        .filter(|&(_, &n)| n > OVERSIZE_LINES)
        .map(|(l, &n)| (line(l), n))
        .collect();
    oversized.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    let upkeep = reading.upkeep;
    let undigested = upkeep
        .undigested
        .iter()
        .filter(|(_, size, _)| *size >= DIGEST_MIN_BYTES)
        .map(|(path, size, named)| Undigested {
            path: path.clone(),
            kib: size / 1024,
            age_days: named.map(|d| today.days_since(d)),
        })
        .collect();
    let log_text = upkeep.log.as_deref().unwrap_or_default();
    let newest = entry_dates(log_text).first().copied();
    let refs = reading.pages.iter().map(|l| reference(l.path.as_str()).chars().count());
    ReviewView {
        date: today,
        width: refs.max().unwrap_or(0).min(WIDTH_MAX),
        focus_pointer: reads.index.and_then(focus_pointer),
        goals,
        horizon,
        focus: attention(Some("focus")),
        working: attention(None),
        tracking: attention(Some("tracking")),
        blocked: reading.pages.iter().filter(|l| l.page.text("status") == Some("blocked")).map(line).collect(),
        unverified: unverified(reading).into_iter().filter_map(line_at).collect(),
        overdue,
        quiet,
        stale: reading.stale,
        clock: briefing.sources.clock.clone(),
        clock_warning: pinax_activity::clock::warning(reading.activity),
        oversized,
        unreadable: upkeep.unreadable.clone(),
        undigested,
        digest_drift: upkeep.drifted.iter().filter_map(line_at).collect(),
        now_warning: upkeep.now.as_ref().and_then(|now| now_warning(now, newest)),
        log: log_text.lines().filter_map(|l| l.strip_prefix("- ")).take(reads.log).map(str::to_owned).collect(),
        dstask: briefing.sources.dstask.clone(),
        tasks: reading.tasks.tasks().to_vec(),
        inbox_pending: captures(&upkeep.files).len(),
    }
}

/// The weekly cut: the window's first and last days, the pages started, finished and touched (`updated`) inside it,
/// the log entries in it, and the live work left untouched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    pub start: Date,
    pub end: Date,
    pub started: Vec<Line>,
    pub finished: Vec<Line>,
    pub touched: Vec<Line>,
    pub untouched_live: Vec<Line>,
    pub log_entries: usize,
}

/// The cut of the last `days` days to `today`, over `pages` and log.md's text `log` (brain's `_review_window`); none
/// when the window would open before the calendar does.
pub fn window(today: Date, days: i64, pages: &[Listed], log: Option<&str>) -> Option<Window> {
    let start = today.add_days(-days)?;
    let line = |l: &Listed| Line { path: l.path.clone(), page: l.page.clone(), quiet: None };
    let within = |key: &str| -> Vec<&Listed> {
        pages
            .iter()
            .filter(|l| l.page.text(key).and_then(|v| v.parse::<Date>().ok()).is_some_and(|d| d >= start))
            .collect()
    };
    let touched = within("updated");
    let untouched_live =
        pages.iter().filter(|l| is_live_work(&l.page) && !touched.iter().any(|t| t.path == l.path)).map(line).collect();
    Some(Window {
        start,
        end: today,
        started: within("started").into_iter().map(line).collect(),
        finished: within("finished").into_iter().map(line).collect(),
        touched: touched.into_iter().map(line).collect(),
        untouched_live,
        log_entries: log.map(entry_dates).unwrap_or_default().into_iter().filter(|&d| d >= start).count(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_focus_pointer() {
        assert_eq!(focus_pointer("# I\n\n**▶ Current focus:**  [[f1]] \n"), Some("[[f1]]".to_owned()));
        assert_eq!(focus_pointer("**▶ Current focus:**\n"), None);
        assert_eq!(focus_pointer("no pointer\n"), None);
    }
}
