use pinax_kernel::date::Date;
use pinax_pages::page::stem;
use pinax_promises::context::PageLink;
use pinax_promises::list::Listed;
use pinax_promises::task::Progress;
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

fn line(listed: &Listed) -> String {
    let task = &listed.task;
    let text = task.summary.replace(['\r', '\n'], " ");
    let mut parts = vec![format!("{}  {text}", task.reference())];
    if !listed.owed.is_empty() {
        parts.push(format!("owed to {}", names(&listed.owed)));
    }
    if !listed.waiting.is_empty() {
        parts.push(format!("waiting on {}", names(&listed.waiting)));
    }
    if listed.owed.is_empty() && listed.waiting.is_empty() && !listed.with.is_empty() {
        parts.push(format!("with {}", names(&listed.with)));
    }
    parts.extend(task.due.map(|due| format!("due {due}")));
    parts.extend(listed.page.iter().map(|p| p.title.clone()));
    parts.join(" · ")
}

impl TaskList {
    pub fn text(&self) -> String {
        if self.listed.is_empty() {
            return "no open tasks\n".to_owned();
        }
        self.listed.iter().map(|l| format!("{}\n", line(l))).collect()
    }

    pub fn document(&self, made: Made, store: StoreHead, today: Date) -> TasksDoc {
        let entry = |listed: &Listed| {
            let task = &listed.task;
            let state = Named(listed.progress);
            TaskEntry {
                id: task.uuid.clone(),
                text: task.summary.clone(),
                state,
                owed: listed.owed.iter().map(page_ref).collect(),
                waiting: listed.waiting.iter().map(page_ref).collect(),
                with: listed.with.iter().map(page_ref).collect(),
                page: listed.page.as_ref().map(page_ref),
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
