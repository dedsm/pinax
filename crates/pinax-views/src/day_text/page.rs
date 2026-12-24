use std::collections::{BTreeMap, BTreeSet};

use pinax_attention::briefing::{GroupKey, Reason, Section};
use pinax_attention::item::{Flag, ItemType};
use pinax_attention::token::Token;
use pinax_kernel::date::Date;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::has;
use crate::day::{DayDoc, ItemJson, LimitJson, PickJson};

const GROUPS: [(Section, &str); 11] = [
    (Section::Overdue, "overdue"),
    (Section::Owed, "owed"),
    (Section::DueSoon, "due later"),
    (Section::Meetings, "meetings"),
    (Section::Prepare, "to prepare"),
    (Section::Blocked, "blocked"),
    (Section::Waiting, "waiting on others"),
    (Section::Quiet, "gone quiet"),
    (Section::InFlight, "under way"),
    (Section::Unscheduled, "with no date"),
    (Section::Horizon, "further ahead"),
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Titles {
    pub pages: BTreeMap<String, String>,
    pub people: BTreeMap<String, String>,
}

/// An item as the day's page says it: `why` it is there, by how many `days`, the `path` of its page when it has one,
/// and the rest in one `line`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RowWords {
    pub why: String,
    pub overdue: bool,
    pub days: Option<String>,
    pub title: String,
    pub path: Option<String>,
    pub line: Option<String>,
}

/// Items no pick shows: how many of what, and the items under the group's name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GroupWords {
    pub count: String,
    pub name: String,
    pub items: Vec<RowWords>,
}

/// The day as its page says it, part by part.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PageWords {
    pub date: String,
    pub counts: String,
    pub limits: Vec<String>,
    pub balance: Option<String>,
    pub picks: Vec<RowWords>,
    pub nothing: String,
    pub left_out: String,
    pub groups: Vec<GroupWords>,
    pub sources: Vec<String>,
}

struct First {
    why: String,
    days: Option<String>,
    overdue: bool,
    dated: bool,
    blocked: bool,
}

struct Teller<'a> {
    year: Option<i32>,
    titles: &'a Titles,
}

impl PageWords {
    pub fn of(doc: &DayDoc, tokens: &[Token], titles: &Titles) -> PageWords {
        let today = doc.date.parse::<Date>().ok();
        let teller = Teller { year: today.map(Date::year), titles };
        let weekday = today.map(Date::weekday_name).unwrap_or_default();
        PageWords {
            date: format!("{weekday} {}", teller.date(&doc.date)),
            counts: counts(doc),
            limits: doc.limits.iter().filter(|limit| limit.over).map(passed).collect(),
            balance: doc.summary.balance.line.clone(),
            picks: doc.pick.iter().map(|pick| teller.row(First::of_pick(pick), &pick.item)).collect(),
            nothing: "Nothing to pick.".to_owned(),
            left_out: "Not in the list:".to_owned(),
            groups: teller.groups(doc),
            sources: tokens.iter().filter(|t| t.key.source().is_some()).map(source).collect(),
        }
    }
}

fn counted(days: i64) -> String {
    format!("{days} day{}", if days == 1 { "" } else { "s" })
}

fn some_days(days: Option<i64>) -> Option<String> {
    days.filter(|&d| d > 0).map(counted)
}

fn days_to(days: i64) -> String {
    match days {
        0 => "today".to_owned(),
        d if d > 0 => format!("{} left", counted(d)),
        d => format!("{} late", counted(-d)),
    }
}

fn sentence(text: &str) -> String {
    if text.ends_with(['.', '!', '?', '…']) { text.to_owned() } else { format!("{text}.") }
}

fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

fn counts(doc: &DayDoc) -> String {
    let summary = &doc.summary;
    let picked_past_the_lead =
        |pick: &&PickJson| matches!(pick.reason.0, Reason::DueLead | Reason::DueSoon) && !has(&pick.item, Flag::InLead);
    let due = summary.due_lead + doc.pick.iter().filter(picked_past_the_lead).count();
    let meetings = if summary.meetings_today == 1 { "meeting today" } else { "meetings today" };
    let said: Vec<String> = [
        (summary.overdue, "overdue"),
        (summary.owed_alert, "owed too long"),
        (due, "due soon"),
        (summary.meetings_today, meetings),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, what)| format!("{n} {what}"))
    .collect();
    if said.is_empty() { "Nothing is late or due soon.".to_owned() } else { format!("{}.", said.join(", ")) }
}

fn passed(limit: &LimitJson) -> String {
    let what = match limit.key.0 {
        GroupKey::Focus => "in focus",
        GroupKey::Active => "active",
        GroupKey::Tracking => "tracked",
    };
    format!("{} {what}, your limit is {}.", limit.count, limit.max)
}

fn source(token: &Token) -> String {
    if token.detail.ends_with(&token.remedy.replace('`', "")) {
        return token.detail.clone();
    }
    format!("{} — {}", token.detail, token.remedy)
}

impl First {
    fn new(why: &str, days: Option<String>) -> First {
        First { why: why.to_owned(), days, overdue: false, dated: false, blocked: false }
    }

    fn of_pick(pick: &PickJson) -> First {
        let item = &pick.item;
        match pick.reason.0 {
            Reason::Overdue => {
                let days = item.days_until.filter(|&d| d < 0).map(days_to);
                First { overdue: true, dated: days.is_some(), ..First::new("Overdue", days) }
            }
            Reason::OwedAlert => First::new("Owed too long", some_days(item.age_days)),
            Reason::DueLead | Reason::DueSoon => {
                let why = match item.days_until {
                    Some(0) => "Due today".to_owned(),
                    Some(1) => "Due tomorrow".to_owned(),
                    Some(days) => format!("Due in {}", counted(days)),
                    None => "Due".to_owned(),
                };
                First { dated: item.days_until.is_some(), ..First::new(&why, None) }
            }
            Reason::MeetingToday => First { dated: true, ..First::new("Meeting", Some("today".to_owned())) },
            Reason::Focus => First::new("Focus", None),
            Reason::Owed => First::new("Owed", some_days(item.age_days)),
            Reason::Quiet => First::new("Quiet", some_days(item.quiet_days)),
        }
    }

    fn of_group(section: Section, name: &str, item: &ItemJson) -> First {
        let quiet = some_days(item.quiet_days);
        let quiet = if section == Section::Quiet { quiet } else { quiet.map(|days| format!("{days} quiet")) };
        First {
            overdue: section == Section::Overdue,
            dated: item.days_until.is_some(),
            blocked: section == Section::Blocked,
            ..First::new(name, item.days_until.map(days_to).or_else(|| some_days(item.age_days)).or(quiet))
        }
    }
}

impl Teller<'_> {
    fn date(&self, text: &str) -> String {
        let Ok(date) = text.parse::<Date>() else { return text.to_owned() };
        let said = date.worded();
        if self.year == Some(date.year()) { said } else { format!("{said} {}", date.year()) }
    }

    fn people(&self, stems: &[String]) -> String {
        let named: Vec<&str> = stems.iter().map(|stem| self.titles.people.get(stem).unwrap_or(stem).as_str()).collect();
        match named.split_last() {
            Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
            _ => named.concat(),
        }
    }

    fn title(&self, item: &ItemJson) -> String {
        match &item.path {
            Some(path) if item.kind_of.0 == ItemType::Milestone => {
                format!("{}, of {}", item.title, self.titles.pages.get(path).unwrap_or(path))
            }
            _ => item.title.clone(),
        }
    }

    fn row(&self, first: First, item: &ItemJson) -> RowWords {
        let mut line: Vec<String> = [
            (Flag::Blocked, !first.blocked, "Blocked."),
            (Flag::Stalled, true, "Stalled."),
            (Flag::Orphaned, true, "No live work serves it."),
            (Flag::OverLimit, true, "Over your limit."),
        ]
        .into_iter()
        .filter(|(flag, unsaid, _)| *unsaid && has(item, *flag))
        .map(|(_, _, said)| said.to_owned())
        .collect();
        if item.kind_of.0 == ItemType::Task && !item.people.is_empty() {
            line.push(sentence(&format!("With {}", self.people(&item.people))));
        }
        if let Some(date) = item.date.as_ref().filter(|_| !first.dated) {
            line.push(format!("Due {}.", self.date(date)));
        }
        if let Some(next) = &item.next_milestone {
            line.push(sentence(&format!("Then {}: {}", self.date(&next.date), next.text)));
        }
        line.extend(item.next.as_ref().map(|next| format!("Next: {next}")));
        RowWords {
            why: first.why,
            overdue: first.overdue,
            days: first.days,
            title: self.title(item),
            path: item.path.clone(),
            line: (!line.is_empty()).then(|| line.join(" ")),
        }
    }

    fn groups(&self, doc: &DayDoc) -> Vec<GroupWords> {
        let mut shown: BTreeSet<&str> = doc.pick.iter().map(|pick| pick.item.id.as_str()).collect();
        let mut groups = Vec::new();
        for (section, said) in GROUPS {
            let name = capital(said);
            let items: Vec<RowWords> = doc
                .sections
                .get(section)
                .iter()
                .filter(|item| shown.insert(&item.id))
                .map(|item| self.row(First::of_group(section, &name, item), item))
                .collect();
            if !items.is_empty() {
                let of = if section == Section::Meetings && items.len() == 1 { "meeting" } else { said };
                groups.push(GroupWords { count: format!("{} {of}", items.len()), name, items });
            }
        }
        groups
    }
}
