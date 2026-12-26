mod asked;
mod task;

pub use asked::{DueAsked, NewTaskAsked, OfATask, TaskAsked, UnderAsked};
use pinax_tasks::task::PermanentId;
use pinax_views::task_text::{TASKS_AT, TasksWords};
use pinax_views::work::ListName;
pub use task::TaskScreen;

use crate::shared::answer::{Request, Status};
use crate::shared::asks::Offer;
use crate::shared::curtain::{Shareable, shareable};
use crate::shared::following::{Drawn, Follows};
use crate::shared::saving::{Of, Outcome};

type DrawsATask<'a, S> = dyn Fn(&PermanentId) -> Option<S> + 'a;

pub struct Asks<'a, S> {
    pub tasks: Box<dyn Fn() -> S + 'a>,
    pub task: Box<DrawsATask<'a, S>>,
    pub change: Box<dyn Fn(&OfATask) -> Outcome<'a> + 'a>,
}

shareable! {
    TasksWords => false,
}

pub(crate) fn is_a_place(path: &str) -> bool {
    path.strip_prefix('/').is_some_and(|under| under.starts_with(TASKS_AT))
}

fn is_all_tasks(request: &Request) -> bool {
    request.given("of").and_then(|of| ListName::named(&of)) == Some(ListName::Tasks)
}

impl<'a, S> Asks<'a, S> {
    pub(crate) fn offers(&self, request: &Request) -> Option<Offer<'_, 'a>>
    where
        S: Follows,
    {
        let answers = match request.path.as_str() {
            "/api/list" if is_all_tasks(request) => {
                Offer::reads(|run, asked| run.shows(asked, || Some((self.tasks)().into())))
            }
            "/api/task" if request.method == "POST" => Offer::takes(|run, asked| {
                let change = TaskAsked::read(&asked.request.body).ok_or(Status::Unreadable)?;
                Ok(run.makes(Of::Private, asked.sight, || (self.change)(&change)))
            }),
            "/api/task" => {
                let id = request.given("id").and_then(|id| id.parse().ok());
                Offer::reads(move |run, asked| run.shows(asked, || id.and_then(|id| (self.task)(&id)).map(Drawn::from)))
            }
            _ => return None,
        };
        Some(answers.private())
    }
}
