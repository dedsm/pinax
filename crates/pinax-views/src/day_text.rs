use pinax_attention::briefing::{Reason, Section, SourceState, limit_segment};
use pinax_attention::item::{Flag, ItemType};
use pinax_kernel::date::Date;
use schemars::JsonSchema;
use serde::Serialize;

use crate::day::{DayDoc, ItemJson, Named, PickJson};

const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

const FULL_SECTIONS: [(Section, &str); 11] = [
    (Section::Overdue, "Overdue"),
    (Section::Owed, "Owed"),
    (Section::DueSoon, "Due soon"),
    (Section::Meetings, "Meetings"),
    (Section::Prepare, "To prepare"),
    (Section::InFlight, "In flight"),
    (Section::Quiet, "Gone quiet"),
    (Section::Waiting, "Waiting on others"),
    (Section::Blocked, "Blocked"),
    (Section::Unscheduled, "Unscheduled"),
    (Section::Horizon, "Horizon"),
];

const NAMED_FLAGS: [Flag; 4] = [Flag::Stalled, Flag::Orphaned, Flag::OverLimit, Flag::OwedAlert];

fn when(days: i64) -> String {
    match days {
        0 => "today".to_owned(),
        d if d > 0 => format!("in {d}d"),
        d => format!("{}d ago", -d),
    }
}

fn has(item: &ItemJson, flag: Flag) -> bool {
    item.flags.contains(&Named(flag))
}

fn spaced(name: &str) -> String {
    name.replace('_', " ")
}

/// An item as the day's text says it: `flags` every flag it has, `milestone` its next one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ItemWords {
    pub title: String,
    pub facts: Vec<String>,
    pub flags: Vec<String>,
    pub milestone: Option<String>,
    pub next: Option<String>,
}

/// A pick: why it is one, and its item.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct PickWords {
    pub reason: String,
    pub item: ItemWords,
}

/// The day as `pinax day` words it, part by part.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct DayWords {
    pub date: String,
    pub limits: Vec<String>,
    pub balance: Option<String>,
    pub picks: Vec<PickWords>,
    pub nothing: String,
    pub counts: Vec<String>,
    pub sources: Vec<String>,
}

impl DayWords {
    pub fn of(doc: &DayDoc, window: i64) -> DayWords {
        let weekday = doc.date.parse::<Date>().map(|d| WEEKDAYS[usize::from(d.weekday())]).unwrap_or_default();
        let pick = |p: &PickJson| PickWords { reason: spaced(p.reason.0.name()), item: ItemWords::of(&p.item) };
        DayWords {
            date: format!("{weekday} {}", doc.date),
            limits: doc.limits.iter().map(|g| limit_segment(g.key.0, g.count, g.max, g.over)).collect(),
            balance: doc.summary.balance.line.clone(),
            picks: doc.pick.iter().map(pick).collect(),
            nothing: "nothing to pick".to_owned(),
            counts: counts(doc, window),
            sources: sources(doc),
        }
    }
}

impl ItemWords {
    fn of(item: &ItemJson) -> ItemWords {
        let is = |t: ItemType| item.kind_of.0 == t;
        let title = if is(ItemType::Milestone) {
            format!("{} (milestone of {})", item.title, item.path.as_deref().unwrap_or_default())
        } else {
            item.title.clone()
        };
        let mut facts = Vec::new();
        if is(ItemType::Task) && !item.people.is_empty() {
            facts.push(item.people.join(", "));
        }
        if let Some(date) = &item.date {
            let what = if is(ItemType::Meeting) { "meeting" } else { "due" };
            facts.push(format!("{what} {date} ({})", item.days_until.map(when).unwrap_or_default()));
        }
        if is(ItemType::Task)
            && let (Some(age), None) = (item.age_days, &item.date)
        {
            facts.push(format!("{age}d old"));
        }
        if let (Some(days), true) = (item.quiet_days, has(item, Flag::OverThreshold)) {
            let threshold = item.quiet_threshold.map(|t| t.to_string()).unwrap_or_else(|| "None".to_owned());
            facts.push(format!("quiet {days}d > {threshold}d"));
        }
        ItemWords {
            title,
            facts,
            flags: item.flags.iter().map(|flag| spaced(flag.0.name())).collect(),
            milestone: item.next_milestone.as_ref().map(|m| format!("next milestone {} — {}", m.date, m.text)),
            next: item.next.clone(),
        }
    }
}

pub(crate) fn item_line(item: &ItemJson, label: Option<&str>) -> String {
    let ItemWords { title, facts, milestone, next, .. } = ItemWords::of(item);
    let flags = NAMED_FLAGS.iter().filter(|&&flag| has(item, flag)).map(|flag| spaced(flag.name()));
    let bits: Vec<String> = std::iter::once(title).chain(facts).chain(flags).chain(milestone).collect();
    let mut line = bits.join(" · ");
    if let Some(next) = next {
        line.push_str(&format!(" → {next}"));
    }
    match label {
        Some(label) => format!("{label:<11} {line}"),
        None => line,
    }
}

fn sources(doc: &DayDoc) -> Vec<String> {
    doc.sources()
        .filter(|(_, state, detail)| match state {
            SourceState::Ok => false,
            SourceState::Off => detail.is_some_and(|d| !d.is_empty()),
            _ => true,
        })
        .map(|(name, state, detail)| match detail.filter(|d| !d.is_empty()) {
            Some(d) => format!("{} {} ({d})", name.name(), state.name()),
            None => format!("{} {}", name.name(), state.name()),
        })
        .collect()
}

fn counts(doc: &DayDoc, window: i64) -> Vec<String> {
    let picked: Vec<&str> = doc.pick.iter().map(|p| p.item.id.as_str()).collect();
    let mut segs: Vec<String> = doc
        .summary
        .more
        .0
        .iter()
        .filter(|(reason, n)| *n > 0 && !matches!(reason, Reason::DueLead | Reason::DueSoon))
        .map(|(reason, n)| format!("{n} more {}", spaced(reason.name())))
        .collect();
    let sec = |section| doc.sections.get(section);
    let due: Vec<&ItemJson> = sec(Section::DueSoon).iter().filter(|i| !picked.contains(&i.id.as_str())).collect();
    if !due.is_empty() {
        let reach = due.iter().filter_map(|i| i.days_until).fold(window, i64::max);
        segs.push(format!("{} due within {reach}d", due.len()));
    }
    let waiting = sec(Section::Waiting);
    if !waiting.is_empty() {
        let oldest = waiting.iter().map(|i| i.age_days.unwrap_or(0)).max().unwrap_or(0);
        segs.push(format!("{} waiting ({oldest}d)", waiting.len()));
    }
    if !sec(Section::Blocked).is_empty() {
        segs.push(format!("{} blocked", sec(Section::Blocked).len()));
    }
    if !sec(Section::Unscheduled).is_empty() {
        segs.push(format!("{} unscheduled", sec(Section::Unscheduled).len()));
    }
    segs
}

pub fn text(doc: &DayDoc, full: bool, window: i64) -> String {
    let Some(store) = &doc.store else { return format!("{}\n", doc.summary.line) };
    let words = DayWords::of(doc, window);
    let shown = match store.version {
        Some(v) => format!("v{v}"),
        None if doc.sources.encryption.state.0 == SourceState::Locked => "locked".to_owned(),
        None => "unstamped".to_owned(),
    };
    let mut head = format!("pinax day — {} · store {shown} · dstask {}", words.date, doc.sources.dstask.state.0.name());
    if let Some(fetched) = doc.sources.remote.fetched_at.as_deref().and_then(|f| f.get(11..16)) {
        head.push_str(&format!(" · fetched {fetched}"));
    }
    let mut out = vec![head];
    if !words.limits.is_empty() {
        out.push(words.limits.join(" · "));
    }
    out.extend(words.balance);
    out.extend([String::new(), "Pick".to_owned()]);
    if doc.pick.is_empty() {
        out.push(format!("  {}", words.nothing));
    }
    for (p, said) in doc.pick.iter().zip(&words.picks) {
        out.push(format!("  {}. {}", p.rank, item_line(&p.item, Some(&said.reason))));
    }
    if !words.counts.is_empty() {
        out.extend([String::new(), format!("+ {}", words.counts.join(" · "))]);
    }
    if full {
        for (key, title) in FULL_SECTIONS {
            let items = doc.sections.get(key);
            if !items.is_empty() {
                out.extend([String::new(), format!("{title} ({})", items.len())]);
                out.extend(items.iter().map(|i| format!("  {}", item_line(i, None))));
            }
        }
        if !doc.tokens.is_empty() {
            out.extend([String::new(), "Tokens".to_owned()]);
            out.extend(
                doc.tokens.iter().map(|t| format!("  {} [{}] {} — {}", t.key, t.class.0.name(), t.detail, t.remedy)),
            );
        }
    }
    if !words.sources.is_empty() {
        out.extend([String::new(), words.sources.join(" · ")]);
    }
    if !full {
        out.extend([String::new(), "pinax day --full for everything".to_owned()]);
    }
    out.join("\n") + "\n"
}
