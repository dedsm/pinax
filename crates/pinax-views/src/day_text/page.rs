use std::collections::{BTreeMap, BTreeSet};

use pinax_attention::briefing::{GroupKey, Reason, Section};
use pinax_attention::item::milestone_id;
use pinax_attention::item::{Flag, ItemType};
use pinax_attention::token::{Key, Token};
use pinax_kernel::date::{Date, in_words};
use pinax_kernel::relpath::RelPath;
use pinax_meetings::cycles::{Cycle, due_of, review_id};
use pinax_meetings::evidence::{Subject, subject_key};
use pinax_meetings::meet::title;
use pinax_meetings::perf::{finished, is_review, window};
use pinax_meetings::state::{SeriesState, is_active, is_series, meeting_id, meeting_of};
use pinax_pages::page::Page;
use pinax_pages::query::{Listed, dated_milestones, is_finished};
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::Kind;
use pinax_tasks::task::{Task, whole_reference};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use strum::VariantArray;

use crate::change::{Changeable, Is, Settles, settled_as};
use crate::day::{DayDoc, ItemJson, LimitJson};
use crate::links::PageRef;
use crate::reports::ReportsTold;
use crate::task_text::{came_from, task_path};
use crate::words::capital;
use crate::words::{counted, dated, days_to, listed_in_words, month};
use crate::work::others::topics;
use crate::work::reviews::{SOON_DAYS, covers, cycle_title, review_title, within_a_week};
use crate::work::{AtRight, PageKind, Presses};

type Node = (RelPath, Page);

const LIST_ROWS: usize = 4;

const DATES: usize = 6;

const MOST_NAMED: usize = 3;

#[derive(Clone, Copy)]
pub struct Around<'a, 'c> {
    pub today: Date,
    pub listed: &'a [Listed],
    pub tasks: &'a [Task],
    pub cycles: &'a [Cycle<'c>],
    pub meetings: bool,
    pub people: &'a BTreeMap<String, String>,
    pub unpicked: &'a [(Reason, ItemJson)],
    pub held_to_a_step: &'a BTreeSet<RelPath>,
    pub reports: Option<&'a ReportsTold>,
}

/// What a row is of, which its icon says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum DayKind {
    Goal,
    Initiative,
    Project,
    Area,
    Person,
    Meeting,
    Organisation,
    Review,
    Page,
    Task,
    Milestone,
}

impl From<PageKind> for DayKind {
    fn from(kind: PageKind) -> DayKind {
        match kind {
            PageKind::Goal => DayKind::Goal,
            PageKind::Initiative => DayKind::Initiative,
            PageKind::Project => DayKind::Project,
            PageKind::Area => DayKind::Area,
            PageKind::Person => DayKind::Person,
            PageKind::Meeting => DayKind::Meeting,
            PageKind::Organisation => DayKind::Organisation,
            PageKind::Review => DayKind::Review,
            PageKind::Event | PageKind::Map | PageKind::Page => DayKind::Page,
        }
    }
}

/// What holds of a row, said before its line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RowFlag {
    pub said: String,
    pub blocked: bool,
}

/// An item as the day's page says it: its title, what holds of it, one line, and one time. `id` tells it from another,
/// `change` is what its menu changes and `settles` the task its button finishes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RowWords {
    pub id: String,
    pub kind: DayKind,
    pub title: String,
    pub path: Option<String>,
    pub flags: Vec<RowFlag>,
    pub line: Option<String>,
    pub at: Option<AtRight>,
    pub change: Option<Changeable>,
    pub settles: Option<Settles>,
}

impl RowWords {
    pub fn reads_as(&self, other: &RowWords) -> bool {
        let read = |row: &RowWords| RowWords { change: None, settles: None, ..row.clone() };
        read(self) == read(other)
    }
}

/// Rows under one name, the first `shown` of them at once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GroupWords {
    pub name: String,
    pub rows: Vec<RowWords>,
    pub shown: usize,
}

/// What has a date, by date, the first `shown` dates at once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CalendarWords {
    pub name: String,
    pub dates: Vec<DateWords>,
    pub shown: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DateWords {
    pub weekday: String,
    pub day: String,
    pub month: String,
    pub entries: Vec<EntryWords>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EntryWords {
    pub id: String,
    pub kind: DayKind,
    pub title: String,
    pub path: Option<String>,
    pub line: String,
}

/// A limit, how much of it is carried, and how much over it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LimitWords {
    pub name: String,
    pub said: String,
    pub over: Option<String>,
    pub count: usize,
    pub max: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CarryWords {
    pub name: String,
    pub limits: Vec<LimitWords>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AboutWords {
    pub name: String,
    pub said: Vec<AboutLine>,
}

/// A line about the store, and whether what it asks for is a sync.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AboutLine {
    pub text: String,
    pub syncs: bool,
}

/// What the sheet says when it has no row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NothingWords {
    pub title: String,
    pub text: Option<String>,
}

/// The day as its page says it, part by part: the sheet's `groups`, the `lists` under it and what stands beside them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PageWords {
    pub reports: Option<ReportsTold>,
    pub date: String,
    pub said: String,
    pub nothing: Option<NothingWords>,
    pub groups: Vec<GroupWords>,
    pub lists: Vec<GroupWords>,
    pub coming: Option<CalendarWords>,
    pub carry: Option<CarryWords>,
    pub about: Option<AboutWords>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Under {
    Late,
    Soon,
    Focus,
    Time,
}

impl Under {
    const ALL: [(Under, &'static str); 4] =
        [(Under::Late, "Late"), (Under::Soon, "Soon"), (Under::Focus, "In focus"), (Under::Time, "If there is time")];
}

struct Held<'d> {
    item: &'d ItemJson,
    sections: Vec<Section>,
    flags: BTreeSet<Flag>,
    quiet_days: Option<i64>,
}

impl Held<'_> {
    fn has(&self, flag: Flag) -> bool {
        self.flags.contains(&flag)
    }

    fn is_in(&self, section: Section) -> bool {
        self.sections.contains(&section)
    }

    fn kind(&self) -> ItemType {
        self.item.kind_of.0
    }
}

struct Teller<'a, 'c> {
    today: Date,
    around: Around<'a, 'c>,
    nodes: Vec<Node>,
    held: BTreeMap<&'a str, Held<'a>>,
}

struct Sheet<'a> {
    under: Under,
    reason: Reason,
    id: &'a str,
}

impl PageWords {
    pub fn of(doc: &DayDoc, tokens: &[Token], around: Around<'_, '_>) -> PageWords {
        let today = around.today;
        let nodes = around.listed.iter().map(|listed| (listed.path.clone(), listed.page.clone())).collect();
        let teller = Teller { today, around, nodes, held: held(doc, around.unpicked) };
        let index = RefIndex::of(&teller.nodes);
        let sheet = teller.sheet(doc);
        let groups = teller.groups(&index, &sheet);
        let in_sheet: BTreeSet<&str> = sheet.iter().map(|(row, _)| row.id).collect();
        let lists = teller.lists(&index, &in_sheet);
        let nothing = doc.pick.is_empty().then(|| NothingWords {
            title: "Nothing needs you today".to_owned(),
            text: (!lists.is_empty())
                .then(|| "What is waiting and what is open is below, if you want to get ahead.".to_owned()),
        });
        let line = |token: &Token| AboutLine { text: source(token), syncs: token.sync.is_some() };
        let sources: Vec<AboutLine> = tokens.iter().filter(|t| is_about_the_store(t.key)).map(line).collect();
        PageWords {
            reports: around.reports.cloned(),
            date: format!("{} {}", today.weekday_name(), teller.date(today)),
            said: teller.said(&sheet),
            nothing,
            groups,
            lists,
            coming: teller.coming(&index, &in_sheet),
            carry: carry(&doc.limits),
            about: (!sources.is_empty()).then(|| AboutWords { name: "About your store".to_owned(), said: sources }),
        }
    }
}

fn held<'d>(doc: &'d DayDoc, unpicked: &'d [(Reason, ItemJson)]) -> BTreeMap<&'d str, Held<'d>> {
    let mut held: BTreeMap<&str, Held<'_>> = BTreeMap::new();
    let sections = Section::VARIANTS.iter().flat_map(|&s| doc.sections.get(s).iter().map(move |item| (Some(s), item)));
    let picks = doc.pick.iter().map(|pick| (None, &pick.item));
    let rest = unpicked.iter().map(|(_, item)| (None, item));
    for (section, item) in sections.chain(picks).chain(rest) {
        let found = held.entry(item.id.as_str()).or_insert_with(|| Held {
            item,
            sections: Vec::new(),
            flags: BTreeSet::new(),
            quiet_days: item.quiet_days,
        });
        found.sections.extend(section);
        found.flags.extend(item.flags.iter().map(|flag| flag.0));
        if section == Some(Section::Quiet) {
            found.quiet_days = item.quiet_days;
        }
    }
    held
}

fn under(reason: Reason, due_soon_in: Option<i64>) -> Under {
    match reason {
        Reason::Overdue | Reason::OwedAlert => Under::Late,
        Reason::MeetingToday | Reason::DueLead => Under::Soon,
        _ if due_soon_in.is_some_and(|days| (0..=SOON_DAYS).contains(&days)) => Under::Soon,
        Reason::Focus => Under::Focus,
        Reason::Owed | Reason::DueSoon | Reason::Quiet => Under::Time,
    }
}

fn is_about_the_store(key: Key) -> bool {
    key.source().is_some() || matches!(key, Key::ManualBehind | Key::PinaxBehind | Key::News)
}

pub(crate) fn source(token: &Token) -> String {
    if let Some(what) = token.detail.strip_suffix(&token.remedy.replace('`', "")) {
        return format!("{what}{}", token.remedy);
    }
    format!("{} — {}", token.detail, token.remedy)
}

fn carry(limits: &[LimitJson]) -> Option<CarryWords> {
    let limits: Vec<LimitWords> = limits
        .iter()
        .map(|limit| {
            let name = match limit.key.0 {
                GroupKey::Focus => "In focus",
                GroupKey::Active => "Active",
                GroupKey::Tracking => "Tracking",
            };
            LimitWords {
                name: name.to_owned(),
                said: format!("{} of {}", limit.count, limit.max),
                over: limit.over.then(|| format!("{} over", limit.count - limit.max)),
                count: limit.count,
                max: limit.max,
            }
        })
        .collect();
    (!limits.is_empty()).then(|| CarryWords { name: "How much you carry".to_owned(), limits })
}

fn late(days: i64) -> AtRight {
    AtRight { said: days_to(days), presses: Presses::Late }
}

impl<'a> Teller<'a, '_> {
    fn date(&self, date: Date) -> String {
        dated(date, Some(self.today.year()))
    }

    fn node(&self, path: &str) -> Option<&Node> {
        self.nodes.iter().find(|(at, _)| at.as_str() == path)
    }

    fn page_title(&self, path: &str) -> String {
        self.node(path).map_or_else(|| path.to_owned(), |(at, page)| title(at, page).to_owned())
    }

    fn person(&self, stem: &str) -> String {
        self.around.people.get(stem).map_or_else(|| stem.to_owned(), Clone::clone)
    }

    fn due_in(&self, id: &str) -> Option<i64> {
        let held = &self.held[id];
        held.item.days_until.or_else(|| Some(self.due(held)?.days_since(self.today)))
    }

    fn sheet(&self, doc: &'a DayDoc) -> Vec<(Sheet<'a>, bool)> {
        let row = |reason: Reason, id: &'a str| {
            let due_soon_in = self.due_in(id).filter(|_| self.held[id].is_in(Section::DueSoon));
            Sheet { under: under(reason, due_soon_in), reason, id }
        };
        let mut sheet: Vec<(Sheet<'a>, bool)> =
            doc.pick.iter().map(|pick| (row(pick.reason.0, &pick.item.id), true)).collect();
        let hidden = self.around.unpicked.iter().filter(|(reason, item)| match reason {
            Reason::Quiet => false,
            Reason::DueSoon => item.days_until.is_some_and(|days| days <= SOON_DAYS),
            _ => true,
        });
        sheet.extend(hidden.map(|(reason, item)| (row(*reason, &item.id), false)));
        sheet
    }

    fn groups(&self, index: &RefIndex<'_>, sheet: &[(Sheet<'a>, bool)]) -> Vec<GroupWords> {
        Under::ALL
            .into_iter()
            .filter_map(|(group, name)| {
                let rows: Vec<(&Sheet<'a>, bool)> =
                    sheet.iter().filter(|(row, _)| row.under == group).map(|(row, picked)| (row, *picked)).collect();
                if rows.is_empty() {
                    return None;
                }
                let shown = rows.iter().filter(|(_, picked)| *picked).count().max(1);
                let rows = rows
                    .iter()
                    .map(|(row, _)| self.row(index, row.id, Some(row.reason), group == Under::Soon))
                    .collect();
                Some(GroupWords { name: name.to_owned(), rows, shown })
            })
            .collect()
    }

    fn lists(&self, index: &RefIndex<'_>, in_sheet: &BTreeSet<&str>) -> Vec<GroupWords> {
        let open: Vec<&Held<'a>> = self
            .held
            .iter()
            .filter(|(id, held)| {
                !in_sheet.contains(*id) && !matches!(held.kind(), ItemType::Meeting | ItemType::Review)
            })
            .map(|(_, held)| held)
            .collect();
        let (mut waiting, mut also): (Vec<&Held<'a>>, Vec<&Held<'a>>) =
            open.into_iter().partition(|held| held.is_in(Section::Blocked) || held.is_in(Section::Waiting));
        waiting.sort_by_key(|held| {
            (!held.is_in(Section::Blocked), -held.item.age_days.unwrap_or(0), held.item.id.clone())
        });
        also.sort_by_cached_key(|held| {
            let quiet = held.has(Flag::OverThreshold);
            let longest = if quiet { -held.quiet_days.unwrap_or(0) } else { 0 };
            let due = if quiet { None } else { self.due(held) };
            let called = self.title(held).to_lowercase();
            (!quiet, longest, due.unwrap_or(Date::MAX), called, held.item.id.clone())
        });
        [("Waiting and blocked", waiting), ("Also open", also)]
            .into_iter()
            .filter(|(_, held)| !held.is_empty())
            .map(|(name, held)| {
                let rows: Vec<RowWords> = held.iter().map(|held| self.row(index, &held.item.id, None, false)).collect();
                GroupWords { name: name.to_owned(), shown: rows.len().min(LIST_ROWS), rows }
            })
            .collect()
    }

    fn task(&self, held: &Held<'_>) -> Option<&Task> {
        let id = &held.item.task.as_ref()?.id;
        self.around.tasks.iter().find(|task| &task.uuid == id)
    }

    fn due(&self, held: &Held<'_>) -> Option<Date> {
        let own = held.item.date.as_deref().and_then(|date| date.parse().ok());
        own.or_else(|| match held.kind() {
            ItemType::Page => due_of(&self.node(held.item.path.as_deref()?)?.1),
            ItemType::Task => self.task(held)?.due,
            ItemType::Milestone | ItemType::Meeting | ItemType::Review => None,
        })
    }

    fn title(&self, held: &Held<'_>) -> String {
        match held.kind() {
            ItemType::Review => match held.item.path.as_deref().and_then(|path| self.node(path)) {
                Some(node) => review_title(node, &RefIndex::of(&self.nodes)),
                None => held.item.title.clone(),
            },
            _ => held.item.title.clone(),
        }
    }

    fn kind(&self, index: &RefIndex<'_>, held: &Held<'_>) -> DayKind {
        match held.kind() {
            ItemType::Task => DayKind::Task,
            ItemType::Milestone => DayKind::Milestone,
            ItemType::Meeting => DayKind::Meeting,
            ItemType::Review => DayKind::Review,
            ItemType::Page => held
                .item
                .path
                .as_deref()
                .and_then(|path| self.node(path))
                .map_or(DayKind::Page, |node| PageKind::of(node, index).into()),
        }
    }

    fn row(&self, index: &RefIndex<'_>, id: &str, reason: Option<Reason>, soon: bool) -> RowWords {
        let held = &self.held[id];
        let flags =
            [(Flag::Blocked, "Blocked"), (Flag::Stalled, "Stalled"), (Flag::Orphaned, "No live work serves it")]
                .into_iter()
                .filter(|(flag, _)| held.has(*flag))
                .map(|(flag, said)| RowFlag { said: said.to_owned(), blocked: flag == Flag::Blocked })
                .collect();
        RowWords {
            id: id.to_owned(),
            kind: self.kind(index, held),
            title: self.title(held),
            path: held.item.task.as_ref().map(|task| task_path(&task.id)).or_else(|| held.item.path.clone()),
            flags,
            line: self.line(index, held),
            at: self.at(held, reason, soon),
            change: self.change(index, held),
            settles: held.item.task.as_ref().map(|task| Settles {
                task: task.id.clone(),
                name: settled_as(held.is_in(Section::Owed), held.is_in(Section::Waiting)).to_owned(),
            }),
        }
    }

    fn change(&self, index: &RefIndex<'_>, held: &Held<'_>) -> Option<Changeable> {
        let path = held.item.path.as_deref().filter(|_| held.kind() == ItemType::Page)?;
        let (path, page) = self.node(path)?;
        let held_to_its_step = self.around.held_to_a_step.contains(path);
        Changeable::of(path, page, index, self.today, Is { quiet: held.has(Flag::OverThreshold), held_to_its_step })
    }

    fn at(&self, held: &Held<'_>, reason: Option<Reason>, soon: bool) -> Option<AtRight> {
        let item = held.item;
        let owed = |said: &str, presses| {
            let days = item.age_days.filter(|&days| days > 0)?;
            Some(AtRight { said: format!("{said} {}", counted(days)), presses })
        };
        let quiet = || {
            let days = held.quiet_days.filter(|&days| days > 0)?;
            Some(AtRight::plain(format!("Quiet for {}", counted(days))))
        };
        match reason {
            Some(Reason::Overdue) => item.days_until.filter(|&days| days < 0).map(late),
            Some(Reason::OwedAlert) => owed("Owed for", Presses::Late),
            Some(Reason::Owed) if !soon => owed("Owed for", Presses::Nothing),
            Some(Reason::MeetingToday) => Some(AtRight { said: "Today".to_owned(), presses: Presses::Soon }),
            Some(Reason::Owed | Reason::DueLead | Reason::DueSoon | Reason::Focus) => {
                self.due(held).map(|due| self.when(due, soon))
            }
            Some(Reason::Quiet) => quiet(),
            None if held.is_in(Section::Waiting) => owed("For", Presses::Nothing),
            None if held.has(Flag::OverThreshold) => quiet(),
            None => self.due(held).map(|due| self.when(due, false)),
        }
    }

    fn when(&self, due: Date, soon: bool) -> AtRight {
        let days = due.days_since(self.today);
        let presses = if soon { Presses::Soon } else { Presses::Nothing };
        within_a_week(days).unwrap_or_else(|| AtRight { said: format!("Due {}", self.date(due)), presses })
    }

    fn line(&self, index: &RefIndex<'_>, held: &Held<'_>) -> Option<String> {
        let item = held.item;
        let node = item.path.as_deref().and_then(|path| self.node(path));
        match held.kind() {
            ItemType::Task => self.task_line(index, held),
            ItemType::Meeting => {
                let planned = node.and_then(|node| meeting_of(node, index));
                Some(planned.map_or_else(|| "Nothing to talk about yet".to_owned(), |(meeting, _)| topics(&meeting)))
            }
            ItemType::Milestone => Some(format!("A milestone of {}", self.page_title(item.path.as_deref()?))),
            ItemType::Review => node.and_then(|node| {
                let due = due_of(&node.1)?;
                let window = window(node, &self.nodes, index, &subject_key(&node.1, index), due);
                Some(covers(&window, |date| self.date(date)))
            }),
            ItemType::Page => item.next.as_ref().map(|next| format!("Next: {next}")),
        }
    }

    fn task_line(&self, index: &RefIndex<'_>, held: &Held<'_>) -> Option<String> {
        let item = held.item;
        let way = if held.is_in(Section::Owed) { Some("To") } else { held.is_in(Section::Waiting).then_some("From") };
        let names: Vec<String> = item.people.iter().map(|stem| self.person(stem)).collect();
        let whom = way.filter(|_| !names.is_empty()).map(|way| format!("{way} {}", listed_in_words(&names)));
        let context = item.context.as_ref();
        let place = context.and_then(|context| {
            context.project.as_ref().map(|project| format!("for {}", project.title)).or_else(|| {
                let mention = context.sources.iter().find(|source| source.date.is_some())?;
                Some(format!("from {}", self.mentioned(index, &mention.page, mention.date.as_deref()?)))
            })
        });
        match (whom, place) {
            (Some(whom), Some(place)) => Some(format!("{whom}, {place}")),
            (Some(whom), None) => Some(whom),
            (None, Some(place)) => Some(capital(&place)),
            (None, None) => None,
        }
    }

    fn mentioned(&self, index: &RefIndex<'_>, page: &PageRef, date: &str) -> String {
        let node = self.node(&page.path);
        node.map_or_else(|| page.title.clone(), |node| came_from(node, date.parse().ok(), index, self.today))
    }

    fn said(&self, sheet: &[(Sheet<'a>, bool)]) -> String {
        let held = |group: Under| sheet.iter().filter(move |(row, _)| row.under == group).map(|(row, _)| row);
        let late = held(Under::Late).filter(|row| row.reason == Reason::Overdue).count();
        let owed = held(Under::Late).filter(|row| row.reason == Reason::OwedAlert).count();
        let (meetings, due): (Vec<&Sheet<'a>>, Vec<&Sheet<'a>>) =
            held(Under::Soon).partition(|row| row.reason == Reason::MeetingToday);
        let mut parts: Vec<String> = Vec::new();
        let within = due.iter().all(|row| self.due_in(row.id).is_some_and(|days| days <= SOON_DAYS));
        let (is_due, are_due) =
            if within { ("is due within a week", "are due within a week") } else { ("is due soon", "are due soon") };
        for (n, one, many) in [
            (late, "is late", "are late"),
            (owed, "has been owed too long", "have been owed too long"),
            (due.len(), is_due, are_due),
        ] {
            if n == 0 {
                continue;
            }
            let thing = match (parts.is_empty(), n) {
                (false, _) => "",
                (true, 1) => " thing",
                (true, _) => " things",
            };
            parts.push(format!("{}{thing} {}", in_words(n), if n == 1 { one } else { many }));
        }
        let mut met: Vec<&str> = Vec::new();
        let mut without: Vec<String> = Vec::new();
        for row in meetings {
            let item = self.held[row.id].item;
            if item.people.is_empty() {
                without.push(item.title.clone());
            }
            for stem in &item.people {
                if !met.contains(&stem.as_str()) {
                    met.push(stem);
                }
            }
        }
        let names: Vec<String> = met.into_iter().map(|stem| self.person(stem)).collect();
        let first = |name: &str| name.split_whitespace().next().unwrap_or(name).to_owned();
        let mut whom: Vec<String> = names
            .iter()
            .map(|name| {
                let shared = names.iter().filter(|other| first(other) == first(name)).count() > 1;
                if shared { name.clone() } else { first(name) }
            })
            .collect();
        whom.extend(without);
        if whom.len() > MOST_NAMED {
            parts.push(format!("you meet {} people today", in_words(whom.len())));
        } else if !whom.is_empty() {
            parts.push(format!("you meet {} today", listed_in_words(&whom)));
        }
        if parts.is_empty() {
            return "Nothing is late, owed or due soon.".to_owned();
        }
        format!("{}.", capital(&listed_in_words(&parts)))
    }

    fn coming(&self, index: &RefIndex<'_>, in_sheet: &BTreeSet<&str>) -> Option<CalendarWords> {
        let mut entries: Vec<(Date, EntryWords)> = self.work_due(index);
        if self.around.meetings {
            entries.extend(self.meetings_coming(index));
            entries.extend(self.reviews_coming(index));
        }
        entries.retain(|(date, entry)| *date >= self.today && !in_sheet.contains(entry.id.as_str()));
        entries.sort_by_cached_key(|(date, entry)| (*date, entry.title.to_lowercase(), entry.id.clone()));
        let mut dates: Vec<DateWords> = Vec::new();
        let mut last = None;
        for (date, entry) in entries {
            if last != Some(date) {
                last = Some(date);
                dates.push(DateWords {
                    weekday: date.weekday_name().chars().take(3).collect(),
                    day: date.day().to_string(),
                    month: month(date).chars().take(3).collect(),
                    entries: Vec::new(),
                });
            }
            if let Some(date) = dates.last_mut() {
                date.entries.push(entry);
            }
        }
        (!dates.is_empty()).then(|| CalendarWords {
            name: "Coming up".to_owned(),
            shown: dates.len().min(DATES),
            dates,
        })
    }

    fn work_due(&self, index: &RefIndex<'_>) -> Vec<(Date, EntryWords)> {
        let mut due = Vec::new();
        let entry = |id: String, kind: DayKind, title: &str, path: Option<&str>, line: &str| EntryWords {
            id,
            kind,
            title: title.to_owned(),
            path: path.map(str::to_owned),
            line: line.to_owned(),
        };
        for (listed, node) in self.around.listed.iter().zip(&self.nodes) {
            let page = &listed.page;
            if is_finished(page) || is_review(page) || is_series(page) || meeting_of(node, index).is_some() {
                continue;
            }
            let (path, called) = (listed.path.as_str(), title(&listed.path, page));
            let kind = DayKind::from(PageKind::of(node, index));
            if let Some(date) = due_of(page) {
                let line = if page.text("kind") == Some(Kind::Goal.name()) { "Goal" } else { "Due" };
                due.push((date, entry(path.to_owned(), kind, called, Some(path), line)));
            }
            for (date, text) in dated_milestones(listed) {
                let id = milestone_id(&listed.path, date, text);
                due.push((date, entry(id, DayKind::Milestone, text, Some(path), "Milestone")));
            }
        }
        for task in self.around.tasks {
            if let Some(date) = task.due {
                let id = whole_reference(&task.uuid);
                due.push((date, entry(id, DayKind::Task, &task.summary, Some(&task_path(&task.uuid)), "Task")));
            }
        }
        due
    }

    fn meetings_coming(&self, index: &RefIndex<'_>) -> Vec<(Date, EntryWords)> {
        let mut found: BTreeMap<(&RelPath, Date), &str> = BTreeMap::new();
        for node in &self.nodes {
            if let Some((meeting, series)) = meeting_of(node, index).filter(|(meeting, _)| meeting.planned()) {
                found.insert((&series.0, meeting.date), meeting.path.as_str());
            }
        }
        for node in self.nodes.iter().filter(|(_, page)| is_series(page) && is_active(page)) {
            if let Some(next) = SeriesState::of(node, &self.nodes, index).next {
                found.entry((&node.0, next)).or_insert(node.0.as_str());
            }
        }
        found
            .into_iter()
            .map(|((series, date), path)| {
                let page = self.node(series.as_str()).map(|(_, page)| page);
                let cadence = page.and_then(|page| page.text("cadence")?.parse().ok());
                let line = cadence.map_or_else(
                    || "Meeting".to_owned(),
                    |cadence: pinax_kernel::date::Cadence| capital(&cadence.worded()),
                );
                let entry = EntryWords {
                    id: meeting_id(series, date),
                    kind: DayKind::Meeting,
                    title: self.page_title(series.as_str()),
                    path: Some(path.to_owned()),
                    line,
                };
                (date, entry)
            })
            .collect()
    }

    fn reviews_coming(&self, index: &RefIndex<'_>) -> Vec<(Date, EntryWords)> {
        let review = |id: String, called: String, path: Option<String>, line: &str| EntryWords {
            id,
            kind: DayKind::Review,
            title: called,
            path,
            line: line.to_owned(),
        };
        let mut found = Vec::new();
        for node in &self.nodes {
            let (path, page) = node;
            let Some(due) = due_of(page).filter(|_| is_review(page) && !finished(page)) else { continue };
            let at = path.to_string();
            let called = review_title(node, index);
            found.push((due, review(at.clone(), called, Some(at), "Performance review")));
        }
        for cycle in self.around.cycles.iter().filter(|cycle| !cycle.covered) {
            let subject = match &cycle.subject {
                Subject::Person(subject) => subject.as_str(),
                Subject::Me => "me",
            };
            let path = cycle.person.map(|(path, _)| path.to_string());
            let id = review_id(subject, cycle.date);
            found.push((cycle.date, review(id, cycle_title(cycle), path, "Performance review, no page yet")));
        }
        found
    }
}
