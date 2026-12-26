use pinax_pages::page::Page;
use pinax_pages::schema::ShapeTag;

use crate::change::{Keeper, TaskError};
use crate::edit::Modification;
use crate::people::{carries, own_tag};
use crate::task::Task;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Retag {
    old: String,
    new: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Retagged {
    pub out: Option<String>,
    pub err: Option<String>,
}

impl Retag {
    pub fn of(page: &Page, old: &str, new: &str) -> Option<Retag> {
        let shaped = ShapeTag::Person.on(page) || ShapeTag::Series.on(page);
        let (old, new) = (old.to_lowercase(), new.to_lowercase());
        (old != new && shaped && own_tag(page).is_none()).then_some(Retag { old, new })
    }

    pub fn run(&self, keeper: Keeper<'_>) -> Retagged {
        let tagged = match keeper.open() {
            Ok(open) => self.tagged(open),
            Err(TaskError::Unread(why)) => {
                return Retagged {
                    out: None,
                    err: Some(self.unfinished(&format!("tasks tagged +{} could not be read ({why})", self.old))),
                };
            }
            Err(_) => return Retagged::default(),
        };
        if tagged.is_empty() {
            return Retagged::default();
        }
        let modification =
            Modification { tags: vec![self.new.clone()], untags: vec![self.old.clone()], ..Modification::default() };
        let n = tagged.len();
        match keeper.change_each(&tagged, &modification) {
            Ok(()) => Retagged { out: Some(format!("{n} task(s) now tagged +{}", self.new)), err: None },
            Err(why) => Retagged {
                out: None,
                err: Some(self.unfinished(&format!("{n} task(s) still tagged +{} ({why})", self.old))),
            },
        }
    }

    fn tagged(&self, open: Vec<Task>) -> Vec<Task> {
        open.into_iter().filter(|task| carries(&task.tags, &self.old)).collect()
    }

    fn unfinished(&self, what: &str) -> String {
        let Retag { old, new } = self;
        format!(
            "note: {what} — `pinax task list --tag {old}` names them; for each, `pinax task set <id> --untag {old} \
             --tag {new}`"
        )
    }
}
