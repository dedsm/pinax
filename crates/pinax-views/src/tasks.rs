use std::collections::BTreeMap;

use pinax_kernel::date::Date;
use pinax_pages::page::stem;
use pinax_promises::context::PageLink;
use pinax_promises::list::{Listed, Placed};
use pinax_promises::task::{Progress, State};
use schemars::JsonSchema;
use serde::Serialize;

use crate::contract::{Contract, SchemaName};
use crate::day::Named;
use crate::head::{Made, StoreHead};
use crate::links::PageRef;

/// A task as pinax.tasks/1 lists it.
#[derive(Serialize, JsonSchema)]
pub struct TaskEntry {
    /// The task's whole permanent id.
    pub id: String,
    pub text: String,
    pub state: Named<Progress>,
    /// The people it is with, when it carries the owed tag.
    pub owed: Vec<PageRef>,
    /// The people it is with, when it carries the waiting tag.
    pub waiting: Vec<PageRef>,
    pub with: Vec<PageRef>,
    pub page: Option<PageRef>,
    pub tags: Vec<String>,
    pub due: Option<String>,
    pub created: Option<String>,
    pub age_days: Option<i64>,
}

/// pinax.tasks/1: the open tasks, oldest first. Every key is always present; consumers ignore unknown keys.
#[derive(Serialize, JsonSchema)]
pub struct TasksDoc {
    pub schema: SchemaName<TasksDoc>,
    pub date: String,
    pub generated_at: String,
    pub store: StoreHead,
    pub tasks: Vec<TaskEntry>,
}

impl Contract for TasksDoc {
    const NAME: &'static str = "pinax.tasks";
    const MAJOR: u32 = 1;
}

/// A task as pinax.task/1 gives it: what pinax.tasks/1 gives of one, and what only a task shown whole has.
#[derive(Serialize, JsonSchema)]
pub struct WholeTask {
    /// The task's whole permanent id.
    pub id: String,
    pub text: String,
    pub state: Named<State>,
    /// The people it is with, when it carries the owed tag.
    pub owed: Vec<PageRef>,
    /// The people it is with, when it carries the waiting tag.
    pub waiting: Vec<PageRef>,
    pub with: Vec<PageRef>,
    pub page: Option<PageRef>,
    pub tags: Vec<String>,
    pub due: Option<String>,
    pub created: Option<String>,
    pub age_days: Option<i64>,
    /// The day it was finished.
    pub done: Option<String>,
    /// What an import brought that a task of Pinax has no place for, by the name it had.
    pub fields: BTreeMap<String, String>,
    pub notes: Option<String>,
}

/// pinax.task/1: one task whole, open or finished. Every key is always present; consumers ignore unknown keys.
#[derive(Serialize, JsonSchema)]
pub struct TaskDoc {
    pub schema: SchemaName<TaskDoc>,
    pub date: String,
    pub generated_at: String,
    pub store: StoreHead,
    pub task: WholeTask,
}

impl Contract for TaskDoc {
    const NAME: &'static str = "pinax.task";
    const MAJOR: u32 = 1;
}

fn page_ref(link: &PageLink) -> PageRef {
    PageRef {
        path: link.path.to_string(),
        stem: stem(link.path.as_str()).to_owned(),
        title: link.title.clone(),
        sensitive: link.sensitive,
    }
}

pub struct TaskList {
    pub listed: Vec<Listed>,
}

fn names(links: &[PageLink]) -> String {
    links.iter().map(|l| l.title.as_str()).collect::<Vec<_>>().join(", ")
}

fn line(placed: &Placed) -> String {
    let task = &placed.task;
    let text = task.summary.replace(['\r', '\n'], " ");
    let mut parts = vec![format!("{}  {text}", task.reference())];
    if !placed.owed.is_empty() {
        parts.push(format!("owed to {}", names(&placed.owed)));
    }
    if !placed.waiting.is_empty() {
        parts.push(format!("waiting on {}", names(&placed.waiting)));
    }
    if placed.owed.is_empty() && placed.waiting.is_empty() && !placed.with.is_empty() {
        parts.push(format!("with {}", names(&placed.with)));
    }
    parts.extend(task.due.map(|due| format!("due {due}")));
    parts.extend(placed.page.iter().map(|p| p.title.clone()));
    parts.join(" · ")
}

impl TaskList {
    pub fn text(&self) -> String {
        if self.listed.is_empty() {
            return "no open tasks\n".to_owned();
        }
        self.listed.iter().map(|l| format!("{}\n", line(&l.placed))).collect()
    }

    pub fn document(&self, made: Made, store: StoreHead, today: Date) -> TasksDoc {
        let entry = |listed: &Listed| {
            let Placed { task, owed, waiting, with, page } = &listed.placed;
            let state = Named(listed.progress);
            TaskEntry {
                id: task.uuid.clone(),
                text: task.summary.clone(),
                state,
                owed: owed.iter().map(page_ref).collect(),
                waiting: waiting.iter().map(page_ref).collect(),
                with: with.iter().map(page_ref).collect(),
                page: page.as_ref().map(page_ref),
                tags: task.tags.clone(),
                due: task.due.map(|d| d.to_string()),
                created: task.created.map(|d| d.to_string()),
                age_days: task.age(today),
            }
        };
        TasksDoc {
            schema: SchemaName::default(),
            date: made.date,
            generated_at: made.generated_at,
            store,
            tasks: self.listed.iter().map(entry).collect(),
        }
    }
}

pub struct TaskShown {
    pub placed: Placed,
}

impl TaskShown {
    pub fn text(&self) -> String {
        let task = &self.placed.task;
        let state: &str = task.state().into();
        let on = task.resolved.map(|done| format!(" {done}")).unwrap_or_default();
        let mut lines = vec![line(&self.placed), format!("{state}{on}")];
        lines.extend(task.created.map(|created| format!("created {created}")));
        lines.extend(task.fields.iter().map(|(name, value)| format!("{name}: {value}")));
        lines.extend(task.notes.iter().map(|notes| format!("\n{notes}")));
        lines.iter().map(|line| format!("{line}\n")).collect()
    }

    pub fn document(&self, made: Made, store: StoreHead, today: Date) -> TaskDoc {
        let Placed { task, owed, waiting, with, page } = &self.placed;
        let date = |date: Option<Date>| date.map(|date| date.to_string());
        TaskDoc {
            schema: SchemaName::default(),
            date: made.date,
            generated_at: made.generated_at,
            store,
            task: WholeTask {
                id: task.uuid.clone(),
                text: task.summary.clone(),
                state: Named(task.state()),
                owed: owed.iter().map(page_ref).collect(),
                waiting: waiting.iter().map(page_ref).collect(),
                with: with.iter().map(page_ref).collect(),
                page: page.as_ref().map(page_ref),
                tags: task.tags.clone(),
                due: date(task.due),
                created: date(task.created),
                age_days: task.age(today),
                done: date(task.resolved),
                fields: task.fields.clone(),
                notes: task.notes.clone(),
            },
        }
    }
}
