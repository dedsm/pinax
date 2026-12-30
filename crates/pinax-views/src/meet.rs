use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_meetings::meet::work::{By, Done};
use pinax_meetings::meet::{Entry, Prep, Promised, newest_first, title};
use pinax_meetings::state::{SeriesState, with_how_many};
use pinax_pages::page::{Page, reference};
use schemars::JsonSchema;
use serde::Serialize;

use crate::changed::moved::{Moved, PageMoved, SinceMet, ThatDay};
use crate::changed::{Apart, Reads};
use crate::contract::{Contract, SchemaName};
use crate::head::{Made, StoreHead};
use crate::links::PageRef;
use crate::words::on_a_line;

pub type Sensitive<'a> = &'a dyn Fn(&RelPath) -> bool;

fn page_ref(path: &RelPath, page: &Page, sensitive: Sensitive<'_>) -> PageRef {
    PageRef {
        path: path.to_string(),
        stem: pinax_pages::page::stem(path.as_str()).to_owned(),
        title: title(path, page).to_owned(),
        sensitive: sensitive(path),
    }
}

fn day(date: Option<Date>) -> Option<String> {
    date.map(|d| d.to_string())
}

fn when(days: i64) -> String {
    match days {
        0 => "today".to_owned(),
        d if d > 0 => format!("in {d}d"),
        d => format!("{}d ago", -d),
    }
}

fn standing(st: &SeriesState<'_>, overdue: bool) -> String {
    let dash = |d: Option<Date>| d.map_or_else(|| "—".to_owned(), |d| d.to_string());
    format!("last {} · next {}{}", dash(st.last), dash(st.next), if overdue { " · overdue" } else { "" })
}

/// A series where it stands, as pinax.series/2 and pinax.prep/4 list it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct SeriesJson {
    pub path: String,
    pub stem: String,
    pub title: String,
    pub sensitive: bool,
    pub status: Option<String>,
    /// The people it is with.
    pub with: Vec<PageRef>,
    pub one_to_one: bool,
    pub cadence: Option<String>,
    /// `every <cadence>`.
    pub cadence_label: Option<String>,
    pub last: Option<String>,
    pub next: Option<String>,
    pub days_until: Option<i64>,
    /// `today`, `in Nd` or `Nd ago`.
    pub next_label: Option<String>,
    pub overdue: bool,
    /// Its planned meeting on its next date.
    pub planned: Option<PageRef>,
    /// How many topics are still open.
    pub open_topics: usize,
    /// How many tasks I owe the series' people, and how many they owe me.
    pub owe: usize,
    pub owed: usize,
    /// How reading the tasks went, as Tasks' task read names it.
    pub tasks_state: String,
}

impl SeriesJson {
    fn of(entry: &Entry<'_>, today: Date, sensitive: Sensitive<'_>) -> SeriesJson {
        let st = &entry.state;
        let me = page_ref(st.path, st.page, sensitive);
        let cadence = st.page.text("cadence").filter(|c| !c.is_empty()).map(str::to_owned);
        let days = st.next.map(|n| n.days_since(today));
        SeriesJson {
            path: me.path,
            stem: me.stem,
            title: me.title,
            sensitive: me.sensitive,
            status: st.page.text("status").map(str::to_owned),
            with: st.people.iter().map(|(p, page)| page_ref(p, page, sensitive)).collect(),
            one_to_one: with_how_many(st.page) == 1,
            cadence_label: cadence.as_ref().map(|c| format!("every {c}")),
            cadence,
            last: day(st.last),
            next: day(st.next),
            days_until: days,
            next_label: days.map(when),
            overdue: entry.overdue,
            planned: entry.planned.map(|(p, page)| page_ref(p, page, sensitive)),
            open_topics: entry.open_topics.len(),
            owe: entry.owe.len(),
            owed: entry.owed.len(),
            tasks_state: entry.tasks_state.to_owned(),
        }
    }
}

/// pinax.series/2: every series where it stands. Every key is always present; consumers ignore unknown keys.
#[derive(Serialize, JsonSchema)]
pub struct SeriesDoc {
    pub schema: SchemaName<SeriesDoc>,
    pub date: String,
    pub generated_at: String,
    pub store: StoreHead,
    pub series: Vec<SeriesJson>,
}

impl Contract for SeriesDoc {
    const NAME: &'static str = "pinax.series";
    const MAJOR: u32 = 2;
}

pub struct SeriesList<'a> {
    pub entries: Vec<Entry<'a>>,
}

impl SeriesList<'_> {
    pub fn text(&self) -> String {
        if self.entries.is_empty() {
            return "(no series)\n".to_owned();
        }
        self.entries
            .iter()
            .map(|e| {
                let st = &e.state;
                let stem = pinax_pages::page::stem(st.path.as_str());
                format!("{stem}  {}  {}\n", title(st.path, st.page), standing(st, e.overdue))
            })
            .collect()
    }

    pub fn document(
        view: Option<&Self>,
        made: Made,
        store: StoreHead,
        today: Date,
        sensitive: Sensitive<'_>,
    ) -> SeriesDoc {
        SeriesDoc {
            schema: SchemaName::default(),
            date: made.date,
            generated_at: made.generated_at,
            store,
            series: view
                .map(|v| v.entries.iter().map(|e| SeriesJson::of(e, today, sensitive)).collect())
                .unwrap_or_default(),
        }
    }
}

/// A topic still open, as pinax.prep/4 lists it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct TopicJson {
    /// `<origin>#<hash>`.
    pub id: String,
    /// The date it was first raised.
    pub origin: String,
    pub text: String,
    /// Whether the latest held page already carried it from an earlier one.
    pub carried: bool,
}

/// An open task between those who meet.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct TaskJson {
    /// Its permanent id.
    pub id: String,
    pub summary: String,
    pub tags: Vec<String>,
    pub project: String,
    pub priority: String,
    /// The date it was created.
    pub since: Option<String>,
    pub due: Option<String>,
    /// The people it is with, sorted.
    pub people: Vec<String>,
    /// Whether it is of this meeting or its work; the others are open with the same people.
    pub of_this_meeting: bool,
}

impl TaskJson {
    fn of(task: &Promised, prep: &Prep<'_>) -> TaskJson {
        TaskJson {
            id: task.uuid.clone(),
            summary: task.summary.clone(),
            tags: task.tags.clone(),
            project: task.project.clone(),
            priority: task.priority.clone(),
            since: day(task.since),
            due: day(task.due),
            people: task.people.clone(),
            of_this_meeting: !prep.others.contains(&task.uuid),
        }
    }
}

/// What a page has of new since the last meeting.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(tag = "is", rename_all = "lowercase")]
pub enum NewsJson {
    /// It was made since.
    New,
    /// Its status is another.
    Now { status: String },
    /// A milestone was ticked.
    Reached { milestone: String },
    /// A decision has a later day.
    Decided { date: String, decision: String },
    /// Its next step is another.
    Next { next: String },
}

impl NewsJson {
    fn of(news: &Moved) -> NewsJson {
        match news.clone() {
            Moved::New => NewsJson::New,
            Moved::Now { status, .. } => NewsJson::Now { status },
            Moved::Reached(milestone) => NewsJson::Reached { milestone },
            Moved::Decided(date, decision) => NewsJson::Decided { date: date.to_string(), decision },
            Moved::Next(next) => NewsJson::Next { next },
        }
    }
}

/// A page the meeting is about that has news.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct MovedJson {
    pub path: String,
    pub stem: String,
    pub title: String,
    pub kind: Option<String>,
    pub status: Option<String>,
    pub news: Vec<NewsJson>,
}

/// Whose a finished task was: mine, or one I waited for.
#[derive(Clone, Copy, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ByJson {
    Me,
    Them,
}

/// A task between those who meet, finished since the last meeting.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct DoneJson {
    /// Its permanent id.
    pub id: String,
    pub by: ByJson,
    pub summary: String,
    /// The people it was with, sorted.
    pub people: Vec<String>,
    /// The date it was finished.
    pub date: String,
}

/// What moved since the last meeting held: its date, the pages with news, and the tasks done, the latest first.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct SinceJson {
    pub date: String,
    pub pages: Vec<MovedJson>,
    pub done: Vec<DoneJson>,
}

impl SinceJson {
    fn of(since: &SinceMet<'_>) -> SinceJson {
        let moved = |PageMoved { node: (path, page), news }: &PageMoved<'_>| MovedJson {
            path: path.to_string(),
            stem: pinax_pages::page::stem(path.as_str()).to_owned(),
            title: title(path, page).to_owned(),
            kind: page.text("kind").map(str::to_owned),
            status: page.text("status").map(str::to_owned),
            news: news.iter().map(NewsJson::of).collect(),
        };
        let done = |done: &Done| DoneJson {
            id: done.uuid.clone(),
            by: match done.by {
                By::Me => ByJson::Me,
                By::Them => ByJson::Them,
            },
            summary: done.summary.clone(),
            people: done.people.clone(),
            date: done.on.to_string(),
        };
        SinceJson {
            date: since.on.to_string(),
            pages: since.pages.iter().map(moved).collect(),
            done: since.done.iter().map(done).collect(),
        }
    }
}

/// A series' promises: how reading the tasks went, why it gave nothing, and the tasks each way.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct PromisesJson {
    pub state: String,
    pub detail: Option<String>,
    pub owe: Vec<TaskJson>,
    pub owed: Vec<TaskJson>,
}

/// The decisions of a series' latest held meeting.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct DecisionsJson {
    pub date: String,
    pub path: String,
    pub lines: Vec<String>,
}

/// pinax.prep/4: what to bring to a series' next meeting. Every key is always present; consumers ignore unknown keys.
#[derive(Serialize, JsonSchema)]
pub struct PrepDoc {
    pub schema: SchemaName<PrepDoc>,
    pub date: String,
    pub generated_at: String,
    pub store: StoreHead,
    pub series: Option<SeriesJson>,
    /// Null when no meeting was held.
    pub since: Option<SinceJson>,
    pub topics: Vec<TopicJson>,
    pub promises: PromisesJson,
    pub last_decisions: Option<DecisionsJson>,
    pub notes: Vec<String>,
}

impl Contract for PrepDoc {
    const NAME: &'static str = "pinax.prep";
    const MAJOR: u32 = 4;
}

pub struct PrepView<'a> {
    prep: Prep<'a>,
    since: Option<SinceMet<'a>>,
}

fn told(news: &Moved) -> String {
    match news {
        Moved::New => "    new".to_owned(),
        Moved::Now { status, .. } => format!("    now {status}"),
        Moved::Reached(milestone) => format!("    reached: {milestone}"),
        Moved::Decided(on, decision) => format!("    decided {on}: {decision}"),
        Moved::Next(next) => format!("    next: {next}"),
    }
}

impl SinceMet<'_> {
    fn lines(&self) -> Vec<String> {
        let mut out = vec![format!("Since you last met ({})", self.on)];
        if self.pages.is_empty() && self.done.is_empty() {
            out.push("  nothing new".to_owned());
        }
        for PageMoved { node: (path, page), news } in &self.pages {
            let (page_named, titled) = (reference(path.as_str()), on_a_line(title(path, page)));
            out.push(format!("  [[{page_named}]] {titled} · {}", page.text("status").unwrap_or("—")));
            out.extend(news.iter().map(told));
        }
        if !self.done.is_empty() {
            out.push("  Done between you".to_owned());
        }
        out.extend(self.done.iter().map(|done| {
            let by = match done.by {
                By::Me => "I",
                By::Them => "They",
            };
            format!("    {by}: {} ({})", on_a_line(&done.summary), done.on)
        }));
        out
    }
}

impl<'a> PrepView<'a> {
    pub fn of(
        mut prep: Prep<'a>,
        that_day: &dyn Fn(&RelPath) -> ThatDay,
        apart: &Apart,
        reads: &Reads<'_>,
    ) -> PrepView<'a> {
        let is_told = |line: &str| !apart.is_named(line, reads.files);
        prep.entry.open_topics.retain(|topic| is_told(&topic.text));
        if let Some((_, lines)) = &mut prep.decisions {
            lines.retain(|line| is_told(line));
        }
        let since = prep.since.take().map(|since| SinceMet::of(since, that_day, apart, reads));
        PrepView { prep, since }
    }

    pub fn text(&self, today: Date) -> String {
        let p = &self.prep;
        let st = &p.entry.state;
        let mut out = vec![format!("{} — prep ({today})", title(st.path, st.page)), standing(st, p.entry.overdue)];
        if let Some(since) = &self.since {
            out.push(String::new());
            out.extend(since.lines());
        }
        out.push(String::new());
        out.push(format!("Open topics ({})", p.entry.open_topics.len()));
        if p.entry.open_topics.is_empty() {
            out.push("  (none)".to_owned());
        }
        out.extend(p.entry.open_topics.iter().map(|t| format!("  - ↩ {} — {}", t.id, t.text)));
        out.push(String::new());
        out.push("Promises".to_owned());
        out.extend(p.promises.iter().map(|l| format!("  {l}")));
        if !p.others.is_empty() {
            let others = p.others.len();
            out.push(format!("  {others} more with them, not of this meeting: pinax task list --with <person>"));
        }
        if let Some((meeting, lines)) = &p.decisions {
            out.push(String::new());
            out.push(format!("Last decisions ({})", meeting.date));
            if lines.is_empty() {
                out.push("  (none)".to_owned());
            }
            out.extend(lines.iter().map(|l| format!("  {l}")));
        }
        if !p.notes.is_empty() {
            out.push(String::new());
            out.extend(p.notes.iter().cloned());
        }
        format!("{}\n", out.join("\n"))
    }

    pub fn document(
        view: Option<&Self>,
        made: Made,
        store: StoreHead,
        today: Date,
        sensitive: Sensitive<'_>,
    ) -> PrepDoc {
        let off = PromisesJson { state: "off".to_owned(), detail: None, owe: Vec::new(), owed: Vec::new() };
        let mut doc = PrepDoc {
            schema: SchemaName::default(),
            date: made.date,
            generated_at: made.generated_at,
            store,
            series: None,
            since: None,
            topics: Vec::new(),
            promises: off,
            last_decisions: None,
            notes: Vec::new(),
        };
        let Some(view) = view else { return doc };
        let p = &view.prep;
        doc.series = Some(SeriesJson::of(&p.entry, today, sensitive));
        doc.since = view.since.as_ref().map(SinceJson::of);
        doc.topics = p
            .entry
            .open_topics
            .iter()
            .map(|t| TopicJson {
                origin: t.id.split('#').next().unwrap_or_default().to_owned(),
                id: t.id.clone(),
                text: t.text.clone(),
                carried: t.carried,
            })
            .collect();
        doc.promises = PromisesJson {
            state: p.entry.tasks_state.to_owned(),
            detail: p.detail.clone(),
            owe: p.entry.owe.iter().map(|task| TaskJson::of(task, p)).collect(),
            owed: p.entry.owed.iter().map(|task| TaskJson::of(task, p)).collect(),
        };
        doc.last_decisions = p.decisions.as_ref().map(|(m, lines)| DecisionsJson {
            date: m.date.to_string(),
            path: m.path.to_string(),
            lines: lines.clone(),
        });
        doc.notes = p.notes.clone();
        doc
    }
}

/// A meeting as pinax.meetings/1 lists it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct MeetingJson {
    pub date: String,
    /// `held` or `planned`.
    pub status: String,
    pub path: String,
    pub stem: String,
}

/// pinax.meetings/1: one series' meetings, newest first. Every key is always present; consumers ignore unknown keys.
#[derive(Serialize, JsonSchema)]
pub struct MeetingsDoc {
    pub schema: SchemaName<MeetingsDoc>,
    pub date: String,
    pub generated_at: String,
    pub store: StoreHead,
    pub series: Option<PageRef>,
    pub meetings: Vec<MeetingJson>,
}

impl Contract for MeetingsDoc {
    const NAME: &'static str = "pinax.meetings";
    const MAJOR: u32 = 1;
}

pub struct MeetingList<'a> {
    pub state: SeriesState<'a>,
}

impl MeetingList<'_> {
    pub fn text(&self) -> String {
        newest_first(&self.state)
            .map(|m| format!("{}  {}  {}\n", m.date, if m.held() { "held   " } else { "planned" }, m.path))
            .collect()
    }

    pub fn document(view: Option<&Self>, made: Made, store: StoreHead, sensitive: Sensitive<'_>) -> MeetingsDoc {
        MeetingsDoc {
            schema: SchemaName::default(),
            date: made.date,
            generated_at: made.generated_at,
            store,
            series: view.map(|v| page_ref(v.state.path, v.state.page, sensitive)),
            meetings: view
                .map(|v| {
                    newest_first(&v.state)
                        .map(|m| MeetingJson {
                            date: m.date.to_string(),
                            status: if m.held() { "held" } else { "planned" }.to_owned(),
                            path: m.path.to_string(),
                            stem: pinax_pages::page::stem(m.path.as_str()).to_owned(),
                        })
                        .collect()
                })
                .unwrap_or_default(),
        }
    }
}
