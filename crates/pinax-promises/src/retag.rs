use pinax_pages::page::Page;
use pinax_pages::schema::ShapeTag;

use crate::change::{Keeper, TaskError};
use crate::people::{carries, own_tag};
use crate::ports::{Change, Modification};
use crate::task::{ReadState, Task};

const GIVES_UP_AFTER: u8 = 2;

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
            Err(TaskError::Unreached { state: ReadState::Unavailable, why }) => {
                return Retagged {
                    out: None,
                    err: Some(self.unfinished(&format!("tasks tagged +{} could not be read ({why})", self.old))),
                };
            }
            Err(_) => return Retagged::default(),
        };
        let mut failure = None;
        let mut done = 0;
        let mut in_a_row = 0;
        for task in &tagged {
            match self.put(keeper, task) {
                Ok(()) => {
                    done += 1;
                    in_a_row = 0;
                }
                Err(why) => {
                    failure.get_or_insert(why);
                    in_a_row += 1;
                    if in_a_row == GIVES_UP_AFTER || keeper.open().is_err() {
                        break;
                    }
                }
            }
        }
        let out = (done > 0).then(|| format!("{done} task(s) now tagged +{}", self.new));
        let err = failure.and_then(|why| {
            let left = keeper.open().map_or(tagged.len() - done, |open| self.tagged(open).len());
            (left > 0).then(|| self.unfinished(&format!("{left} task(s) still tagged +{} ({why})", self.old)))
        });
        Retagged { out, err }
    }

    fn tagged(&self, open: Vec<Task>) -> Vec<Task> {
        open.into_iter().filter(|task| carries(&task.tags, &self.old)).collect()
    }

    fn put(&self, keeper: Keeper<'_>, task: &Task) -> Result<(), String> {
        let change = Change::Modify(Modification {
            tags: vec![self.new.clone()],
            untags: vec![self.old.clone()],
            ..Modification::default()
        });
        let changed = keeper.tasks.change(&task.uuid, &change, keeper.settings.timeout_seconds);
        changed.map_err(|error| match TaskError::of(error, task) {
            TaskError::Unreached { why, .. } => why,
            other => other.to_string(),
        })
    }

    fn unfinished(&self, what: &str) -> String {
        let Retag { old, new } = self;
        format!(
            "note: {what} — `pinax task list --tag {old}` names them; for each, `pinax task set <id> --untag {old} \
             --tag {new}`"
        )
    }
}
