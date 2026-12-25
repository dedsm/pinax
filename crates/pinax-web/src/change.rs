use std::collections::BTreeMap;

use data_encoding::BASE64URL_NOPAD;
use pinax_views::change::Wanted;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ports::Secrets;

/// A change the browser asks for: a page of work, and one fact of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangeAsked {
    pub path: String,
    pub change: Wanted,
}

/// A task the browser asks to finish, by its permanent id.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum TaskAsked {
    Done(String),
}

/// A change the browser asks to take back, by the `undo` it was answered with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UndoAsked {
    pub undo: String,
}

/// What a change or its undoing is answered with: nothing when the page says it already, what was made, or what stopped
/// it, `unsure` when it may have been done all the same. `undo` is what takes it back, while it can be, `path` the page
/// changed, if one was, and `at` when the store changed by it, as its changes are told.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Answered {
    Already,
    Made { said: String, path: Option<String>, at: u64, undo: Option<String> },
    Stopped { said: String, undo: Option<String>, unsure: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Written {
    Already,
    Made { said: String, path: Option<String>, undo: Option<String> },
    Stopped { said: String, undo: Option<String>, unsure: bool },
}

pub type Undo<'a> = Box<dyn Fn() -> Undone + 'a>;

pub enum Outcome<'a> {
    Already,
    Made { said: String, undo: Option<Undo<'a>> },
    Stopped(String),
    Unsure(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Undone {
    Made(String),
    Stopped(String),
    Unsure(String),
    ChangedSince(String),
}

struct Made<'a> {
    path: Option<String>,
    undo: Undo<'a>,
}

#[derive(Default)]
pub struct Undos<'a>(BTreeMap<String, Made<'a>>);

const SPENT: &str = "This change was undone already, or another run of `pinax web` made it.";

fn stopped(said: String, undo: Option<String>) -> Written {
    Written::Stopped { said, undo, unsure: false }
}

impl<'a> Undos<'a> {
    pub(crate) fn made(
        &mut self,
        path: Option<&str>,
        secrets: &dyn Secrets,
        change: impl FnOnce() -> Option<Outcome<'a>>,
    ) -> Option<Written> {
        let id = match secrets.unguessable() {
            Ok(bytes) => BASE64URL_NOPAD.encode(&bytes),
            Err(said) => return Some(stopped(said, None)),
        };
        Some(match change()? {
            Outcome::Already => Written::Already,
            Outcome::Stopped(said) => stopped(said, None),
            Outcome::Unsure(said) => Written::Stopped { said, undo: None, unsure: true },
            Outcome::Made { said, undo } => {
                let path = path.map(str::to_owned);
                let undo = undo.map(|undo| {
                    self.0.insert(id.clone(), Made { path: path.clone(), undo });
                    id
                });
                Written::Made { said, path, undo }
            }
        })
    }

    pub(crate) fn undone(&mut self, id: &str) -> Written {
        let Some(made) = self.0.get(id) else { return stopped(SPENT.to_owned(), None) };
        let answered = match (made.undo)() {
            Undone::Stopped(said) => return stopped(said, Some(id.to_owned())),
            Undone::Unsure(said) => return Written::Stopped { said, undo: Some(id.to_owned()), unsure: true },
            Undone::Made(said) => Written::Made { said, path: made.path.clone(), undo: None },
            Undone::ChangedSince(said) => stopped(said, None),
        };
        self.0.remove(id);
        answered
    }
}

impl Answered {
    pub(crate) fn of(written: Written, at: u64) -> Answered {
        match written {
            Written::Already => Answered::Already,
            Written::Made { said, path, undo } => Answered::Made { said, path, at, undo },
            Written::Stopped { said, undo, unsure } => Answered::Stopped { said, undo, unsure },
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::ports::CountedSecrets;

    #[test]
    fn a_change_is_undone_once_and_again_only_while_what_stopped_it_may_pass() {
        let ends = RefCell::new(vec![
            Undone::Made("undone".to_owned()),
            Undone::Stopped("held".to_owned()),
            Undone::ChangedSince("since".to_owned()),
        ]);
        let secrets = CountedSecrets::default();
        let mut undos = Undos::default();
        let mut made = || {
            let next = || ends.borrow_mut().pop().expect("an end");
            let change = || Some(Outcome::Made { said: "made".to_owned(), undo: Some(Box::new(next)) });
            match undos.made(Some("a.md"), &secrets, change) {
                Some(Written::Made { undo: Some(id), path, .. }) if path.as_deref() == Some("a.md") => id,
                other => panic!("made, not {other:?}"),
            }
        };
        let (first, second) = (made(), made());
        assert_ne!(first, second);
        let stopped = |said: &str, undo: Option<&String>| stopped(said.to_owned(), undo.cloned());
        assert_eq!(undos.undone(&first), stopped("since", None));
        assert_eq!(undos.undone(&first), stopped(SPENT, None));
        assert_eq!(undos.undone(&second), stopped("held", Some(&second)));
        assert!(matches!(undos.undone(&second), Written::Made { undo: None, .. }));
        assert_eq!(undos.undone(&second), stopped(SPENT, None));
        assert_eq!(undos.undone("none"), stopped(SPENT, None));
    }

    #[test]
    fn a_change_of_no_page_and_one_already_so_leave_nothing_to_undo() {
        let mut undos = Undos::default();
        let secrets = CountedSecrets::default();
        assert_eq!(undos.made(Some("a.md"), &secrets, || None), None);
        assert_eq!(undos.made(Some("a.md"), &secrets, || Some(Outcome::Already)), Some(Written::Already));
        let no_way_back = || Some(Outcome::Made { said: "made".to_owned(), undo: None });
        let made = undos.made(None, &secrets, no_way_back);
        assert_eq!(made, Some(Written::Made { said: "made".to_owned(), path: None, undo: None }));
        assert!(undos.0.is_empty());
    }
}
