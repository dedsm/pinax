//! The briefing (brain.py 7927–7953 `_quiet`, 6859–6880 `_goal_rollup`, 8237–8295 `_due_state` and `_date_items`,
//! 8419–8444 `_balance`, 8485–8563 the sources, 8617–8921 `_state`, 8932–8951 `_limit_segments` and
//! `_summary_line`): one pass over the store's pages, their milestones, the activity clock and the task read, giving
//! what `day` shows (and, later, `health` and `review`): the dated items, quiet work against its resolved threshold,
//! stalled and orphaned goals, the limit groups, the sections, the workload tokens, the ranked pick and the summary.
//!
//! Each page is dated by its effective activity (an area by its descendants' too); with the clock degraded, by its
//! `created`. dstask's open tasks (8663–8706) give the owed and waiting sections, each task with its people and its
//! context (Promises' `people` and `context`), the owed alert and its token; a task with a due date joins the dated
//! items. The meetings, the reviews and the sensitive set arrive with the Meetings context.
//!
//! The store tokens (ST27) come from the store's upkeep the caller read (`hygiene`), beside those of the pages, the
//! tasks and the clock raised here: pages never verified, a dstask that cannot be read while tasks are tagged, open
//! tasks of no person, a degraded clock. `health --stale N` lays N over every page's quiet threshold. A store that is
//! locked or absent has a briefing of its own, read from nothing (`locked`, `empty`).

use std::collections::{BTreeMap, BTreeSet};

use pinax_activity::clock::{Activity, State};
use pinax_activity::effective::{effective, live_children};
use pinax_config::resolved::Resolved;
use pinax_encryption::state::{CryptState, REPOINT_COMMAND, Remedy, UNLOCK_COMMAND};
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_links::graph::Node;
use pinax_links::inherit::{Inheritance, PerPage, Setting};
use pinax_pages::query::Listed;
use pinax_pages::schema::{Horizon, Kind, is_live_work, is_work};
use pinax_promises::context::{Contexts, Mention};
use pinax_promises::people::{People, Tags};
use pinax_promises::task::{ReadState, Task, TaskRead};
use strum::{IntoStaticStr, VariantArray};

use crate::hygiene::{self, Upkeep};
use crate::item::{Dated, DatedSource, Flag, Item, NextMilestone, ThresholdSource};
use crate::limits::{Selected, groups};
use crate::pick::{Candidate, More, Rank, badge, pick};
use crate::token::{Key, Token, TokenSource, sorted};

/// A limit group, in the order the day lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum GroupKey {
    Focus,
    Active,
    Tracking,
}

impl GroupKey {
    pub fn name(self) -> &'static str {
        self.into()
    }
}

/// A group: its key, its maximum (0: none) and the paths of the pages it counts, sorted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub key: GroupKey,
    pub max: usize,
    pub items: Vec<RelPath>,
}

impl Group {
    /// Whether it has a maximum and counts more than it.
    pub fn over(&self) -> bool {
        self.max > 0 && self.items.len() > self.max
    }
}

/// Why an item is picked, in rank order (brain's `REASONS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "snake_case")]
pub enum Reason {
    Overdue,
    OwedAlert,
    DueLead,
    MeetingToday,
    Focus,
    Owed,
    DueSoon,
    Quiet,
}

impl Reason {
    pub fn name(self) -> &'static str {
        self.into()
    }

    /// Whether a pick for it needs the person today: what the app icon's badge counts.
    pub fn needs_today(self) -> bool {
        matches!(self, Reason::Overdue | Reason::OwedAlert | Reason::MeetingToday)
    }
}

/// A place in the pick: its rank from 1, its reason and its item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picked {
    pub rank: usize,
    pub reason: Reason,
    pub item: Item,
}

/// A source of the day, in the order the document lists them: the one list of their names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum SourceName {
    Dstask,
    Git,
    Clock,
    Encryption,
    Remote,
}

impl SourceName {
    pub fn name(self) -> &'static str {
        self.into()
    }
}

/// The store's repository, as far as the briefing reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Git {
    Repository,
    NotARepository,
    /// git did not run, or could not say where the repository is: why.
    Failed(String),
}

/// Everything the briefing is computed from, read by the caller.
pub struct Reading<'a> {
    pub today: Date,
    /// The store's pages with frontmatter, each with its body's milestones.
    pub pages: &'a [Listed],
    pub activity: &'a Activity,
    pub config: &'a Resolved,
    pub tasks: &'a TaskRead,
    /// The pages' mentions of tasks (Promises' `context::mentions`), read when there are tasks.
    pub mentions: &'a [Mention],
    pub git: Git,
    pub crypt: &'a CryptState,
    /// The store's own state beside its pages, which the store tokens come from.
    pub upkeep: &'a Upkeep,
    /// `health --stale N`: N over every page's quiet threshold.
    pub stale: Option<i64>,
    /// The sensitive pages (the Meetings context's set): their items say so, and the summary counts them.
    pub sensitive: &'a BTreeSet<RelPath>,
    /// The contexts' dated items (the meetings).
    pub dated: &'a [&'a dyn DatedSource],
    /// The contexts' workload tokens (the `meetings` token).
    pub token_sources: &'a [&'a dyn TokenSource],
}

/// How a source the briefing read stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum SourceState {
    Ok,
    Unavailable,
    Off,
    Skipped,
    Degraded,
    Absent,
    Locked,
    Plain,
    Stale,
}

impl SourceState {
    pub fn name(self) -> &'static str {
        self.into()
    }

    /// The state of the dstask source: the one named as Promises names the task read's state, so the day's
    /// `sources.dstask.state` and meet's `tasks_state` are one word.
    pub fn of_tasks(read: ReadState) -> SourceState {
        *SourceState::VARIANTS
            .iter()
            .find(|s| s.name() == read.name())
            .expect("every state of the task read is a state of a source")
    }
}

/// A source: its state, and what it says of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub state: SourceState,
    pub detail: Option<String>,
}

impl Source {
    fn new(state: SourceState, detail: Option<String>) -> Source {
        Source { state, detail }
    }
}

/// The store's remote: how far it is ahead and behind, and when it last fetched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remote {
    pub source: Source,
    pub fetched_at: Option<String>,
    pub behind: Option<u64>,
    pub ahead: Option<u64>,
}

/// The clock that dates the pages: today the activity clock alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum ClockKind {
    Activity,
}

/// What the briefing read, and how each stood.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sources {
    pub dstask: Source,
    pub git: Source,
    pub clock: Source,
    pub clock_kind: Option<ClockKind>,
    pub encryption: Source,
    pub remote: Remote,
}

/// The depth line: deep on some counted pages while others are quiet or owed past their alert.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Balance {
    pub deep_on: Vec<RelPath>,
    pub others_quiet: usize,
    pub owed_alert: usize,
    pub line: Option<String>,
}

/// The counts the summary line and a notification show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    pub overdue: usize,
    pub owed: usize,
    pub owed_alert: usize,
    pub due_lead: usize,
    pub due_soon: usize,
    pub meetings_today: usize,
    pub quiet: usize,
    pub waiting: usize,
    pub blocked: usize,
    pub unscheduled: usize,
    pub sensitive: usize,
    pub over_limits: Vec<GroupKey>,
    pub first_pick: Option<String>,
    pub more: More,
    pub balance: Balance,
    pub badge: Option<String>,
    /// The ready-made summary line: it names no sensitive item, only counts.
    pub line: String,
}

/// A section of the day, in the order the document lists them: the one list of the sections, whose names the
/// document's keys are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "snake_case")]
pub enum Section {
    Overdue,
    Owed,
    DueSoon,
    Meetings,
    Prepare,
    InFlight,
    Quiet,
    Waiting,
    Blocked,
    Horizon,
    Unscheduled,
}

impl Section {
    pub fn name(self) -> &'static str {
        self.into()
    }
}

/// The sections' items.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sections {
    pub overdue: Vec<Item>,
    pub owed: Vec<Item>,
    pub due_soon: Vec<Item>,
    pub meetings: Vec<Item>,
    pub prepare: Vec<Item>,
    pub in_flight: Vec<Item>,
    pub quiet: Vec<Item>,
    pub waiting: Vec<Item>,
    pub blocked: Vec<Item>,
    pub horizon: Vec<Item>,
    pub unscheduled: Vec<Item>,
}

impl Sections {
    /// The items of `section`.
    pub fn get(&self, section: Section) -> &[Item] {
        match section {
            Section::Overdue => &self.overdue,
            Section::Owed => &self.owed,
            Section::DueSoon => &self.due_soon,
            Section::Meetings => &self.meetings,
            Section::Prepare => &self.prepare,
            Section::InFlight => &self.in_flight,
            Section::Quiet => &self.quiet,
            Section::Waiting => &self.waiting,
            Section::Blocked => &self.blocked,
            Section::Horizon => &self.horizon,
            Section::Unscheduled => &self.unscheduled,
        }
    }
}

/// A live goal of the quarter (brain's `_goal_rollup`): its live children, whether it stalled (it and every live child
/// quiet past `quiet.goal_stall`) and whether it is orphaned (no live child).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoalRollup {
    pub path: RelPath,
    pub children: Vec<RelPath>,
    pub stalled: bool,
    pub orphaned: bool,
}

/// What the review reads beside the sections, from the same pass: each live work page's days since its effective
/// activity, the live goals of the quarter, and the pages quiet past their threshold, quietest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rollup {
    pub quiet_days: BTreeMap<RelPath, Option<i64>>,
    pub goals: Vec<GoalRollup>,
    pub quiet: Vec<(RelPath, i64)>,
}

/// The briefing: the tokens, the limits with a maximum, the sources, the summary, the pick, the sections and the
/// rollup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Briefing {
    pub tokens: Vec<Token>,
    pub limits: Vec<Group>,
    pub sources: Sources,
    pub summary: Summary,
    pub pick: Vec<Picked>,
    pub sections: Sections,
    pub rollup: Rollup,
}

/// The integer `key` holds in `config` (the registry declares each key read here a bounded integer).
fn int(config: &Resolved, key: &str) -> i64 {
    config.value(key).as_int().unwrap_or_else(|| panic!("the registry declares {key} an integer"))
}

/// The same, as a count.
fn count(config: &Resolved, key: &str) -> usize {
    usize::try_from(int(config, key)).unwrap_or(0)
}

/// The date `key` holds on `page`, when it holds a real one.
fn date_of(node: &Node, key: &str) -> Option<Date> {
    node.1.text(key).and_then(|t| t.parse().ok())
}

/// The unticked dated milestones of a work page, as written.
fn dated_milestones(listed: &Listed) -> Vec<(Date, String)> {
    if !is_work(&listed.page) {
        return Vec::new();
    }
    listed.milestones.iter().filter(|m| !m.ticked).filter_map(|m| m.dated.clone()).collect()
}

fn is_kind(node: &Node, kind: Kind) -> bool {
    node.1.text("kind") == Some(kind.name())
}

fn has_status(node: &Node, statuses: &[&str]) -> bool {
    node.1.text("status").is_some_and(|s| statuses.contains(&s))
}

/// How a dated item stands today: its days until the date and its flags, or none when it is neither overdue nor
/// inside the listing, which reaches as far as the longer of the window and the lead (a lead of 0 never pushes).
fn due_state(date: Date, today: Date, lead: i64, window: i64) -> Option<(i64, Vec<Flag>)> {
    let days = date.days_since(today);
    if days < 0 {
        return Some((days, vec![Flag::Overdue]));
    }
    if days > window.max(lead) {
        return None;
    }
    let mut flags = Vec::new();
    if days == 0 {
        flags.push(Flag::DueToday);
    }
    if lead > 0 && days <= lead {
        flags.push(Flag::InLead);
    }
    if days <= window {
        flags.push(Flag::InWindow);
    }
    Some((days, flags))
}

/// A goal of the quarter: whether it stalled (it and every live child quiet past the stall) and whether it has no
/// live child.
struct Goal<'a> {
    node: &'a Node,
    days: Option<i64>,
    stalled: bool,
    orphaned: bool,
    children: Vec<&'a Node>,
}

/// The one pass: what the page items share, computed once.
struct Pass<'a> {
    reading: &'a Reading<'a>,
    quiet_days: BTreeMap<RelPath, Option<i64>>,
    thresholds: BTreeMap<RelPath, Setting>,
    over_pages: BTreeSet<RelPath>,
}

impl Pass<'_> {
    /// The item for `node`: its identity, the flags every section shares, and the figures that rank it.
    fn item(&self, node: &Node) -> Item {
        let mut item = Item::page(&node.0, &node.1);
        if self.over_pages.contains(&node.0) {
            item.flag(Flag::OverLimit);
        }
        if self.reading.sensitive.contains(&node.0) {
            item.sensitive = true;
            item.flag(Flag::Sensitive);
        }
        if is_live_work(&node.1) && !is_kind(node, Kind::Goal) {
            item.quiet_days = self.quiet_days.get(&node.0).copied().flatten();
            if let Some(threshold) = self.thresholds.get(&node.0) {
                item.quiet_threshold = threshold.value().as_int();
                item.threshold_source = Some(ThresholdSource::of(threshold));
            }
        }
        item
    }

    fn lead(&self, node: &Node, inheritance: &Inheritance<'_>) -> i64 {
        inheritance.resolve(node, PerPage::LeadDays, self.reading.config).value().as_int().unwrap_or(0)
    }

    /// The days until `date`, today counting 0.
    fn days_until(&self, date: Option<Date>) -> Option<i64> {
        date.map(|d| d.days_since(self.reading.today))
    }
}

/// The briefing of `reading`.
pub fn briefing(reading: &Reading<'_>) -> Briefing {
    let (today, config, activity) = (reading.today, reading.config, reading.activity);
    let nodes: Vec<Node> = reading.pages.iter().map(|l| (l.path.clone(), l.page.clone())).collect();
    let days_of = |node: &Node| effective(node, activity, &nodes).map(|d| today.days_since(d.date));

    // -- quiet, thresholds and goals --------------------------------------------------------------------------------
    let inheritance = Inheritance::of(&nodes);
    let mut quiet_days = BTreeMap::new();
    let mut thresholds = BTreeMap::new();
    let mut quiet: Vec<(&Node, i64)> = Vec::new();
    for node in nodes.iter().filter(|n| is_live_work(&n.1)) {
        let days = days_of(node);
        quiet_days.insert(node.0.clone(), days);
        if is_kind(node, Kind::Goal) {
            continue; // a goal is stalled or orphaned, never quiet
        }
        let threshold = inheritance.resolve(node, PerPage::QuietDays, config);
        let threshold = match reading.stale {
            Some(days) => threshold.with_flag(days),
            None => threshold,
        };
        let limit = threshold.value().as_int().unwrap_or(0);
        if let Some(d) = days.filter(|&d| !threshold.never() && d > limit) {
            quiet.push((node, d));
        }
        thresholds.insert(node.0.clone(), threshold);
    }
    let stall = int(config, "quiet.goal_stall");
    let goals: Vec<Goal<'_>> = nodes
        .iter()
        .filter(|n| is_kind(n, Kind::Goal) && is_live_work(&n.1) && Horizon::of(&n.1) == Horizon::Quarter)
        .map(|g| {
            let children = live_children(g, &nodes);
            let stalled =
                std::iter::once(g).chain(children.iter().copied()).all(|p| days_of(p).is_none_or(|d| d > stall));
            Goal { node: g, days: days_of(g), stalled, orphaned: children.is_empty(), children }
        })
        .collect();

    // -- limits ------------------------------------------------------------------------------------------------------
    let selected: Vec<(RelPath, Selected<'_>)> =
        nodes.iter().map(|(path, page)| (path.clone(), Selected::of(page))).collect();
    let all_groups = groups(&selected, config);
    let over: Vec<&Group> = all_groups.iter().filter(|g| g.over()).collect();
    let over_pages: BTreeSet<RelPath> = over.iter().flat_map(|g| g.items.iter().cloned()).collect();
    let mut rollup = Rollup {
        quiet_days: quiet_days.clone(),
        goals: goals
            .iter()
            .map(|g| GoalRollup {
                path: g.node.0.clone(),
                children: g.children.iter().map(|c| c.0.clone()).collect(),
                stalled: g.stalled,
                orphaned: g.orphaned,
            })
            .collect(),
        quiet: quiet.iter().map(|(n, d)| (n.0.clone(), *d)).collect(),
    };
    rollup.quiet.sort_by(|a, b| (-a.1, &a.0).cmp(&(-b.1, &b.0)));
    let pass = Pass { reading, quiet_days, thresholds, over_pages };

    // -- dstask: open tasks, owed and waiting -----------------------------------------------------------------------
    let tasks = reading.tasks.tasks();
    let tags = Tags::of(config);
    let people = People::of(&nodes, config);
    let contexts = Contexts::of(&nodes, reading.mentions);
    let task_item = |t: &Task| Item::task(t, people.of_task(t), contexts.of_task(t), today);
    let (mut owed, mut waiting): (Vec<Item>, Vec<Item>) = (Vec::new(), Vec::new());
    // Each owed task past its alert: its threshold and its age.
    let mut alerts: Vec<(i64, i64)> = Vec::new();
    // The tagged tasks that carry no person's tag, by summary.
    let mut unmatched: Vec<String> = Vec::new();
    for t in tasks {
        let (is_owed, is_waiting) = (tags.owed(t), tags.waiting(t));
        if !(is_owed || is_waiting) {
            continue;
        }
        let mut item = task_item(t);
        if item.people.is_empty() {
            unmatched.push(item.title.clone());
        }
        if is_owed && let (Some(threshold), Some(age)) = (people.owed_alert(&item.people, item.age_days), item.age_days)
        {
            // one item in both sections, as brain's: a waiting task I also owe shows the alert there too
            item.flag(Flag::OwedAlert);
            alerts.push((threshold, age));
        }
        if is_waiting {
            waiting.push(item.clone());
        }
        if is_owed {
            owed.push(item);
        }
    }
    let oldest_first = |a: &Item, b: &Item| (-a.age_days.unwrap_or(0), &a.id).cmp(&(-b.age_days.unwrap_or(0), &b.id));
    owed.sort_by(oldest_first);
    waiting.sort_by(oldest_first);

    // -- dated items -------------------------------------------------------------------------------------------------
    let window = int(config, "due.window_days");
    let mut dated: Vec<Item> = Vec::new();
    let mut add = |mut item: Item, date: Date, lead: i64, planned: bool| {
        if let Some((days, flags)) = due_state(date, today, lead, window) {
            for f in flags {
                item.flag(f);
            }
            if planned && item.has(Flag::Overdue) {
                item.flag(Flag::PlannedPast);
            }
            item.date = Some(date);
            item.days_until = Some(days);
            dated.push(item);
        }
    };
    for (node, listed) in nodes.iter().zip(reading.pages) {
        if has_status(node, &["done", "archived"]) {
            continue;
        }
        let planned = has_status(node, &["planned"]);
        let milestones = dated_milestones(listed);
        let due = date_of(node, "due");
        if due.is_none() && milestones.is_empty() {
            continue;
        }
        let lead = pass.lead(node, &inheritance);
        if let Some(due) = due {
            add(pass.item(node), due, lead, planned);
        }
        for (date, text) in milestones {
            // The page's identity and flags; a milestone has no quiet figures of its own.
            let mut item = Item::milestone(&node.0, &node.1, date, &text).with_flags_of(&pass.item(node));
            item.sensitive = pass.reading.sensitive.contains(&node.0);
            add(item, date, lead, planned);
        }
    }
    let task_lead = int(config, "due.lead_days");
    for t in tasks {
        if let Some(due) = t.due {
            add(task_item(t), due, task_lead, false);
        }
    }
    dated.sort_by(|a, b| (a.date, &a.id).cmp(&(b.date, &b.id)));
    let (overdue, due_soon): (Vec<Item>, Vec<Item>) = dated.into_iter().partition(|i| i.has(Flag::Overdue));
    let in_lead: Vec<&Item> = due_soon.iter().filter(|i| i.has(Flag::InLead)).collect();
    let contributed = reading.dated.iter().map(|source| source.dated()).fold(Dated::default(), |mut all, more| {
        all.overdue.extend(more.overdue);
        all.meetings.extend(more.meetings);
        all.prepare.extend(more.prepare);
        all
    });
    let Dated { overdue: meet_overdue, meetings, mut prepare } = contributed;
    prepare.sort_by(|a, b| (a.date, &a.id).cmp(&(b.date, &b.id)));

    // -- quiet and goals ---------------------------------------------------------------------------------------------
    let mut quiet_items: Vec<Item> = quiet
        .iter()
        .map(|(node, _)| {
            let mut item = pass.item(node);
            item.flag(Flag::OverThreshold);
            item
        })
        .collect();
    quiet_items.sort_by(|a, b| (-a.quiet_days.unwrap_or(0), &a.id).cmp(&(-b.quiet_days.unwrap_or(0), &b.id)));
    let mut goal_items: Vec<Item> = goals
        .iter()
        .filter(|g| g.stalled || g.orphaned)
        .map(|g| {
            let mut item = pass.item(g.node);
            if g.stalled {
                item.flag(Flag::Stalled);
            }
            if g.orphaned {
                item.flag(Flag::Orphaned);
            }
            item.quiet_days = g.days;
            item
        })
        .collect();
    goal_items.sort_by(|a, b| a.id.cmp(&b.id));

    // -- in flight, blocked, unscheduled, horizon --------------------------------------------------------------------
    let by_path: BTreeMap<&RelPath, &Node> = nodes.iter().map(|n| (&n.0, n)).collect();
    let flight: BTreeSet<&RelPath> =
        all_groups.iter().filter(|g| g.key != GroupKey::Tracking || g.over()).flat_map(|g| g.items.iter()).collect();
    let mut in_flight: Vec<Item> = flight.iter().filter_map(|p| by_path.get(p)).map(|n| pass.item(n)).collect();
    in_flight.sort_by_key(|i| (!(i.attention.as_deref() == Some("focus") && i.next.is_some()), i.id.clone()));
    let mut sorted_nodes: Vec<(&Node, &Listed)> = nodes.iter().zip(reading.pages).collect();
    sorted_nodes.sort_by(|a, b| a.0.0.cmp(&b.0.0));
    let blocked: Vec<Item> =
        sorted_nodes.iter().filter(|(n, _)| has_status(n, &["blocked"])).map(|(n, _)| pass.item(n)).collect();
    let unscheduled: Vec<Item> = sorted_nodes
        .iter()
        .filter(|(n, l)| {
            is_work(&n.1)
                && has_status(n, &["planned"])
                && date_of(n, "due").is_none()
                && dated_milestones(l).is_empty()
        })
        .map(|(n, _)| {
            let mut item = pass.item(n);
            item.flag(Flag::Unscheduled);
            item
        })
        .collect();
    let mut horizon: Vec<Item> = nodes
        .iter()
        .zip(reading.pages)
        .filter(|(n, _)| is_kind(n, Kind::Goal) && is_live_work(&n.1) && Horizon::of(&n.1) != Horizon::Quarter)
        .map(|(n, l)| {
            let due = date_of(n, "due");
            let mut upcoming = dated_milestones(l);
            upcoming.sort();
            let mut item = pass.item(n);
            item.date = due;
            item.days_until = pass.days_until(due);
            item.next_milestone = upcoming.into_iter().next().map(|(date, text)| NextMilestone { date, text });
            item
        })
        .collect();
    horizon.sort_by(|a, b| (a.date.is_none(), a.date, &a.id).cmp(&(b.date.is_none(), b.date, &b.id)));

    // -- the workload tokens -----------------------------------------------------------------------------------------
    let mut tokens = Vec::new();
    if !overdue.is_empty() {
        tokens.push(Token::new(Key::Overdue, overdue.len(), format!("{} overdue", overdue.len())));
    }
    if !quiet.is_empty() {
        let n = quiet.len();
        let note = reading.stale.map(|d| format!(" >{d}d")).unwrap_or_default();
        tokens.push(Token::new(Key::Quiet, n, format!("{n} gone quiet{note}")).with_line(format!("{n} quiet")));
    }
    let stalled = goals.iter().filter(|g| g.stalled).count();
    let orphaned = goals.iter().filter(|g| g.orphaned).count();
    if stalled + orphaned > 0 {
        let mut parts = Vec::new();
        if stalled > 0 {
            parts.push(format!("{stalled} goal(s) stalled"));
        }
        if orphaned > 0 {
            parts.push(if stalled > 0 {
                format!("{orphaned} orphaned")
            } else {
                format!("{orphaned} goal(s) orphaned")
            });
        }
        tokens.push(Token::new(Key::Goals, stalled + orphaned, parts.join(", ")));
    }
    if let (Some(oldest), Some(least)) = (alerts.iter().map(|a| a.1).max(), alerts.iter().map(|a| a.0).min()) {
        let n = alerts.len();
        tokens.push(
            Token::new(Key::Owed, n, format!("{n} owed, oldest {oldest}d"))
                .with_line(format!("{n} owed past {least}d")),
        );
    }
    if !in_lead.is_empty() {
        tokens.push(Token::new(Key::DueSoon, in_lead.len(), format!("{} due soon", in_lead.len())));
    }
    if !over.is_empty() {
        let said = |sep: &str, f: &dyn Fn(&Group) -> String| over.iter().map(|g| f(g)).collect::<Vec<_>>().join(sep);
        tokens.push(
            Token::new(
                Key::Limit,
                over.len(),
                said(", ", &|g| format!("{} {}>{}", g.key.name(), g.items.len(), g.max)),
            )
            .with_line(said(" · ", &|g| format!("{} {}/{}", g.key.name(), g.items.len(), g.max))),
        );
    }
    tokens.extend(reading.token_sources.iter().flat_map(|source| source.tokens()));
    tokens.extend(store_tokens(reading, &unmatched));
    let tokens = sorted(tokens);

    // -- the pick ----------------------------------------------------------------------------------------------------
    let mut candidates: Vec<Candidate> = overdue
        .iter()
        .chain(&meet_overdue)
        .map(|i| Candidate { reason: Reason::Overdue, rank: Rank::Date(i.date), item: i.clone() })
        .collect();
    candidates.extend(meetings.iter().filter(|i| i.days_until == Some(0)).map(|i| Candidate {
        reason: Reason::MeetingToday,
        rank: Rank::Date(i.date),
        item: i.clone(),
    }));
    let by_age = |reason: Reason, items: &mut dyn Iterator<Item = &Item>| -> Vec<Candidate> {
        items.map(|i| Candidate { reason, rank: Rank::Number(-i.age_days.unwrap_or(0)), item: i.clone() }).collect()
    };
    candidates.extend(by_age(Reason::OwedAlert, &mut owed.iter().filter(|i| i.has(Flag::OwedAlert))));
    candidates.extend(in_lead.iter().map(|i| Candidate {
        reason: Reason::DueLead,
        rank: Rank::Date(i.date),
        item: (*i).clone(),
    }));
    for node in nodes.iter().filter(|n| is_live_work(&n.1)) {
        let mut item = pass.item(node);
        if item.attention.as_deref() == Some("focus") && item.next.is_some() {
            let due = date_of(node, "due");
            item.date = due;
            item.days_until = pass.days_until(due);
            candidates.push(Candidate { reason: Reason::Focus, rank: Rank::Date(due), item });
        }
    }
    candidates.extend(by_age(Reason::Owed, &mut owed.iter().filter(|i| !i.has(Flag::OwedAlert))));
    candidates.extend(due_soon.iter().filter(|i| !i.has(Flag::InLead)).map(|i| Candidate {
        reason: Reason::DueSoon,
        rank: Rank::Date(i.date),
        item: i.clone(),
    }));
    candidates.extend(quiet_items.iter().map(|i| Candidate {
        reason: Reason::Quiet,
        rank: Rank::Number(-i.quiet_days.unwrap_or(0)),
        item: i.clone(),
    }));
    let (picked, more) = pick(candidates, count(config, "day.pick_max"), count(config, "day.focus_reserve"));

    // -- the summary -------------------------------------------------------------------------------------------------
    let limits: Vec<Group> = all_groups.iter().filter(|g| g.max > 0).cloned().collect();
    let quiet_paths: BTreeSet<&RelPath> = quiet.iter().map(|(n, _)| &n.0).collect();
    let counted: BTreeSet<&RelPath> = all_groups.iter().flat_map(|g| g.items.iter()).collect();
    let balance = balance(&pass, &counted, &quiet_paths, &alerts);
    let (owed_count, waiting_count) = (owed.len(), waiting.len());
    let meetings_today = meetings.iter().filter(|i| i.days_until == Some(0)).count();
    let mut overdue = overdue;
    overdue.extend(meet_overdue);
    overdue.sort_by(|a, b| (a.date, &a.id).cmp(&(b.date, &b.id)));
    let sections = Sections {
        overdue,
        owed,
        due_soon,
        meetings,
        prepare,
        in_flight,
        quiet: quiet_items.into_iter().chain(goal_items).collect(),
        waiting,
        blocked,
        horizon,
        unscheduled,
    };
    let sensitive: BTreeSet<&str> = Section::VARIANTS
        .iter()
        .flat_map(|&section| sections.get(section))
        .filter(|i| i.sensitive)
        .map(|i| i.id.as_str())
        .collect();
    let mut summary = Summary {
        overdue: sections.overdue.len(),
        owed: owed_count,
        owed_alert: alerts.len(),
        due_lead: sections.due_soon.iter().filter(|i| i.has(Flag::InLead)).count(),
        due_soon: sections.due_soon.len(),
        meetings_today,
        quiet: quiet.len(),
        waiting: waiting_count,
        blocked: sections.blocked.len(),
        unscheduled: sections.unscheduled.len(),
        sensitive: sensitive.len(),
        over_limits: over.iter().map(|g| g.key).collect(),
        first_pick: picked.first().map(|p| p.item.id.clone()),
        more,
        balance,
        badge: badge(&picked),
        line: String::new(),
    };
    summary.line = summary_line(&summary, &limits, &picked);
    Briefing { tokens, limits, sources: sources(reading), summary, pick: picked, sections, rollup }
}

impl Item {
    /// This item with the flags of `other` added.
    fn with_flags_of(mut self, other: &Item) -> Item {
        for f in other.flags() {
            self.flag(f);
        }
        self
    }
}

/// The depth line: deep when a counted page had activity within `quiet.focus` days and another counted page is quiet
/// or a task is owed past its alert (`alerts`, each its threshold and its age). Empty with the clock degraded or
/// `quiet.focus = 0`.
fn balance(
    pass: &Pass<'_>,
    counted: &BTreeSet<&RelPath>,
    quiet_paths: &BTreeSet<&RelPath>,
    alerts: &[(i64, i64)],
) -> Balance {
    let window = int(pass.reading.config, "quiet.focus");
    if pass.reading.activity.state != State::Ok || window == 0 {
        return Balance::default();
    }
    let today = pass.reading.today;
    let mut deep: Vec<(&RelPath, i64)> = Vec::new();
    for path in counted {
        let own = || pass.reading.activity.dates.get(*path).map(|d| today.days_since(d.date));
        let days = pass.quiet_days.get(*path).copied().flatten().or_else(own);
        if let Some(d) = days.filter(|&d| d <= window) {
            deep.push((path, d));
        }
    }
    let others = counted.iter().filter(|p| quiet_paths.contains(*p) && !deep.iter().any(|(d, _)| d == *p)).count();
    if deep.is_empty() || (others == 0 && alerts.is_empty()) {
        return Balance::default();
    }
    let newest = deep.iter().map(|(_, d)| *d).min().unwrap_or(0);
    let when = if newest == 0 { "today".to_owned() } else { format!("{newest}d ago") };
    let slugs: Vec<&str> = deep.iter().map(|(p, _)| pinax_pages::page::stem(p.as_str())).collect();
    let mut line = format!("deep on {} (active {when})", slugs.join(", "));
    if others > 0 {
        line.push_str(&format!(" · {others} other counted page{} quiet", if others == 1 { "" } else { "s" }));
    }
    if let Some(least) = alerts.iter().map(|a| a.0).min() {
        line.push_str(&format!(" · {} owed past {least}d", alerts.len()));
    }
    Balance {
        deep_on: deep.iter().map(|(p, _)| (*p).clone()).collect(),
        others_quiet: others,
        owed_alert: alerts.len(),
        line: Some(line),
    }
}

/// A limit's segment, as the summary line and the day's header show it: `<group> <count>/<max>`, ` ⚠` when over.
pub fn limit_segment(key: GroupKey, count: usize, max: usize, over: bool) -> String {
    format!("{} {count}/{max}{}", key.name(), if over { " ⚠" } else { "" })
}

/// The segments of the limits with a maximum.
fn limit_segments(limits: &[Group]) -> Vec<String> {
    limits.iter().map(|g| limit_segment(g.key, g.items.len(), g.max, g.over())).collect()
}

/// The summary line: the limits, the counts, and the first pick's next step unless it is sensitive.
fn summary_line(s: &Summary, limits: &[Group], pick: &[Picked]) -> String {
    let mut segs = limit_segments(limits);
    if s.overdue > 0 {
        segs.push(format!("{} overdue", s.overdue));
    }
    if s.owed > 0 {
        segs.push(format!("{} owed{}", s.owed, if s.owed_alert > 0 { " ⚠" } else { "" }));
    }
    if s.due_lead > 0 {
        segs.push(format!("{} due soon", s.due_lead));
    }
    if s.meetings_today > 0 {
        segs.push(format!("{} meeting{} today", s.meetings_today, if s.meetings_today == 1 { "" } else { "s" }));
    }
    if s.quiet > 0 {
        segs.push(format!("{} quiet", s.quiet));
    }
    if let Some(first) = pick.first().map(|p| &p.item).filter(|i| !i.sensitive)
        && let Some(next) = &first.next
    {
        segs.push(format!("next: {next}"));
    }
    if segs.is_empty() { "nothing pending".to_owned() } else { segs.join(" · ") }
}

/// The sources the briefing read: dstask, git, the activity clock, the encryption, and the remote (ST27 reads it).
fn sources(reading: &Reading<'_>) -> Sources {
    use SourceState as S;
    let dstask = Source::new(S::of_tasks(reading.tasks.state()), reading.tasks.detail());
    let git = git_source(&reading.git);
    let clock = match &reading.activity.state {
        State::Ok => Source::new(S::Ok, None),
        State::Degraded(why) => Source::new(S::Degraded, Some(why.to_string())),
    };
    let crypt = reading.crypt;
    let encryption = match crypt {
        CryptState::Unlocked => Source::new(S::Ok, Some("unlocked".to_owned())),
        CryptState::Locked(_) => {
            let remedy = crypt.remedy().map(|r| r.to_string()).unwrap_or_default();
            Source::new(S::Locked, Some(format!("{} — {remedy}", crypt.detail())))
        }
        CryptState::Plain => Source::new(S::Plain, Some("not encrypted".to_owned())),
        CryptState::Off => Source::new(S::Off, Some(crypt.detail())),
    };
    let remote = match (&git.state, &reading.upkeep.remote) {
        (S::Ok, Some(state)) => Remote {
            source: Source::new(if state.fetched_at.is_some() { S::Ok } else { S::Stale }, None),
            fetched_at: state.fetched_at.clone(),
            behind: Some(state.behind),
            ahead: Some(state.ahead),
        },
        _ => Remote { source: Source::new(S::Off, None), fetched_at: None, behind: None, ahead: None },
    };
    Sources { dstask, git, clock, clock_kind: Some(ClockKind::Activity), encryption, remote }
}

/// The store tokens: the upkeep's (`hygiene`), then the pages never verified (live work with no `verified`, at least
/// `verify.grace_days` old, or of no date), a dstask that cannot be read while tasks are tagged, the tagged tasks of
/// no person (`unmatched`, their summaries), and a degraded clock.
fn store_tokens(reading: &Reading<'_>, unmatched: &[String]) -> Vec<Token> {
    let mut tokens = hygiene::tokens(reading.upkeep, reading.crypt, reading.today);
    let unverified = unverified(reading).len();
    if unverified > 0 {
        tokens.push(Token::new(Key::Unverified, unverified, format!("{unverified} never verified")));
    }
    if Tags::of(reading.config).any() {
        let failed = match reading.tasks {
            TaskRead::Unavailable(why) => Some(("unavailable", why)),
            TaskRead::Absent(why) => Some(("absent", why)),
            _ => None,
        };
        if let Some((state, why)) = failed {
            tokens.push(Token::new(Key::Dstask, 1, format!("dstask {state}: {why}")));
        }
    }
    if !unmatched.is_empty() {
        let named: Vec<&str> = unmatched.iter().take(3).map(String::as_str).collect();
        let detail = format!("{} open task(s) carry no person tag: {}", unmatched.len(), named.join(", "));
        tokens.push(Token::new(Key::DstaskUnmatched, unmatched.len(), detail));
    }
    if let State::Degraded(why) = &reading.activity.state {
        tokens.push(Token::new(Key::Clock, 1, format!("activity clock degraded ({why})")));
    }
    tokens
}

/// The pages never verified (brain's `unverified`): live work with no `verified`, at least `verify.grace_days` old, or
/// of no date; in the reading's order.
pub fn unverified<'a>(reading: &Reading<'a>) -> Vec<&'a RelPath> {
    let grace = int(reading.config, "verify.grace_days");
    reading
        .pages
        .iter()
        .filter(|l| is_live_work(&l.page) && l.page.get("verified").is_none_or(|v| v.is_falsy()))
        .filter(|l| {
            let created = l.page.text("created").and_then(|t| t.parse::<Date>().ok());
            created.is_none_or(|c| reading.today.days_since(c) >= grace)
        })
        .map(|l| &l.path)
        .collect()
}

/// A summary with nothing counted, saying `line`.
fn summary_of_nothing(line: String) -> Summary {
    Summary {
        overdue: 0,
        owed: 0,
        owed_alert: 0,
        due_lead: 0,
        due_soon: 0,
        meetings_today: 0,
        quiet: 0,
        waiting: 0,
        blocked: 0,
        unscheduled: 0,
        sensitive: 0,
        over_limits: Vec::new(),
        first_pick: None,
        more: Reason::VARIANTS.iter().map(|&r| (r, 0)).collect(),
        balance: Balance::default(),
        badge: None,
        line,
    }
}

/// The briefing of a store in which nothing but its state was read (brain's `_empty_state`'s shape).
fn of_nothing(sources: Sources, tokens: Vec<Token>, line: String) -> Briefing {
    Briefing {
        tokens,
        limits: Vec::new(),
        sources,
        summary: summary_of_nothing(line),
        pick: Vec::new(),
        sections: Sections::default(),
        rollup: Rollup::default(),
    }
}

/// The briefing of no store at all (an empty or a missing directory): every source off, nothing to say (brain's
/// `_empty_state`).
pub fn empty() -> Briefing {
    use SourceState as S;
    let off = || Source::new(S::Off, Some("no store".to_owned()));
    let sources = Sources {
        dstask: off(),
        git: off(),
        clock: off(),
        clock_kind: None,
        encryption: off(),
        remote: Remote { source: off(), fetched_at: None, behind: None, ahead: None },
    };
    of_nothing(sources, Vec::new(), "no pinax store".to_owned())
}

/// The briefing of a locked store, `crypt`, whose repository is `git` (brain's `_locked_state`): nothing read from the
/// store (every file there is ciphertext, pinax.toml and the stamp included), the `locked` token, and `hooks` first when
/// git would not run the commit gate.
pub fn locked(crypt: &CryptState, git: &Git) -> Briefing {
    use SourceState as S;
    let fix = crypt.remedy();
    let remedy = fix.as_ref().map(ToString::to_string).unwrap_or_default();
    let detail = match fix.as_ref().and_then(Remedy::run) {
        Some(run) => format!("store is locked (git-crypt): pages are ciphertext here — run {run}"),
        None => crypt.message().unwrap_or_default(),
    };
    let mut tokens = Vec::new();
    if !crypt.hooks() {
        tokens.push(hygiene::hooks_token());
    }
    let mut token = Token::new(Key::Locked, 1, detail);
    token.remedy.clone_from(&remedy);
    tokens.push(token);
    let command = match fix {
        Some(Remedy::Repoint { .. }) => REPOINT_COMMAND,
        _ => UNLOCK_COMMAND,
    };
    let sources = Sources {
        dstask: Source::new(S::Skipped, Some("store locked".to_owned())),
        git: git_source(git),
        clock: Source::new(S::Off, Some("store locked".to_owned())),
        clock_kind: None,
        encryption: Source::new(S::Locked, Some(format!("{} — {remedy}", crypt.detail()))),
        remote: Remote { source: Source::new(S::Off, None), fetched_at: None, behind: None, ahead: None },
    };
    of_nothing(sources, tokens, format!("store locked — {command}"))
}

/// The git source of the store's repository.
fn git_source(git: &Git) -> Source {
    match git {
        Git::Repository => Source::new(SourceState::Ok, None),
        Git::NotARepository => Source::new(SourceState::Off, Some("not a git repository".to_owned())),
        Git::Failed(why) => Source::new(SourceState::Unavailable, Some(why.clone())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(text: &str) -> Date {
        text.parse().expect("a date")
    }

    #[test]
    fn every_state_of_the_task_read_is_a_source_state_of_its_name() {
        for read in <ReadState as strum::VariantArray>::VARIANTS {
            assert_eq!(SourceState::of_tasks(*read).name(), read.name());
        }
    }

    #[test]
    fn the_due_states() {
        let today = d("2026-12-09");
        assert_eq!(due_state(d("2026-12-05"), today, 0, 14), Some((-4, vec![Flag::Overdue])));
        assert_eq!(due_state(d("2026-12-09"), today, 0, 14), Some((0, vec![Flag::DueToday, Flag::InWindow])));
        assert_eq!(due_state(d("2026-12-11"), today, 3, 14), Some((2, vec![Flag::InLead, Flag::InWindow])));
        // past the window, the listing reaches as far as the lead
        assert_eq!(due_state(d("2026-12-29"), today, 30, 14), Some((20, vec![Flag::InLead])));
        assert_eq!(due_state(d("2026-12-24"), today, 0, 14), None);
    }
}
