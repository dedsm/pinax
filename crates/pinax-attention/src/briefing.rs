mod tokens;

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use pinax_activity::clock::{Activity, State};
use pinax_activity::effective::{effective, live_children};
use pinax_config::resolved::Resolved;
use pinax_encryption::state::{CryptState, REPOINT_COMMAND, Remedy, UNLOCK_COMMAND};
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_links::graph::Node;
use pinax_links::inherit::{Inheritance, PerPage, Setting};
use pinax_pages::query::{Listed, dated_milestones};
use pinax_pages::schema::{Horizon, Kind, is_live_work, is_work};
use pinax_tasks::context::{Contexts, Mention};
use pinax_tasks::people::{People, Tags};
use pinax_tasks::task::{ReadState, Task, TaskRead};
use strum::{IntoStaticStr, VariantArray};

use crate::hygiene::{self, Upkeep};
use crate::item::{Dated, DatedSource, Flag, Item, NextMilestone, ThresholdSource};
use crate::limits::{Selected, groups};
use crate::pick::{Candidate, More, Rank, Unpicked, pick, unpicked};
use crate::token::{Key, Token, TokenSource};

use tokens::tokens;
pub use tokens::unread_tasks;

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub key: GroupKey,
    pub max: usize,
    pub items: Vec<RelPath>,
}

impl Group {
    pub fn over(&self) -> bool {
        self.max > 0 && self.items.len() > self.max
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "snake_case")]
pub enum Reason {
    Overdue,
    OwedAlert,
    MeetingToday,
    DueLead,
    Focus,
    Owed,
    DueSoon,
    Quiet,
}

impl Reason {
    pub fn name(self) -> &'static str {
        self.into()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picked {
    pub rank: usize,
    pub reason: Reason,
    pub item: Item,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum SourceName {
    Tasks,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Git {
    Repository,
    NotARepository,
    Failed(String),
}

pub struct Reading<'a> {
    pub today: Date,
    pub pages: &'a [Listed],
    pub activity: &'a Activity,
    pub config: &'a Resolved,
    pub tasks: &'a TaskRead,
    pub mentions: &'a [Mention],
    pub git: Git,
    pub crypt: &'a CryptState,
    pub upkeep: &'a Upkeep,
    pub stale: Option<i64>,
    pub sensitive: &'a BTreeSet<RelPath>,
    pub dated: &'a [&'a dyn DatedSource],
    pub token_sources: &'a [&'a dyn TokenSource],
}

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

    pub fn of_tasks(read: ReadState) -> SourceState {
        *SourceState::VARIANTS
            .iter()
            .find(|s| s.name() == read.name())
            .expect("every state of the task read is a state of a source")
    }
}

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remote {
    pub source: Source,
    pub fetched_at: Option<String>,
    pub behind: Option<u64>,
    pub ahead: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum ClockKind {
    Activity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sources {
    pub tasks: Source,
    pub git: Source,
    pub clock: Source,
    pub clock_kind: Option<ClockKind>,
    pub encryption: Source,
    pub remote: Remote,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Balance {
    pub deep_on: Vec<RelPath>,
    pub others_quiet: usize,
    pub owed_alert: usize,
    pub line: Option<String>,
}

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
    pub line: String,
}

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoalRollup {
    pub path: RelPath,
    pub children: Vec<RelPath>,
    pub stalled: bool,
    pub orphaned: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rollup {
    pub quiet_days: BTreeMap<RelPath, Option<i64>>,
    pub goals: Vec<GoalRollup>,
    pub quiet: Vec<(RelPath, i64)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Briefing {
    pub tokens: Vec<Token>,
    pub limits: Vec<Group>,
    pub sources: Sources,
    pub summary: Summary,
    pub pick: Vec<Picked>,
    pub unpicked: Vec<Unpicked>,
    pub sections: Sections,
    pub rollup: Rollup,
}

fn int(config: &Resolved, key: &str) -> i64 {
    config.value(key).as_int().unwrap_or_else(|| panic!("the registry declares {key} an integer"))
}

fn count(config: &Resolved, key: &str) -> usize {
    usize::try_from(int(config, key)).unwrap_or(0)
}

fn date_of(node: &Node, key: &str) -> Option<Date> {
    node.1.text(key).and_then(|t| t.parse().ok())
}

fn is_kind(node: &Node, kind: Kind) -> bool {
    node.1.text("kind") == Some(kind.name())
}

fn has_status(node: &Node, statuses: &[&str]) -> bool {
    node.1.text("status").is_some_and(|s| statuses.contains(&s))
}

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

struct Goal<'a> {
    node: &'a Node,
    days: Option<i64>,
    stalled: bool,
    orphaned: bool,
    children: Vec<&'a Node>,
}

struct Pass<'a> {
    reading: &'a Reading<'a>,
    nodes: &'a [Node],
    inheritance: Inheritance<'a>,
    quiet_days: BTreeMap<RelPath, Option<i64>>,
    thresholds: BTreeMap<RelPath, Setting>,
    quiet: Vec<(&'a Node, i64)>,
    goals: Vec<Goal<'a>>,
    groups: Vec<Group>,
    over_pages: BTreeSet<RelPath>,
}

impl<'a> Pass<'a> {
    fn of(reading: &'a Reading<'a>, nodes: &'a [Node]) -> Pass<'a> {
        let selected: Vec<(RelPath, Selected<'_>)> =
            nodes.iter().map(|(path, page)| (path.clone(), Selected::of(page))).collect();
        let groups = groups(&selected, reading.config);
        let mut pass = Pass {
            reading,
            nodes,
            inheritance: Inheritance::of(nodes),
            quiet_days: BTreeMap::new(),
            thresholds: BTreeMap::new(),
            quiet: Vec::new(),
            goals: Vec::new(),
            over_pages: groups.iter().filter(|g| g.over()).flat_map(|g| g.items.iter().cloned()).collect(),
            groups,
        };
        pass.find_the_quiet();
        pass.goals = pass.quarter_goals();
        pass
    }

    fn days_of(&self, node: &Node) -> Option<i64> {
        effective(node, self.reading.activity, self.nodes).map(|d| self.reading.today.days_since(d.date))
    }

    fn find_the_quiet(&mut self) {
        let nodes = self.nodes;
        for node in nodes.iter().filter(|n| is_live_work(&n.1)) {
            let days = self.days_of(node);
            self.quiet_days.insert(node.0.clone(), days);
            if is_kind(node, Kind::Goal) {
                continue;
            }
            let threshold = self.inheritance.resolve(node, PerPage::QuietDays, self.reading.config);
            let threshold = match self.reading.stale {
                Some(days) => threshold.with_flag(days),
                None => threshold,
            };
            let limit = threshold.value().as_int().unwrap_or(0);
            if let Some(d) = days.filter(|&d| !threshold.never() && d > limit) {
                self.quiet.push((node, d));
            }
            self.thresholds.insert(node.0.clone(), threshold);
        }
    }

    fn quarter_goals(&self) -> Vec<Goal<'a>> {
        let stall = int(self.reading.config, "quiet.goal_stall");
        self.nodes
            .iter()
            .filter(|n| is_kind(n, Kind::Goal) && is_live_work(&n.1) && Horizon::of(&n.1) == Horizon::Quarter)
            .map(|g| {
                let children = live_children(g, self.nodes);
                let stalled = std::iter::once(g)
                    .chain(children.iter().copied())
                    .all(|p| self.days_of(p).is_none_or(|d| d > stall));
                Goal { node: g, days: self.days_of(g), stalled, orphaned: children.is_empty(), children }
            })
            .collect()
    }

    fn rollup(&self) -> Rollup {
        let mut quiet: Vec<(RelPath, i64)> = self.quiet.iter().map(|(n, d)| (n.0.clone(), *d)).collect();
        quiet.sort_by(|a, b| (-a.1, &a.0).cmp(&(-b.1, &b.0)));
        let goals = self.goals.iter().map(|g| GoalRollup {
            path: g.node.0.clone(),
            children: g.children.iter().map(|c| c.0.clone()).collect(),
            stalled: g.stalled,
            orphaned: g.orphaned,
        });
        Rollup { quiet_days: self.quiet_days.clone(), goals: goals.collect(), quiet }
    }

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

    fn lead(&self, node: &Node) -> i64 {
        self.inheritance.resolve(node, PerPage::LeadDays, self.reading.config).value().as_int().unwrap_or(0)
    }

    fn days_until(&self, date: Option<Date>) -> Option<i64> {
        date.map(|d| d.days_since(self.reading.today))
    }

    fn by_path(&self) -> Vec<(&'a Node, &'a Listed)> {
        let mut sorted: Vec<(&Node, &Listed)> = self.nodes.iter().zip(self.reading.pages).collect();
        sorted.sort_by(|a, b| a.0.0.cmp(&b.0.0));
        sorted
    }

    fn quiet_items(&self) -> Vec<Item> {
        let flagged = |(node, _): &(&Node, i64)| {
            let mut item = self.item(node);
            item.flag(Flag::OverThreshold);
            item
        };
        let mut items: Vec<Item> = self.quiet.iter().map(flagged).collect();
        items.sort_by(|a, b| (-a.quiet_days.unwrap_or(0), &a.id).cmp(&(-b.quiet_days.unwrap_or(0), &b.id)));
        items
    }

    fn goal_items(&self) -> Vec<Item> {
        let flagged = |g: &Goal<'_>| {
            let mut item = self.item(g.node);
            if g.stalled {
                item.flag(Flag::Stalled);
            }
            if g.orphaned {
                item.flag(Flag::Orphaned);
            }
            item.quiet_days = g.days;
            item
        };
        let mut items: Vec<Item> = self.goals.iter().filter(|g| g.stalled || g.orphaned).map(flagged).collect();
        items.sort_by(|a, b| a.id.cmp(&b.id));
        items
    }

    fn in_flight(&self) -> Vec<Item> {
        let shown = self.groups.iter().filter(|g| g.key != GroupKey::Tracking || g.over());
        let paths: BTreeSet<&RelPath> = shown.flat_map(|g| g.items.iter()).collect();
        let by_path: BTreeMap<&RelPath, &Node> = self.nodes.iter().map(|n| (&n.0, n)).collect();
        let mut items: Vec<Item> = paths.iter().filter_map(|p| by_path.get(p)).map(|n| self.item(n)).collect();
        items.sort_by_key(|i| (!(i.attention.as_deref() == Some("focus") && i.next.is_some()), i.id.clone()));
        items
    }

    fn blocked(&self) -> Vec<Item> {
        self.by_path().iter().filter(|(n, _)| has_status(n, &["blocked"])).map(|(n, _)| self.item(n)).collect()
    }

    fn unscheduled(&self) -> Vec<Item> {
        let is_undated = |n: &Node, l: &Listed| date_of(n, "due").is_none() && dated_milestones(l).next().is_none();
        self.by_path()
            .iter()
            .filter(|(n, l)| is_work(&n.1) && has_status(n, &["planned"]) && is_undated(n, l))
            .map(|(n, _)| {
                let mut item = self.item(n);
                item.flag(Flag::Unscheduled);
                item
            })
            .collect()
    }

    fn horizon(&self) -> Vec<Item> {
        let mut items: Vec<Item> = self
            .nodes
            .iter()
            .zip(self.reading.pages)
            .filter(|(n, _)| is_kind(n, Kind::Goal) && is_live_work(&n.1) && Horizon::of(&n.1) != Horizon::Quarter)
            .map(|(n, l)| {
                let due = date_of(n, "due");
                let mut upcoming: Vec<(Date, &str)> = dated_milestones(l).collect();
                upcoming.sort();
                let mut item = self.item(n);
                item.date = due;
                item.days_until = self.days_until(due);
                item.next_milestone =
                    upcoming.into_iter().next().map(|(date, text)| NextMilestone { date, text: text.to_owned() });
                item
            })
            .collect();
        items.sort_by(|a, b| (a.date.is_none(), a.date, &a.id).cmp(&(b.date.is_none(), b.date, &b.id)));
        items
    }

    fn dated(&self, tasks: &Tasks<'_>) -> Vec<Item> {
        let config = self.reading.config;
        let window = int(config, "due.window_days");
        let mut dated: Vec<Item> = Vec::new();
        let mut add = |mut item: Item, date: Date, lead: i64, planned: bool| {
            if let Some((days, flags)) = due_state(date, self.reading.today, lead, window) {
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
        for (node, listed) in self.nodes.iter().zip(self.reading.pages) {
            if has_status(node, &["done", "archived"]) {
                continue;
            }
            let planned = has_status(node, &["planned"]);
            let milestones: Vec<(Date, &str)> = dated_milestones(listed).collect();
            let due = date_of(node, "due");
            if due.is_none() && milestones.is_empty() {
                continue;
            }
            let lead = self.lead(node);
            if let Some(due) = due {
                add(self.item(node), due, lead, planned);
            }
            for (date, text) in milestones {
                let mut item = Item::milestone(&node.0, &node.1, date, text).with_flags_of(&self.item(node));
                item.sensitive = self.reading.sensitive.contains(&node.0);
                add(item, date, lead, planned);
            }
        }
        let lead = int(config, "due.lead_days");
        for t in self.reading.tasks.tasks() {
            if let Some(due) = t.due {
                add(tasks.item(t), due, lead, false);
            }
        }
        dated.sort_by(by_date);
        dated
    }
}

fn by_date(a: &Item, b: &Item) -> Ordering {
    (a.date, &a.id).cmp(&(b.date, &b.id))
}

struct Tasks<'a> {
    people: People<'a>,
    contexts: Contexts<'a>,
    today: Date,
}

impl Tasks<'_> {
    fn item(&self, task: &Task) -> Item {
        Item::task(task, self.people.of_task(task), self.contexts.of_task(task), self.today)
    }
}

#[derive(Default)]
struct Owing {
    owed: Vec<Item>,
    waiting: Vec<Item>,
    alerts: Vec<(i64, i64)>,
    unmatched: Vec<String>,
}

fn owing(reading: &Reading<'_>, tasks: &Tasks<'_>) -> Owing {
    let tags = Tags::of(reading.config);
    let mut out = Owing::default();
    for t in reading.tasks.tasks() {
        let (is_owed, is_waiting) = (tags.owed(t), tags.waiting(t));
        if !(is_owed || is_waiting) {
            continue;
        }
        let mut item = tasks.item(t);
        if item.people.is_empty() {
            out.unmatched.push(item.title.clone());
        }
        if is_owed
            && let (Some(threshold), Some(age)) = (tasks.people.owed_alert(&item.people, item.age_days), item.age_days)
        {
            item.flag(Flag::OwedAlert);
            out.alerts.push((threshold, age));
        }
        if is_waiting {
            out.waiting.push(item.clone());
        }
        if is_owed {
            out.owed.push(item);
        }
    }
    let oldest_first = |a: &Item, b: &Item| (-a.age_days.unwrap_or(0), &a.id).cmp(&(-b.age_days.unwrap_or(0), &b.id));
    out.owed.sort_by(oldest_first);
    out.waiting.sort_by(oldest_first);
    out
}

fn contributed(reading: &Reading<'_>) -> Dated {
    let mut all = Dated::default();
    for more in reading.dated.iter().map(|source| source.dated()) {
        all.overdue.extend(more.overdue);
        all.meetings.extend(more.meetings);
        all.prepare.extend(more.prepare);
    }
    all.prepare.sort_by(by_date);
    all
}

struct Candidates {
    offered: Vec<Candidate>,
    with_no_next: Vec<Candidate>,
}

fn candidates(pass: &Pass<'_>, sections: &Sections) -> Candidates {
    let by_day = |reason: Reason| move |i: &Item| Candidate { reason, rank: Rank::Date(i.date), item: i.clone() };
    let by_age = |reason: Reason| {
        move |i: &Item| Candidate { reason, rank: Rank::Number(-i.age_days.unwrap_or(0)), item: i.clone() }
    };
    let Sections { overdue, owed, due_soon, meetings, quiet, .. } = sections;
    let mut offered: Vec<Candidate> = overdue.iter().map(by_day(Reason::Overdue)).collect();
    offered.extend(meetings.iter().filter(|i| i.days_until == Some(0)).map(by_day(Reason::MeetingToday)));
    offered.extend(owed.iter().filter(|i| i.has(Flag::OwedAlert)).map(by_age(Reason::OwedAlert)));
    offered.extend(due_soon.iter().filter(|i| i.has(Flag::InLead)).map(by_day(Reason::DueLead)));
    let mut with_no_next = Vec::new();
    for node in pass.nodes.iter().filter(|n| is_live_work(&n.1)) {
        let mut item = pass.item(node);
        if item.attention.as_deref() == Some("focus") {
            item.date = date_of(node, "due");
            item.days_until = pass.days_until(item.date);
            let of = if item.next.is_some() { &mut offered } else { &mut with_no_next };
            of.push(by_day(Reason::Focus)(&item));
        }
    }
    offered.extend(owed.iter().filter(|i| !i.has(Flag::OwedAlert)).map(by_age(Reason::Owed)));
    offered.extend(due_soon.iter().filter(|i| !i.has(Flag::InLead)).map(by_day(Reason::DueSoon)));
    offered.extend(quiet.iter().map(|i| Candidate {
        reason: Reason::Quiet,
        rank: Rank::Number(-i.quiet_days.unwrap_or(0)),
        item: i.clone(),
    }));
    Candidates { offered, with_no_next }
}

fn summary(pass: &Pass<'_>, sections: &Sections, alerts: &[(i64, i64)], picked: &[Picked], more: More) -> Summary {
    let shown = Section::VARIANTS.iter().flat_map(|&section| sections.get(section));
    let sensitive: BTreeSet<&str> = shown.filter(|i| i.sensitive).map(|i| i.id.as_str()).collect();
    Summary {
        overdue: sections.overdue.len(),
        owed: sections.owed.len(),
        owed_alert: alerts.len(),
        due_lead: sections.due_soon.iter().filter(|i| i.has(Flag::InLead)).count(),
        due_soon: sections.due_soon.len(),
        meetings_today: sections.meetings.iter().filter(|i| i.days_until == Some(0)).count(),
        quiet: pass.quiet.len(),
        waiting: sections.waiting.len(),
        blocked: sections.blocked.len(),
        unscheduled: sections.unscheduled.len(),
        sensitive: sensitive.len(),
        over_limits: pass.groups.iter().filter(|g| g.over()).map(|g| g.key).collect(),
        first_pick: picked.first().map(|p| p.item.id.clone()),
        more,
        balance: balance(pass, alerts),
        line: String::new(),
    }
}

pub fn briefing(reading: &Reading<'_>) -> Briefing {
    let config = reading.config;
    let nodes: Vec<Node> = reading.pages.iter().map(|l| (l.path.clone(), l.page.clone())).collect();
    let pass = Pass::of(reading, &nodes);
    let tasks = Tasks {
        people: People::of(&nodes, config),
        contexts: Contexts::of(&nodes, reading.mentions, reading.sensitive),
        today: reading.today,
    };
    let Owing { owed, waiting, alerts, unmatched } = owing(reading, &tasks);
    let (mut overdue, due_soon): (Vec<Item>, Vec<Item>) =
        pass.dated(&tasks).into_iter().partition(|i| i.has(Flag::Overdue));
    let tokens = tokens(&pass, overdue.len(), &due_soon, &alerts, &unmatched);
    let Dated { overdue: meet_overdue, meetings, prepare } = contributed(reading);
    overdue.extend(meet_overdue);
    overdue.sort_by(by_date);
    let mut sections = Sections {
        overdue,
        owed,
        due_soon,
        meetings,
        prepare,
        in_flight: pass.in_flight(),
        quiet: pass.quiet_items(),
        waiting,
        blocked: pass.blocked(),
        horizon: pass.horizon(),
        unscheduled: pass.unscheduled(),
    };
    let Candidates { offered, with_no_next } = candidates(&pass, &sections);
    sections.quiet.extend(pass.goal_items());
    let (picked, more) = pick(offered.clone(), count(config, "day.pick_max"), count(config, "day.focus_reserve"));
    let unpicked = unpicked(offered.into_iter().chain(with_no_next).collect(), &picked);
    let limits: Vec<Group> = pass.groups.iter().filter(|g| g.max > 0).cloned().collect();
    let mut summary = summary(&pass, &sections, &alerts, &picked, more);
    summary.line = summary_line(&summary, &limits, &picked);
    let rollup = pass.rollup();
    Briefing { tokens, limits, sources: sources(reading), summary, pick: picked, unpicked, sections, rollup }
}

impl Item {
    fn with_flags_of(mut self, other: &Item) -> Item {
        for f in other.flags() {
            self.flag(f);
        }
        self
    }
}

fn balance(pass: &Pass<'_>, alerts: &[(i64, i64)]) -> Balance {
    let window = int(pass.reading.config, "quiet.focus");
    if pass.reading.activity.state != State::Ok || window == 0 {
        return Balance::default();
    }
    let today = pass.reading.today;
    let quiet_paths: BTreeSet<&RelPath> = pass.quiet.iter().map(|(n, _)| &n.0).collect();
    let counted: BTreeSet<&RelPath> = pass.groups.iter().flat_map(|g| g.items.iter()).collect();
    let mut deep: Vec<(&RelPath, i64)> = Vec::new();
    for path in &counted {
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

pub fn limit_segment(key: GroupKey, count: usize, max: usize, over: bool) -> String {
    format!("{} {count}/{max}{}", key.name(), if over { " ⚠" } else { "" })
}

fn limit_segments(limits: &[Group]) -> Vec<String> {
    limits.iter().map(|g| limit_segment(g.key, g.items.len(), g.max, g.over())).collect()
}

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

fn sources(reading: &Reading<'_>) -> Sources {
    use SourceState as S;
    let tasks = Source::new(S::of_tasks(reading.tasks.state()), reading.tasks.detail());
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
    Sources { tasks, git, clock, clock_kind: Some(ClockKind::Activity), encryption, remote }
}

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
        line,
    }
}

fn of_nothing(sources: Sources, tokens: Vec<Token>, line: String) -> Briefing {
    Briefing {
        tokens,
        limits: Vec::new(),
        sources,
        summary: summary_of_nothing(line),
        pick: Vec::new(),
        unpicked: Vec::new(),
        sections: Sections::default(),
        rollup: Rollup::default(),
    }
}

pub fn empty() -> Briefing {
    use SourceState as S;
    let off = || Source::new(S::Off, Some("no store".to_owned()));
    let sources = Sources {
        tasks: off(),
        git: off(),
        clock: off(),
        clock_kind: None,
        encryption: off(),
        remote: Remote { source: off(), fetched_at: None, behind: None, ahead: None },
    };
    of_nothing(sources, Vec::new(), "no pinax store".to_owned())
}

pub fn locked(crypt: &CryptState, git: &Git) -> Briefing {
    use SourceState as S;
    let fix = crypt.remedy();
    let remedy = fix.as_ref().map(ToString::to_string).unwrap_or_default();
    let detail = match fix.as_ref().and_then(Remedy::run) {
        Some(run) if let Some(program) = crypt.missing_program() => {
            format!("git-crypt is not at {program}, where the store looks for it — run {run}")
        }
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
    let mends = match &fix {
        Some(Remedy::Repoint { .. }) => REPOINT_COMMAND,
        Some(Remedy::Git(how)) => how,
        _ => UNLOCK_COMMAND,
    };
    let sources = Sources {
        tasks: Source::new(S::Skipped, Some("store locked".to_owned())),
        git: git_source(git),
        clock: Source::new(S::Off, Some("store locked".to_owned())),
        clock_kind: None,
        encryption: Source::new(S::Locked, Some(format!("{} — {remedy}", crypt.detail()))),
        remote: Remote { source: Source::new(S::Off, None), fetched_at: None, behind: None, ahead: None },
    };
    of_nothing(sources, tokens, format!("store locked — {mends}"))
}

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
        assert_eq!(due_state(d("2026-12-29"), today, 30, 14), Some((20, vec![Flag::InLead])));
        assert_eq!(due_state(d("2026-12-24"), today, 0, 14), None);
    }
}
