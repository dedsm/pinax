use pinax_kernel::date::Date;
use pinax_tasks::task::PermanentId;
use pinax_views::change::FromTo;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A change the browser asks of a task, by its permanent id: finished, opened again, given another date or put under a
/// page; or a new one, added.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum TaskAsked {
    Done(String),
    Reopened(String),
    Due(DueAsked),
    Under(UnderAsked),
    Added(NewTaskAsked),
}

/// The date a task was shown with, and the one it is to have.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DueAsked {
    pub task: String,
    #[serde(deserialize_with = "Option::deserialize")]
    pub was: Option<String>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub to: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UnderAsked {
    pub task: String,
    pub page: String,
}

/// What a new task says, the page it is for and its date, if any.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewTaskAsked {
    pub text: String,
    #[serde(deserialize_with = "Option::deserialize")]
    pub under: Option<String>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub due: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OfATask {
    Finish(PermanentId),
    Reopen(PermanentId),
    Due { task: PermanentId, chosen: FromTo<Option<Date>> },
    Under { task: PermanentId, page: String },
    Add { text: String, under: Option<String>, due: Option<Date> },
}

impl TaskAsked {
    pub(crate) fn read(body: &[u8]) -> Option<OfATask> {
        Some(match serde_json::from_slice(body).ok()? {
            TaskAsked::Done(task) => OfATask::Finish(task.parse().ok()?),
            TaskAsked::Reopened(task) => OfATask::Reopen(task.parse().ok()?),
            TaskAsked::Due(DueAsked { task, was, to }) => {
                OfATask::Due { task: task.parse().ok()?, chosen: FromTo::of(was.as_deref(), to.as_deref())? }
            }
            TaskAsked::Under(UnderAsked { task, page }) => OfATask::Under { task: task.parse().ok()?, page },
            TaskAsked::Added(NewTaskAsked { text, under, due }) => {
                OfATask::Add { text, under, due: due.map(|due| due.parse()).transpose().ok()? }
            }
        })
    }
}
