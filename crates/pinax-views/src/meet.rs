//! `pinax meet`'s reads, as text and as pinax.series/1 (`--series`), pinax.prep/1 (`--prep`) and pinax.meetings/1
//! (`--list`): each one computed view, the Meetings context's, rendered twice (brain.py 10690–10794: `_series_entry`,
//! `_series_list`, `_series_doc`, `_series_text`, `_prep_doc`, `_meetings_doc`; 5592–5641 `_meet_prep`; `cmd_meet`'s
//! `--list`). A series' `actions` are always `[]` (D-001). A store the documents cannot read has no series, no topics,
//! no meetings, and promises that are `off`.

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_meetings::meet::{Entry, Prep, Promised, newest_first, title};
use pinax_meetings::state::SeriesState;
use pinax_pages::page::Page;
use schemars::JsonSchema;
use serde::Serialize;

use crate::contract::{Contract, SchemaName};
use crate::day::Never;
use crate::head::{Made, StoreHead};
use crate::links::PageRef;

/// Which pages are sensitive.
pub type Sensitive<'a> = &'a dyn Fn(&RelPath) -> bool;

/// The page at `path` as the contracts name it.
fn page_ref(path: &RelPath, page: &Page, sensitive: Sensitive<'_>) -> PageRef {
    PageRef {
        path: path.to_string(),
        stem: pinax_pages::page::stem(path.as_str()).to_owned(),
        title: title(path, page).to_owned(),
        sensitive: sensitive(path),
    }
}

/// A date as the contracts write it, or none.
fn day(date: Option<Date>) -> Option<String> {
    date.map(|d| d.to_string())
}

/// When a date falls: `today`, `in Nd`, `Nd ago`.
fn when(days: i64) -> String {
    match days {
        0 => "today".to_owned(),
        d if d > 0 => format!("in {d}d"),
        d => format!("{}d ago", -d),
    }
}

/// `last X · next Y[ · overdue]`.
fn standing(st: &SeriesState<'_>, overdue: bool) -> String {
    let dash = |d: Option<Date>| d.map_or_else(|| "—".to_owned(), |d| d.to_string());
    format!("last {} · next {}{}", dash(st.last), dash(st.next), if overdue { " · overdue" } else { "" })
}

/// A series where it stands, as pinax.series/1 and pinax.prep/1 list it.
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
    /// How reading dstask went, as Promises' task read names it.
    pub tasks_state: String,
    pub actions: Vec<Never>,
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
            one_to_one: st.people.len() == 1,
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
            actions: Vec::new(),
        }
    }
}

/// pinax.series/1: every series where it stands. Every key is always present; consumers ignore unknown keys.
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
    const MAJOR: u32 = 1;
}

/// `--series`: every series, as text and as a document.
pub struct SeriesList<'a> {
    pub entries: Vec<Entry<'a>>,
}

impl SeriesList<'_> {
    /// One line per series: its stem, its title, where it stands; `(no series)` without one.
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

    /// The document, made as `made` says, of the store `store` says.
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

/// A topic still open, as pinax.prep/1 lists it.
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

/// A dstask task as the contracts list it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct TaskJson {
    pub uuid: String,
    /// Its id as dstask printed it: a number, else its text, else null.
    pub id: serde_json::Value,
    pub summary: String,
    pub tags: Vec<String>,
    pub project: String,
    pub priority: String,
    /// The date it was created.
    pub since: Option<String>,
    pub due: Option<String>,
    /// The people it is with, sorted.
    pub people: Vec<String>,
}

impl TaskJson {
    fn of(task: &Promised) -> TaskJson {
        TaskJson {
            uuid: task.uuid.clone(),
            id: match (task.number, &task.text_id) {
                (Some(n), _) => n.into(),
                (None, Some(text)) => text.as_str().into(),
                (None, None) => serde_json::Value::Null,
            },
            summary: task.summary.clone(),
            tags: task.tags.clone(),
            project: task.project.clone(),
            priority: task.priority.clone(),
            since: day(task.since),
            due: day(task.due),
            people: task.people.clone(),
        }
    }
}

/// A series' promises: how reading dstask went, why it gave nothing, and the tasks each way.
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

/// pinax.prep/1: what to bring to a series' next meeting. Every key is always present; consumers ignore unknown keys.
#[derive(Serialize, JsonSchema)]
pub struct PrepDoc {
    pub schema: SchemaName<PrepDoc>,
    pub date: String,
    pub generated_at: String,
    pub store: StoreHead,
    pub series: Option<SeriesJson>,
    pub topics: Vec<TopicJson>,
    pub promises: PromisesJson,
    pub last_decisions: Option<DecisionsJson>,
    pub notes: Vec<String>,
    pub actions: Vec<Never>,
}

impl Contract for PrepDoc {
    const NAME: &'static str = "pinax.prep";
    const MAJOR: u32 = 1;
}

/// `--prep`: one series, as text and as a document.
pub struct PrepView<'a> {
    pub prep: Prep<'a>,
}

impl PrepView<'_> {
    /// The text: where the series stands, its open topics, its promises, the last decisions, the notes.
    pub fn text(&self, today: Date) -> String {
        let p = &self.prep;
        let st = &p.entry.state;
        let mut out = vec![format!("{} — prep ({today})", title(st.path, st.page)), standing(st, p.entry.overdue)];
        out.push(String::new());
        out.push(format!("Open topics ({})", p.entry.open_topics.len()));
        if p.entry.open_topics.is_empty() {
            out.push("  (none)".to_owned());
        }
        out.extend(p.entry.open_topics.iter().map(|t| format!("  - ↩ {} — {}", t.id, t.text)));
        out.push(String::new());
        out.push("Promises".to_owned());
        out.extend(p.promises.iter().map(|l| format!("  {l}")));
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

    /// The document, made as `made` says, of the store `store` says.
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
            topics: Vec::new(),
            promises: off,
            last_decisions: None,
            notes: Vec::new(),
            actions: Vec::new(),
        };
        let Some(view) = view else { return doc };
        let p = &view.prep;
        doc.series = Some(SeriesJson::of(&p.entry, today, sensitive));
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
            owe: p.entry.owe.iter().map(TaskJson::of).collect(),
            owed: p.entry.owed.iter().map(TaskJson::of).collect(),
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

/// `--list`: one series' meetings, as text and as a document.
pub struct MeetingList<'a> {
    pub state: SeriesState<'a>,
}

impl MeetingList<'_> {
    /// One line per meeting, newest first: its date, held or planned, its path.
    pub fn text(&self) -> String {
        newest_first(&self.state)
            .map(|m| format!("{}  {}  {}\n", m.date, if m.held() { "held   " } else { "planned" }, m.path))
            .collect()
    }

    /// The document, made as `made` says, of the store `store` says.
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
