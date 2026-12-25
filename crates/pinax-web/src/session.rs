use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use pinax_views::contract::{NonAscii, dumps};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ports::{Drawn, Label, Line, Said, Sessions, Start};

pub const STORE_LABEL: &str = "pinax.store";

pub const PAGE_LABEL: &str = "pinax.page";

const CALLED: [(&str, &str); 1] = [("claude", "Claude Code")];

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub address: String,
    pub program: String,
    pub title: String,
    pub labels: BTreeMap<String, String>,
    pub started: u64,
    pub state: State,
    pub attach: String,
}

/// A session of this store's: its address in hc, the page it was started from, the title its program set, else the
/// program's name, that name, what it does, and the line that opens it in a terminal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Session {
    pub address: String,
    pub page: Option<String>,
    pub name: String,
    pub program: String,
    pub state: State,
    pub attach: String,
}

impl From<Held> for Session {
    fn from(held: Held) -> Session {
        let Held { address, program, title, mut labels, state, attach, .. } = held;
        let known = CALLED.iter().find(|(name, _)| *name == program);
        let program = known.map_or(program, |(_, called)| (*called).to_owned());
        let name = if title.is_empty() { program.clone() } else { title };
        Session { address, page: labels.remove(PAGE_LABEL), name, program, state, attach }
    }
}

fn arranged(mut held: Vec<Held>) -> Vec<Session> {
    held.sort_by_key(|held| (held.state != State::Waiting, Reverse(held.started)));
    held.into_iter().map(Session::from).collect()
}

/// The pages sessions were started from, in the body of what asks for their titles.
#[derive(Serialize, Deserialize, JsonSchema)]
pub struct TitlesAsked {
    pub pages: BTreeSet<String>,
}

/// The title of each of them there still is, by its path: a review's or an evidence page's is its file's name, which
/// is a neutral id for one about a person. One that is gone or cannot be read has its neutral id alone, if its path holds one.
#[derive(Serialize, JsonSchema)]
pub struct Titles {
    pub titles: BTreeMap<String, String>,
}

/// What `/api/sessions` says, again at each change: the store's sessions, those that wait first and then the one started
/// last first, or what is missing for one.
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

fn not_started(why: &str) -> Started {
    Started::Failed(format!("No session was started: {why}"))
}

impl StoreSessions {
    fn label(&self) -> Label<'_> {
        (STORE_LABEL, &self.store)
    }

    pub(crate) fn start(
        &self,
        agent: Result<Agent, String>,
        page: &str,
        size: Size,
    ) -> Box<dyn FnOnce() -> Started + Send> {
        let agent = match agent {
            Ok(agent) => agent,
            Err(why) => return Box::new(move || not_started(&why)),
        };
        let own = [self.label(), (PAGE_LABEL, page)].map(|(name, value)| (name.to_owned(), value.to_owned()));
        let labels = agent.labels.into_iter().chain(own).collect();
        let folder = self.store.clone();
        let start = Start { program: agent.program, folder, environment: agent.environment, labels, size };
        let sessions = self.sessions.clone();
        Box::new(move || sessions.start(&start).map_or_else(|why| not_started(&why), Started::Session))
    }

    pub(crate) fn follow(&self) -> Opening {
        let (sessions, store) = (self.sessions.clone(), self.store.clone());
        Box::new(move || {
            let given = |held| Message::Text(listed(&Listed::Sessions(arranged(held))));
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

    fn held(address: &str, program: &str, title: &str, state: State) -> Held {
        let (program, title) = (program.to_owned(), title.to_owned());
        Held {
            address: address.to_owned(),
            program,
            title,
            labels: BTreeMap::new(),
            started: 0,
            state,
            attach: String::new(),
        }
    }

    #[test]
    fn a_session_is_called_by_its_title_or_its_program_whose_own_name_is_said_when_known() {
        let called = |program: &str, title: &str| {
            let Session { name, program, .. } = held("t1", program, title, State::Running).into();
            (name, program)
        };
        assert_eq!(called("claude", ""), ("Claude Code".to_owned(), "Claude Code".to_owned()));
        assert_eq!(called("claude", "A plan"), ("A plan".to_owned(), "Claude Code".to_owned()));
        assert_eq!(called("raw-agent", ""), ("raw-agent".to_owned(), "raw-agent".to_owned()));
    }

    #[test]
    fn those_that_wait_come_first_then_the_one_started_last() {
        let states = [State::Waiting, State::Ended, State::Waiting, State::Working, State::Running];
        let started =
            (1..).zip(states).map(|(n, state)| Held { started: n, ..held(&format!("t{n}"), "claude", "", state) });
        let addresses: Vec<String> = arranged(started.collect()).into_iter().map(|session| session.address).collect();
        assert_eq!(addresses, ["t3", "t1", "t5", "t4", "t2"]);
    }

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
