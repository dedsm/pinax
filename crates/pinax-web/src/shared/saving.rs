use std::collections::BTreeMap;

use data_encoding::BASE64URL_NOPAD;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::shared::changes::OwnStep;
use crate::shared::curtain::{Shareable, shareable};
use crate::shared::ports::Secrets;

/// A change the browser asks to take back, by the `undo` it was answered with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UndoAsked {
    pub undo: String,
}

/// What a change or its undoing is answered with: nothing when the page says it already, what was made, or what stopped
/// it, with the `notes` the page holds now when that is why, and what another program said of it as `detail`. `undo` is
/// what takes it back, while it can be, `path` the
/// page changed, if one was, and `step` how the store changed by it, or none when another program changed the store in that
/// moment too.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Answered {
    Already,
    Made { said: String, path: Option<String>, step: Option<OwnStep>, undo: Option<String> },
    Stopped { said: String, detail: Option<String>, notes: Option<String>, undo: Option<String> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Written {
    Already,
    Made { said: String, path: Option<String>, undo: Option<String> },
    Stopped { said: String, detail: Option<String>, notes: Option<String>, undo: Option<String> },
    Checked { said: String, undo: Option<String> },
    Gone(String),
}

pub type Undo<'a> = Box<dyn Fn() -> Undone + 'a>;

pub enum Outcome<'a> {
    Already,
    Made { said: String, path: Option<String>, undo: Option<Undo<'a>> },
    Stopped(String),
    Refused(Refusal),
    NotSaved { said: String, detail: String },
    NotesChanged { said: String, now: String },
    Gone(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Undone {
    Made(String),
    Stopped(String),
    Refused(Refusal),
    NotSaved { said: String, detail: String },
    ChangedSince(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Of {
    Page,
    Meeting,
    Private,
}

struct Made<'a> {
    of: Of,
    path: Option<String>,
    undo: Undo<'a>,
}

#[derive(Default)]
pub struct Undos<'a>(BTreeMap<String, Made<'a>>);

const SPENT: &str = "This change was undone already, or another run of `pinax web` made it.";

const NOT_AS_IT_STANDS: &str = "The store cannot take this as it stands. Run `pinax check` to read why.";

fn stopped(said: String, undo: Option<String>) -> Written {
    Written::Stopped { said, detail: None, notes: None, undo }
}

fn refused(refusal: &Refusal, undo: Option<String>) -> Written {
    let said = refusal.message().to_owned();
    if refusal.code() == RefusalCode::GateFailed { Written::Checked { said, undo } } else { stopped(said, undo) }
}

fn not_saved(said: String, detail: String, undo: Option<String>) -> Written {
    Written::Stopped { said, detail: Some(detail), notes: None, undo }
}

impl<'a> Undos<'a> {
    pub(crate) fn made(&mut self, of: Of, secrets: &dyn Secrets, change: impl FnOnce() -> Outcome<'a>) -> Written {
        let id = match secrets.unguessable() {
            Ok(bytes) => BASE64URL_NOPAD.encode(&bytes),
            Err(said) => return stopped(said, None),
        };
        match change() {
            Outcome::Already => Written::Already,
            Outcome::Stopped(said) => stopped(said, None),
            Outcome::Refused(refusal) => refused(&refusal, None),
            Outcome::NotSaved { said, detail } => not_saved(said, detail, None),
            Outcome::NotesChanged { said, now } => {
                Written::Stopped { said, detail: None, notes: Some(now), undo: None }
            }
            Outcome::Gone(said) => Written::Gone(said),
            Outcome::Made { said, path, undo } => {
                let undo = undo.map(|undo| {
                    self.0.insert(id.clone(), Made { of, path: path.clone(), undo });
                    id
                });
                Written::Made { said, path, undo }
            }
        }
    }

    pub(crate) fn of(&self, id: &str) -> Option<(Of, &str)> {
        let made = self.0.get(id)?;
        Some((made.of, made.path.as_deref()?))
    }

    pub(crate) fn undone(&mut self, id: &str) -> Written {
        let Some(made) = self.0.get(id) else { return stopped(SPENT.to_owned(), None) };
        let answered = match (made.undo)() {
            Undone::Stopped(said) => return stopped(said, Some(id.to_owned())),
            Undone::Refused(refusal) => return refused(&refusal, Some(id.to_owned())),
            Undone::NotSaved { said, detail } => return not_saved(said, detail, Some(id.to_owned())),
            Undone::Made(said) => Written::Made { said, path: made.path.clone(), undo: None },
            Undone::ChangedSince(said) => stopped(said, None),
        };
        self.0.remove(id);
        answered
    }
}

impl Written {
    pub(crate) fn spent() -> Written {
        stopped(SPENT.to_owned(), None)
    }

    pub(crate) fn in_words(self, told: &dyn Fn(&str) -> String) -> Written {
        match self {
            Written::Made { said, path, undo } => Written::Made { said: told(&said), path, undo },
            Written::Stopped { said, detail, notes, undo } => Written::Stopped {
                said: told(&said),
                detail: detail.map(|detail| told(&detail)),
                notes: notes.map(|notes| told(&notes)),
                undo,
            },
            Written::Checked { undo, .. } => stopped(NOT_AS_IT_STANDS.to_owned(), undo),
            Written::Already | Written::Gone(_) => self,
        }
    }
}

shareable! {
    Answered => true,
}

impl Answered {
    pub(crate) fn of(written: Written, step: Option<OwnStep>) -> Answered {
        match written {
            Written::Already => Answered::Already,
            Written::Made { said, path, undo } => Answered::Made { said, path, step, undo },
            Written::Stopped { said, detail, notes, undo } => Answered::Stopped { said, detail, notes, undo },
            Written::Checked { said, undo } => Answered::Stopped { said, detail: None, notes: None, undo },
            Written::Gone(said) => Answered::Stopped { said, detail: None, notes: None, undo: None },
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::shared::ports::CountedSecrets;

    #[test]
    fn what_the_store_s_own_check_said_is_not_told_in_other_words_but_left_out() {
        let mut undos = Undos::default();
        for (code, told) in [(RefusalCode::GateFailed, NOT_AS_IT_STANDS), (RefusalCode::NotFound, "NO TOPIC")] {
            let refusal = Refusal::new(code, "no topic");
            let written = undos.made(Of::Page, &CountedSecrets::default(), || Outcome::Refused(refusal.clone()));
            let said = |written: Written| match Answered::of(written, None) {
                Answered::Stopped { said, .. } => said,
                answered => panic!("{answered:?}"),
            };
            assert_eq!(said(written.clone()), "no topic");
            assert_eq!(said(written.in_words(&str::to_uppercase)), told);
        }
    }

    #[test]
    fn a_change_is_undone_once_and_again_only_while_what_stopped_it_may_pass() {
        let ends = RefCell::new(vec![
            Undone::Made("undone".to_owned()),
            Undone::NotSaved { said: "not saved".to_owned(), detail: "git".to_owned() },
            Undone::Stopped("held".to_owned()),
            Undone::ChangedSince("since".to_owned()),
        ]);
        let secrets = CountedSecrets::default();
        let mut undos = Undos::default();
        let mut made = || {
            let next = || ends.borrow_mut().pop().expect("an end");
            let path = Some("a.md".to_owned());
            let change = || Outcome::Made { said: "made".to_owned(), path, undo: Some(Box::new(next)) };
            match undos.made(Of::Page, &secrets, change) {
                Written::Made { undo: Some(id), path, .. } if path.as_deref() == Some("a.md") => id,
                other => panic!("made, not {other:?}"),
            }
        };
        let (first, second) = (made(), made());
        assert_ne!(first, second);
        let stopped = |said: &str, undo: Option<&String>| stopped(said.to_owned(), undo.cloned());
        assert_eq!(undos.undone(&first), stopped("since", None));
        assert_eq!(undos.undone(&first), stopped(SPENT, None));
        assert_eq!(undos.undone(&second), stopped("held", Some(&second)));
        assert_eq!(undos.undone(&second), not_saved("not saved".to_owned(), "git".to_owned(), Some(second.clone())));
        assert!(matches!(undos.undone(&second), Written::Made { undo: None, .. }));
        assert_eq!(undos.undone(&second), stopped(SPENT, None));
        assert_eq!(undos.undone("none"), stopped(SPENT, None));
    }

    #[test]
    fn a_change_of_no_page_and_one_already_so_leave_nothing_to_undo() {
        let mut undos = Undos::default();
        let secrets = CountedSecrets::default();
        let gone = || Outcome::Gone("gone".to_owned());
        assert_eq!(undos.made(Of::Page, &secrets, gone), Written::Gone("gone".to_owned()));
        assert_eq!(undos.made(Of::Page, &secrets, || Outcome::Already), Written::Already);
        let no_way_back = || Outcome::Made { said: "made".to_owned(), path: None, undo: None };
        let made = undos.made(Of::Page, &secrets, no_way_back);
        assert_eq!(made, Written::Made { said: "made".to_owned(), path: None, undo: None });
        assert!(undos.0.is_empty());
    }
}
