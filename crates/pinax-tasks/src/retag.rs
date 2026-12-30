use pinax_pages::page::Page;
use pinax_pages::schema::ShapeTag;

use crate::change::{Keeper, TaskError};
use crate::edit::Modification;
use crate::people::{carries, own_tag};
use crate::ports::FileEdit;
use crate::task::Task;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Retag {
    old: String,
    new: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Retagging {
    Nothing,
    Unread(String),
    Files(Vec<FileEdit>),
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

    pub fn planned(&self, keeper: Keeper<'_>) -> Retagging {
        let tagged = match keeper.open() {
            Ok(open) => self.tagged(open),
            Err(TaskError::Unread(why)) => {
                let what = format!("tasks tagged +{} could not be read ({why})", self.old);
                return Retagging::Unread(self.unfinished(&what));
            }
            Err(_) => return Retagging::Nothing,
        };
        if tagged.is_empty() {
            return Retagging::Nothing;
        }
        let modification =
            Modification { tags: vec![self.new.clone()], untags: vec![self.old.clone()], ..Modification::default() };
        match keeper.change_each(&tagged, &modification) {
            Ok(files) => Retagging::Files(files),
            Err(why) => Retagging::Unread(self.still(tagged.len(), &why)),
        }
    }

    pub fn said(&self, tasks: usize, kept: Result<(), TaskError>) -> Retagged {
        match kept {
            Ok(()) => Retagged { out: Some(format!("{tasks} task(s) now tagged +{}", self.new)), err: None },
            Err(why) => Retagged { out: None, err: Some(self.still(tasks, &why)) },
        }
    }

    fn still(&self, tasks: usize, why: &TaskError) -> String {
        self.unfinished(&format!("{tasks} task(s) still tagged +{} ({why})", self.old))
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
