use pinax_kernel::date::Date;
use pinax_views::change::a_line;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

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
