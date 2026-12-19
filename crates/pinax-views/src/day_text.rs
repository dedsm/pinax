//! `pinax day`'s text (brain.py 9977–10098: `_when`, `_item_line`, `_sources_line`, `_FULL_SECTIONS`,
//! `_counts_line`, `_day_text`): the same view as pinax.day/1, rendered from its document. The short view is the
//! header, the limits, the balance, the pick and what it left out, counted; `--full` adds every section that has
//! items and the tokens. The sources that are neither ok nor off without a reason close it.

use pinax_attention::briefing::{Reason, Section, SourceState, limit_segment};
use pinax_attention::item::{Flag, ItemType};
use pinax_kernel::date::Date;

use crate::day::{DayDoc, ItemJson, Named};

/// The days of the week, Monday first.
const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// The sections `--full` shows, in order, each with its title.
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

/// The flags an item's line names, in this order.
const NAMED_FLAGS: [Flag; 4] = [Flag::Stalled, Flag::Orphaned, Flag::OverLimit, Flag::OwedAlert];

/// When a dated item falls: `today`, `in Nd`, `Nd ago`.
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

/// One item as a line: its title (a milestone's with its page), its people (a task's), its date, its age (an undated
/// task's), how long it has been quiet past its threshold, the flags that matter, its next milestone, then its next
/// step; after `label` padded to 11 when there is one.
pub(crate) fn item_line(item: &ItemJson, label: Option<&str>) -> String {
    let is = |t: ItemType| item.kind_of.0 == t;
    let mut bits = vec![if is(ItemType::Milestone) {
        format!("{} (milestone of {})", item.title, item.path.as_deref().unwrap_or_default())
    } else {
        item.title.clone()
    }];
    if is(ItemType::Task) && !item.people.is_empty() {
        bits.push(item.people.join(", "));
    }
    if let Some(date) = &item.date {
        let what = if is(ItemType::Meeting) { "meeting" } else { "due" };
        bits.push(format!("{what} {date} ({})", item.days_until.map(when).unwrap_or_default()));
    }
    if is(ItemType::Task)
        && let (Some(age), None) = (item.age_days, &item.date)
    {
        bits.push(format!("{age}d old"));
    }
    if let (Some(days), true) = (item.quiet_days, has(item, Flag::OverThreshold)) {
        let threshold = item.quiet_threshold.map(|t| t.to_string()).unwrap_or_else(|| "None".to_owned());
        bits.push(format!("quiet {days}d > {threshold}d"));
    }
    for flag in NAMED_FLAGS {
        if has(item, flag) {
            bits.push(flag.name().replace('_', " "));
        }
    }
    if let Some(m) = &item.next_milestone {
        bits.push(format!("next milestone {} — {}", m.date, m.text));
    }
    let mut line = bits.join(" · ");
    if let Some(next) = &item.next {
        line.push_str(&format!(" → {next}"));
    }
    match label {
        Some(label) => format!("{label:<11} {line}"),
        None => line,
    }
}

/// The sources that are neither ok nor off without a reason: `<name> <state> (<detail>)`.
fn sources_line(doc: &DayDoc) -> Option<String> {
    let parts: Vec<String> = doc
        .sources()
        .filter(|(_, state, detail)| match state {
            SourceState::Ok => false,
            SourceState::Off => detail.is_some_and(|d| !d.is_empty()),
            _ => true,
        })
        .map(|(name, state, detail)| match detail.filter(|d| !d.is_empty()) {
            Some(d) => format!("{} {} ({d})", name.name(), state.name()),
            None => format!("{} {}", name.name(), state.name()),
        })
        .collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// What the short view leaves out, counted: the pick's overflow, dated work in the listing that is not picked (named
/// by the reach it counted: the longer of the window and its items' days), waiting with the oldest age, blocked, and
/// planned work with no date.
fn counts_line(doc: &DayDoc, window: i64) -> Option<String> {
    let picked: Vec<&str> = doc.pick.iter().map(|p| p.item.id.as_str()).collect();
    let mut segs: Vec<String> = doc
        .summary
        .more
        .0
        .iter()
        .filter(|(reason, n)| *n > 0 && !matches!(reason, Reason::DueLead | Reason::DueSoon))
        .map(|(reason, n)| format!("{n} more {}", reason.name().replace('_', " ")))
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
    (!segs.is_empty()).then(|| format!("+ {}", segs.join(" · ")))
}

/// The text of `doc`: short, or every section with `full`; `window` is `due.window_days`.
pub fn text(doc: &DayDoc, full: bool, window: i64) -> String {
    let Some(store) = &doc.store else { return format!("{}\n", doc.summary.line) };
    let weekday = doc.date.parse::<Date>().map(|d| WEEKDAYS[usize::from(d.weekday())]).unwrap_or_default();
    let shown = match store.version {
        Some(v) => format!("v{v}"),
        None if doc.sources.encryption.state.0 == SourceState::Locked => "locked".to_owned(),
        None => "unstamped".to_owned(),
    };
    let mut head =
        format!("pinax day — {weekday} {} · store {shown} · dstask {}", doc.date, doc.sources.dstask.state.0.name());
    if let Some(fetched) = doc.sources.remote.fetched_at.as_deref().and_then(|f| f.get(11..16)) {
        head.push_str(&format!(" · fetched {fetched}"));
    }
    let mut out = vec![head];
    let limits: Vec<String> = doc.limits.iter().map(|g| limit_segment(g.key.0, g.count, g.max, g.over)).collect();
    if !limits.is_empty() {
        out.push(limits.join(" · "));
    }
    if let Some(balance) = &doc.summary.balance.line {
        out.push(balance.clone());
    }
    out.extend([String::new(), "Pick".to_owned()]);
    if doc.pick.is_empty() {
        out.push("  nothing to pick".to_owned());
    }
    for p in &doc.pick {
        let label = p.reason.0.name().replace('_', " ");
        out.push(format!("  {}. {}", p.rank, item_line(&p.item, Some(&label))));
    }
    if let Some(counts) = counts_line(doc, window) {
        out.extend([String::new(), counts]);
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
    if let Some(line) = sources_line(doc) {
        out.extend([String::new(), line]);
    }
    if !full {
        out.extend([String::new(), "pinax day --full for everything".to_owned()]);
    }
    out.join("\n") + "\n"
}
