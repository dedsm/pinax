//! `pinax perf`'s documents, pinax.perf/1 (`perf <review> --json`) and pinax.reviews/1 (`perf --list`): one computed
//! view each, the Meetings context's, rendered as text and as a document (brain.py 6354–6475 `_perf_collect`'s
//! document, 6542–6546 `cmd_perf`'s `--json`; 10868–10960 `_reviews_doc` and `_reviews_text`). pinax.perf/1 has no
//! head: it names the review and what was gathered. A review's `actions` are always `[]` (D-001). A store the reviews
//! document cannot read has no subject.

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_meetings::meet::title;
use pinax_meetings::perf::{Collected, LineId, NextReview, ReviewRow, SubjectEntry, TaskLine, Window};
use pinax_pages::page::{Page, stem};
use schemars::JsonSchema;
use serde::Serialize;

use crate::contract::{Contract, SchemaName};
use crate::head::{Made, StoreHead};
use crate::links::PageRef;
use crate::meet::Sensitive;

/// A date as the contracts write it, or none.
fn day(date: Option<Date>) -> Option<String> {
    date.map(|d| d.to_string())
}

/// The window a review gathers, as both documents write it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct WindowJson {
    pub from: String,
    pub from_exclusive: bool,
    pub to: String,
}

impl WindowJson {
    fn of(w: &Window) -> WindowJson {
        WindowJson { from: w.from.to_string(), from_exclusive: w.exclusive, to: w.to.to_string() }
    }
}

/// An evidence line in the window.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct EvidenceLine {
    pub date: String,
    pub text: String,
    pub page: Option<String>,
    pub from: Option<String>,
}

/// A work page that started or finished in the window.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct WorkPageJson {
    pub path: String,
    pub title: String,
    pub kind: Option<String>,
    pub status: Option<String>,
    pub started: Option<String>,
    pub finished: Option<String>,
    /// The milestones ticked, and all of them.
    pub milestones: [usize; 2],
}

/// A log entry in the window.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct LogJson {
    pub date: String,
    pub path: String,
    pub text: String,
}

/// A meeting held in the window.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct HeldJson {
    pub date: String,
    pub path: String,
    pub series: String,
}

/// A task as the review lists it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct TaskJson {
    pub uuid: String,
    /// dstask's id as it printed it: a number, other text, or null.
    pub id: serde_json::Value,
    pub summary: String,
    pub since: Option<String>,
    pub resolved: Option<String>,
}

impl TaskJson {
    fn of(t: &TaskLine) -> TaskJson {
        let id = match &t.id {
            LineId::Number(n) => serde_json::json!(n),
            LineId::Text(text) => serde_json::json!(text),
            LineId::Missing => serde_json::Value::Null,
        };
        TaskJson {
            uuid: t.uuid.clone(),
            id,
            summary: t.summary.clone(),
            since: day(t.since),
            resolved: day(t.resolved),
        }
    }
}

/// What dstask says of the subject's promises: how reading it went, and the lists (none when it could not say).
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct PromisesJson {
    pub state: String,
    pub detail: Option<String>,
    pub owed: Vec<TaskJson>,
    pub waiting: Vec<TaskJson>,
    pub kept: Vec<TaskJson>,
    pub late: Vec<TaskJson>,
}

/// pinax.perf/1: what a review's evidence region is assembled from. Every key is always present; consumers ignore
/// unknown keys.
#[derive(Serialize, JsonSchema)]
pub struct PerfDoc {
    pub schema: SchemaName<PerfDoc>,
    pub review: String,
    /// `me`, or the person's stem.
    pub subject: String,
    pub window: WindowJson,
    pub evidence: Vec<EvidenceLine>,
    pub pages: Vec<WorkPageJson>,
    pub log: Vec<LogJson>,
    pub meetings: Vec<HeldJson>,
    pub tasks: PromisesJson,
}

impl Contract for PerfDoc {
    const NAME: &'static str = "pinax.perf";
    const MAJOR: u32 = 1;
}

/// `pinax perf <review>`: what was gathered, as the region and as a document.
pub struct PerfView<'a> {
    pub collected: Collected<'a>,
}

impl PerfView<'_> {
    /// The region's lines between its markers, as `pinax perf` prints them.
    pub fn text(&self) -> String {
        self.collected.text()
    }

    /// The document.
    pub fn document(&self) -> PerfDoc {
        let c = &self.collected;
        let t = &c.tasks;
        let list = |lines: &[TaskLine]| lines.iter().map(TaskJson::of).collect();
        PerfDoc {
            schema: SchemaName::default(),
            review: c.review.to_string(),
            subject: c.subject.clone(),
            window: WindowJson::of(&c.window),
            evidence: c
                .evidence
                .iter()
                .map(|e| EvidenceLine {
                    date: e.date.to_string(),
                    text: e.text.clone(),
                    page: e.page.clone(),
                    from: e.from.clone(),
                })
                .collect(),
            pages: c
                .pages
                .iter()
                .map(|p| WorkPageJson {
                    path: p.path.to_string(),
                    title: p.title.clone(),
                    kind: p.kind.clone(),
                    status: p.status.clone(),
                    started: p.started.clone(),
                    finished: p.finished.clone(),
                    milestones: [p.milestones.0, p.milestones.1],
                })
                .collect(),
            log: c
                .log
                .iter()
                .map(|e| LogJson { date: e.date.to_string(), path: e.path.clone(), text: e.text.clone() })
                .collect(),
            meetings: c
                .meetings
                .iter()
                .map(|m| HeldJson { date: m.date.to_string(), path: m.path.clone(), series: m.series.clone() })
                .collect(),
            tasks: PromisesJson {
                state: t.state.name().to_owned(),
                detail: t.detail.clone(),
                owed: list(&t.owed),
                waiting: list(&t.waiting),
                kept: list(&t.kept),
                late: list(&t.late),
            },
        }
    }
}

// ------------------------------------------------------------------ pinax.reviews/1

/// A review of a subject.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct ReviewJson {
    #[serde(flatten)]
    pub page: PageRef,
    pub due: Option<String>,
    pub days_until: Option<i64>,
    pub status: Option<String>,
}

/// A subject's first open review, its window and the evidence lines in it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct NextJson {
    #[serde(flatten)]
    pub review: ReviewJson,
    pub window: WindowJson,
    pub in_window: usize,
}

/// A subject's evidence.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct EvidenceJson {
    pub page: PageRef,
    pub count: usize,
    pub latest: Option<LatestJson>,
}

/// The first of a subject's evidence lines.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct LatestJson {
    pub date: String,
    pub text: String,
}

/// A subject's declared cycle.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct CycleJson {
    pub next_date: String,
    pub missing: bool,
}

/// One subject of pinax.reviews/1. `actions` is always `[]`.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct SubjectJson {
    /// The person; null for you.
    pub subject: Option<PageRef>,
    pub title: String,
    pub evidence: Option<EvidenceJson>,
    pub reviews: Vec<ReviewJson>,
    pub next: Option<NextJson>,
    pub cycle: Option<CycleJson>,
    pub actions: Vec<crate::day::Never>,
}

/// pinax.reviews/1: every subject's reviews, evidence and cycle. Every key is always present; consumers ignore unknown
/// keys.
#[derive(Serialize, JsonSchema)]
pub struct ReviewsDoc {
    pub schema: SchemaName<ReviewsDoc>,
    pub date: String,
    pub generated_at: String,
    pub store: StoreHead,
    pub subjects: Vec<SubjectJson>,
}

impl Contract for ReviewsDoc {
    const NAME: &'static str = "pinax.reviews";
    const MAJOR: u32 = 1;
}

/// `perf --list`: every subject, as text and as a document.
pub struct ReviewsList<'a> {
    pub subjects: Vec<SubjectEntry<'a>>,
}

/// The page `node` as the contracts name it.
fn page_ref((path, page): &(RelPath, Page), sensitive: Sensitive<'_>) -> PageRef {
    PageRef {
        path: path.to_string(),
        stem: stem(path.as_str()).to_owned(),
        title: title(path, page).to_owned(),
        sensitive: sensitive(path),
    }
}

fn review_json(row: &ReviewRow<'_>, sensitive: Sensitive<'_>) -> ReviewJson {
    ReviewJson {
        page: page_ref(row.node, sensitive),
        due: day(row.due),
        days_until: row.days_until,
        status: row.node.1.text("status").map(str::to_owned),
    }
}

fn next_json(next: &NextReview<'_>, sensitive: Sensitive<'_>) -> NextJson {
    NextJson {
        review: review_json(&next.row, sensitive),
        window: WindowJson::of(&next.window),
        in_window: next.in_window,
    }
}

impl ReviewsList<'_> {
    /// `<title>: next review <due> (<n> evidence in its window)`, or `<title>: no open review`, per subject; `(no
    /// reviews)` for none.
    pub fn text(&self) -> String {
        if self.subjects.is_empty() {
            return "(no reviews)\n".to_owned();
        }
        self.subjects
            .iter()
            .map(|s| match &s.next {
                Some(n) => format!(
                    "{}: next review {} ({} evidence in its window)\n",
                    s.title(),
                    n.row.due.map(|d| d.to_string()).unwrap_or_default(),
                    n.in_window
                ),
                None => format!("{}: no open review\n", s.title()),
            })
            .collect()
    }

    /// The document, made as `made` says, of the store `store` says; `view` none for a store it cannot read.
    pub fn document(view: Option<&Self>, made: Made, store: StoreHead, sensitive: Sensitive<'_>) -> ReviewsDoc {
        let subjects = view
            .map(|v| {
                v.subjects
                    .iter()
                    .map(|s| SubjectJson {
                        subject: s.person.map(|p| page_ref(p, sensitive)),
                        title: s.title(),
                        evidence: s.evidence.as_ref().map(|e| EvidenceJson {
                            page: page_ref(e.page, sensitive),
                            count: e.count,
                            latest: e.latest.as_ref().map(|(d, t)| LatestJson { date: d.to_string(), text: t.clone() }),
                        }),
                        reviews: s.reviews.iter().map(|r| review_json(r, sensitive)).collect(),
                        next: s.next.as_ref().map(|n| next_json(n, sensitive)),
                        cycle: s.cycle.map(|(date, missing)| CycleJson { next_date: date.to_string(), missing }),
                        actions: Vec::new(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        ReviewsDoc { schema: SchemaName::default(), date: made.date, generated_at: made.generated_at, store, subjects }
    }
}
