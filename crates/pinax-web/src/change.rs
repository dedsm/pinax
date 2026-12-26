use std::collections::BTreeMap;

use data_encoding::BASE64URL_NOPAD;
use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_tasks::task::PermanentId;
use pinax_views::change::{FromTo, Wanted, a_line};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::changes::OwnStep;
use crate::ports::Secrets;

/// A change the browser asks for: a page of work, and one fact of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangeAsked {
    pub path: String,
    pub change: Wanted,
}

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

/// Words the browser asks to capture, and the page they are about, if any.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CaptureAsked {
    pub text: String,
    #[serde(deserialize_with = "Option::deserialize")]
    pub about: Option<String>,
}

/// What the browser asks to do with a capture of the Inbox, named by its file and by the `mark` it was shown with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NoteAsked {
    pub path: String,
    pub mark: String,
    pub filed: Filed,
}

/// Where a capture goes: into the history of a page, into a project started from it, or `off` the Inbox alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Filed {
    History(String),
    Project(ProjectAsked),
    Off,
}

/// A project started from a capture: its title, the page it stands under and its first step, if any.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProjectAsked {
    pub title: String,
    #[serde(deserialize_with = "Option::deserialize")]
    pub under: Option<String>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub step: Option<String>,
}

impl Filed {
    fn read(self) -> Option<Filed> {
        Some(match self {
            Filed::Project(ProjectAsked { title, under, step }) => {
                let step = a_line(step.as_deref().unwrap_or_default())?;
                Filed::Project(ProjectAsked { title: a_line(&title)??, under, step })
            }
            filed => filed,
        })
    }
}

/// A change the browser asks of a meeting: its page, or a regular meeting's when the next one has none yet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MeetingAsked {
    pub path: String,
    pub change: MeetingChange,
}

/// What a meeting's page takes: a topic for the meeting of that day, a topic talked about or not, a decision, its
/// notes, and its closing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum MeetingChange {
    Adds(TopicAsked),
    Ticks(TopicTicked),
    Decides(DecisionAsked),
    Notes(NotesAsked),
    Closes(ClosingAsked),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TopicAsked {
    pub topic: String,
    pub on: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TopicTicked {
    pub topic: String,
    pub to: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DecisionAsked {
    pub what: String,
    pub why: String,
}

/// The notes as they were when their box was opened, and as they are to be.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NotesAsked {
    pub was: String,
    pub to: String,
}

/// A meeting closed: its notes, and the day of the next one, if there is to be one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClosingAsked {
    pub was: String,
    pub to: String,
    #[serde(deserialize_with = "Option::deserialize")]
    pub next: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OfAMeeting {
    Topic { topic: String, on: Date },
    Tick { topic: String, to: bool },
    Decision { what: String, why: String },
    Notes(NotesAsked),
    Closing { notes: NotesAsked, next: Option<Date> },
}

impl MeetingAsked {
    pub(crate) fn read(body: &[u8]) -> Option<(String, OfAMeeting)> {
        let MeetingAsked { path, change } = serde_json::from_slice(body).ok()?;
        let change = match change {
            MeetingChange::Adds(TopicAsked { topic, on }) => {
                OfAMeeting::Topic { topic: a_line(&topic)??, on: on.parse().ok()? }
            }
            MeetingChange::Ticks(TopicTicked { topic, to }) => OfAMeeting::Tick { topic, to },
            MeetingChange::Decides(DecisionAsked { what, why }) => OfAMeeting::Decision { what: a_line(&what)??, why },
            MeetingChange::Notes(notes) => OfAMeeting::Notes(notes),
            MeetingChange::Closes(ClosingAsked { was, to, next }) => {
                let next = next.map(|next| next.parse()).transpose().ok()?;
                OfAMeeting::Closing { notes: NotesAsked { was, to }, next }
            }
        };
        Some((path, change))
    }
}

impl CaptureAsked {
    pub(crate) fn read(body: &[u8]) -> Option<CaptureAsked> {
        serde_json::from_slice(body).ok().filter(|asked: &CaptureAsked| !asked.text.trim().is_empty())
    }
}

impl NoteAsked {
    pub(crate) fn read(body: &[u8]) -> Option<NoteAsked> {
        let asked: NoteAsked = serde_json::from_slice(body).ok()?;
        Some(NoteAsked { filed: asked.filed.read()?, ..asked })
    }
}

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
    use crate::ports::CountedSecrets;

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

    #[test]
    fn what_is_done_with_a_capture_is_read_whole_or_not_at_all() {
        let read = |filed: &str| {
            let body = format!(r#"{{"path":"raw/inbox/a.md","mark":"m","filed":{filed}}}"#);
            NoteAsked::read(body.as_bytes()).map(|asked| asked.filed)
        };
        let project = |title: &str, step: Option<&str>| {
            let step = step.map(str::to_owned);
            Some(Filed::Project(ProjectAsked { title: title.to_owned(), under: None, step }))
        };
        assert_eq!(read(r#"{"project":{"title":" A ","under":null,"step":" b "}}"#), project("A", Some("b")));
        assert_eq!(read(r#"{"project":{"title":"A","under":null,"step":"  "}}"#), project("A", None));
        assert_eq!(read(r#""off""#), Some(Filed::Off));
        for bad in [
            r#"{"project":{"title":" ","under":null,"step":null}}"#,
            r#"{"project":{"title":"A\nB","under":null,"step":null}}"#,
            r#"{"project":{"title":"A","under":null,"step":"b\nc"}}"#,
            r#"{"project":{"title":"A","under":null}}"#,
            r#"{"history":"a.md","off":null}"#,
        ] {
            assert_eq!(read(bad), None, "{bad}");
        }
        assert_eq!(CaptureAsked::read(br#"{"text":" \n","about":null}"#), None);
        assert!(CaptureAsked::read(br#"{"text":"a\nb","about":null}"#).is_some());
    }
}
