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

/// A change the browser asks to take back, by the `undo` it was answered with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UndoAsked {
    pub undo: String,
}

/// What a change or its undoing is answered with: nothing when the page says it already, what was made, or what stopped
/// it. `undo` is what takes it back, while it can be, and `at` when the store changed by it, as its changes are told.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Answered {
    Already,
    Made { said: String, path: String, at: u64, undo: Option<String> },
    Stopped { said: String, undo: Option<String> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Written {
    Already,
    Made { said: String, path: String, undo: Option<String> },
    Stopped { said: String, undo: Option<String> },
}

pub type Undo<'a> = Box<dyn Fn() -> Undone + 'a>;

pub enum Outcome<'a> {
    Already,
    Made { said: String, undo: Undo<'a> },
    Stopped(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Undone {
    Made(String),
    Stopped(String),
    ChangedSince(String),
}

struct Made<'a> {
    path: String,
    undo: Undo<'a>,
}

#[derive(Default)]
pub struct Undos<'a>(BTreeMap<String, Made<'a>>);

const SPENT: &str = "This change was undone already, or another run of `pinax web` made it.";

impl<'a> Undos<'a> {
    pub(crate) fn made(
        &mut self,
        path: &str,
        secrets: &dyn Secrets,
        change: impl FnOnce() -> Option<Outcome<'a>>,
    ) -> Option<Written> {
        let id = match secrets.unguessable() {
            Ok(bytes) => BASE64URL_NOPAD.encode(&bytes),
            Err(said) => return Some(Written::Stopped { said, undo: None }),
        };
        Some(match change()? {
            Outcome::Already => Written::Already,
            Outcome::Stopped(said) => Written::Stopped { said, undo: None },
            Outcome::Made { said, undo } => {
                let path = path.to_owned();
                self.0.insert(id.clone(), Made { path: path.clone(), undo });
                Written::Made { said, path, undo: Some(id) }
            }
        })
    }

    pub(crate) fn undone(&mut self, id: &str) -> Written {
        let Some(made) = self.0.get(id) else { return Written::Stopped { said: SPENT.to_owned(), undo: None } };
        let answered = match (made.undo)() {
            Undone::Stopped(said) => return Written::Stopped { said, undo: Some(id.to_owned()) },
            Undone::Made(said) => Written::Made { said, path: made.path.clone(), undo: None },
            Undone::ChangedSince(said) => Written::Stopped { said, undo: None },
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
            Written::Stopped { said, undo } => Answered::Stopped { said, undo },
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
            let change = || Some(Outcome::Made { said: "made".to_owned(), undo: Box::new(next) });
            match undos.made("a.md", &secrets, change) {
                Some(Written::Made { undo: Some(id), path, .. }) if path == "a.md" => id,
                other => panic!("made, not {other:?}"),
            }
        };
        let (first, second) = (made(), made());
        assert_ne!(first, second);
        let stopped =
            |said: &str, undo: Option<&String>| Written::Stopped { said: said.to_owned(), undo: undo.cloned() };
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
        assert_eq!(undos.made("a.md", &secrets, || None), None);
        assert_eq!(undos.made("a.md", &secrets, || Some(Outcome::Already)), Some(Written::Already));
        assert!(undos.0.is_empty());
    }
}
