use std::collections::BTreeMap;
use std::sync::Arc;

use pinax_views::contract::{NonAscii, dumps};
use schemars::JsonSchema;
use serde::Serialize;

use crate::ports::{Drawn, Label, Line, Said, Sessions, Start};

pub const STORE_LABEL: &str = "pinax.store";

const LARGEST: u16 = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub cols: u16,
    pub rows: u16,
}

impl Size {
    pub(crate) fn of(cols: &str, rows: &str) -> Option<Size> {
        let cells = |text: &str| text.parse().ok().filter(|cells| (1..=LARGEST).contains(cells));
        Some(Size { cols: cells(cols)?, rows: cells(rows)? })
    }
}

/// What a session does: it works, waits for the person, has ended, or runs a program that never said which.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub enum State {
    Running,
    Working,
    #[serde(rename = "Waiting for you")]
    Waiting,
    Ended,
}

/// A session of this store's: its address in hc, what it is called, what it does, and the line that opens it in a
/// terminal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Session {
    pub address: String,
    pub name: String,
    pub state: State,
    pub attach: String,
}

/// What `/api/sessions` says, again at each change: the store's sessions, or what is missing for one.
#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Listed {
    Sessions(Vec<Session>),
    Missing(String),
}

/// What a start answers: the new session's address, or why there is none.
#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Started {
    Session(String),
    Failed(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    Bytes(Vec<u8>),
    Text(String),
}

pub type Stream = Line<Message, Message>;

pub type Opening = Box<dyn FnOnce() -> Stream + Send>;

pub struct Agent {
    pub program: String,
    pub labels: Vec<(String, String)>,
    pub environment: BTreeMap<String, String>,
}

pub struct StoreSessions {
    pub store: String,
    pub sessions: Arc<dyn Sessions>,
}

fn said(message: Message) -> Option<Said> {
    let text = match message {
        Message::Bytes(bytes) => return Some(Said::Typed(bytes)),
        Message::Text(text) => text,
    };
    match text.split(' ').collect::<Vec<_>>()[..] {
        ["size", cols, rows] => Size::of(cols, rows).map(Said::Size),
        ["took", bytes] => bytes.parse().ok().map(Said::Took),
        _ => None,
    }
}

fn stream<T: 'static>(
    line: Result<Line<T, Said>, String>,
    given: impl Fn(T) -> Message + Send + 'static,
    failed: impl Fn(String) -> String,
) -> Stream {
    match line {
        Ok(Line { gives, mut takes }) => Line {
            gives: Box::new(gives.map(given)),
            takes: Box::new(move |message| {
                if let Some(word) = said(message) {
                    takes(word);
                }
            }),
        },
        Err(why) => Line { gives: Box::new(std::iter::once(Message::Text(failed(why)))), takes: Box::new(|_| {}) },
    }
}

fn drawn(drawn: Drawn) -> Message {
    match drawn {
        Drawn::Bytes(bytes) => Message::Bytes(bytes),
        Drawn::OpeningWhole => Message::Bytes(Vec::new()),
    }
}

fn listed(listed: &Listed) -> String {
    dumps(listed, NonAscii::Keep)
}

impl StoreSessions {
    fn label(&self) -> Label<'_> {
        (STORE_LABEL, &self.store)
    }

    pub(crate) fn start(&self, agent: Result<Agent, String>, size: Size) -> Box<dyn FnOnce() -> Started + Send> {
        let agent = match agent {
            Ok(agent) => agent,
            Err(why) => return Box::new(move || Started::Failed(format!("No session was started: {why}"))),
        };
        let (own, value) = self.label();
        let labels = agent.labels.into_iter().chain([(own.to_owned(), value.to_owned())]).collect();
        let folder = self.store.clone();
        let start = Start { program: agent.program, folder, environment: agent.environment, labels, size };
        let sessions = self.sessions.clone();
        Box::new(move || sessions.start(&start).map_or_else(Started::Failed, Started::Session))
    }

    pub(crate) fn follow(&self) -> Opening {
        let (sessions, store) = (self.sessions.clone(), self.store.clone());
        Box::new(move || {
            let given = |sessions| Message::Text(listed(&Listed::Sessions(sessions)));
            stream(sessions.follow((STORE_LABEL, &store)), given, |why| listed(&Listed::Missing(why)))
        })
    }

    pub(crate) fn open(&self, address: String, size: Size) -> Box<dyn FnOnce() -> Option<Opening> + Send> {
        let (sessions, store) = (self.sessions.clone(), self.store.clone());
        Box::new(move || {
            let held = sessions.labelled((STORE_LABEL, &store)).ok()?;
            held.iter().find(|session| session.address == address)?;
            Some(Box::new(move || stream(sessions.open(&address, size), drawn, |why| why)))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_browser_says_is_keys_a_size_or_what_it_took() {
        let text = |text: &str| said(Message::Text(text.to_owned()));
        assert_eq!(said(Message::Bytes(b"size 1 2".to_vec())), Some(Said::Typed(b"size 1 2".to_vec())));
        assert_eq!(text("size 80 24"), Some(Said::Size(Size { cols: 80, rows: 24 })));
        assert_eq!(text("took 4096"), Some(Said::Took(4096)));
        for wrong in ["", "size 80", "size 0 24", "size 80 1001", "size a b", "took -1", "took", "x"] {
            assert_eq!(text(wrong), None, "{wrong:?}");
        }
    }
}
