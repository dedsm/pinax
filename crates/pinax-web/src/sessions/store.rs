use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use pinax_tasks::task::PermanentId;
use pinax_views::contract::{NonAscii, dumps};
use pinax_views::task_text::{task_at, task_path};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::ports::{Drawn, Label, NoSpace, Said, Sessions, Spaces, Start};
use crate::shared::curtain::{Shareable, shareable};
use crate::shared::stream::{Line, Message, Opening, Stream};

pub const STORE_LABEL: &str = "pinax.store";

pub const PAGE_LABEL: &str = "pinax.page";

pub const TASK_LABEL: &str = "pinax.task";

pub const SPACE_LABEL: &str = "herdr.space";

const SPACE: &str = "Brain";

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doing {
    Running,
    Working,
    Waiting,
    Ended { well: bool },
}

impl From<Doing> for State {
    fn from(doing: Doing) -> State {
        match doing {
            Doing::Running => State::Running,
            Doing::Working => State::Working,
            Doing::Waiting => State::Waiting,
            Doing::Ended { .. } => State::Ended,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum On {
    Day,
    Page(String),
    Task(PermanentId),
}

impl On {
    pub fn named(path: &str) -> On {
        match task_at(path) {
            Some(id) => On::Task(id),
            None if path.is_empty() => On::Day,
            None => On::Page(path.to_owned()),
        }
    }

    pub fn started(page: Option<String>, task: Option<String>) -> Option<On> {
        let task = task.and_then(|task| task.parse().ok()).map(On::Task);
        task.or_else(|| page.map(|page| if page.is_empty() { On::Day } else { On::Page(page) }))
    }

    fn labelled(labels: &BTreeMap<String, String>) -> On {
        On::started(labels.get(PAGE_LABEL).cloned(), labels.get(TASK_LABEL).cloned()).unwrap_or(On::Day)
    }

    fn labels(&self) -> [(&'static str, &str); 2] {
        let mut labels = [(PAGE_LABEL, self.page()), (TASK_LABEL, self.task())];
        labels.sort_by_key(|(_, value)| value.is_empty());
        labels
    }

    fn path(self) -> Option<String> {
        match self {
            On::Day => None,
            On::Page(path) => Some(path),
            On::Task(id) => Some(task_path(id.as_str())),
        }
    }

    pub fn page(&self) -> &str {
        if let On::Page(path) = self { path } else { "" }
    }

    pub fn task(&self) -> &str {
        if let On::Task(id) = self { id.as_str() } else { "" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub address: String,
    pub program: String,
    pub title: String,
    pub labels: BTreeMap<String, String>,
    pub started: u64,
    pub doing: Doing,
    pub attach: String,
}

/// A session of this store's: its address in hc, the page or the task it is on (none: the day), the title its program set, else the
/// program's name, that name, what it does, the line that opens it in a terminal, and why it is not in herdr's window
/// when this run of the app started it and could not have it there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Session {
    pub address: String,
    pub page: Option<String>,
    pub name: String,
    pub program: String,
    pub state: State,
    pub attach: String,
    pub outside: Option<String>,
}

impl From<Held> for Session {
    fn from(held: Held) -> Session {
        let Held { address, program, title, labels, doing, attach, .. } = held;
        let known = CALLED.iter().find(|(name, _)| *name == program);
        let program = known.map_or(program, |(_, called)| (*called).to_owned());
        let name = if title.is_empty() { program.clone() } else { title };
        Session {
            address,
            page: On::labelled(&labels).path(),
            name,
            program,
            state: doing.into(),
            attach,
            outside: None,
        }
    }
}

fn arranged(mut held: Vec<Held>) -> Vec<Session> {
    held.sort_by_key(|held| (held.doing != Doing::Waiting, Reverse(held.started)));
    held.into_iter().map(Session::from).collect()
}

/// The pages and the tasks sessions are on, in the body of what asks for their titles.
#[derive(Serialize, Deserialize, JsonSchema)]
pub struct TitlesAsked {
    pub pages: BTreeSet<String>,
}

/// The title of each of them there still is, by its path: a review's or an evidence page's is its file's name, which
/// is a neutral id for one about a person. One that is gone or cannot be read is among the unread, and has its neutral
/// id alone, if its path holds one. A task's is its text, or its short id when it cannot be read, and is never unread.
/// `private` are the reviews, the evidence pages and those whose path holds a neutral id, there or not: a session on one
/// is told by its page's title alone, since its program may have named it by the person the page is about.
#[derive(Serialize, JsonSchema)]
pub struct Titles {
    pub titles: BTreeMap<String, String>,
    pub unread: BTreeSet<String>,
    pub private: BTreeSet<String>,
}

/// What `/api/sessions` says, again at each change: the store's sessions, those that wait first and then the one started
/// last first, or what is missing for one.
#[derive(Debug, PartialEq, Eq, Serialize, JsonSchema)]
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

/// What is answered to ending a session, to moving it to another page or task, or to having it prepare a
/// meeting: that it is done, or why it is not.
#[derive(Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Settled {
    Done,
    Failed(String),
}

pub struct Agent {
    pub program: String,
    pub labels: Vec<(String, String)>,
    pub environment: BTreeMap<String, String>,
}

#[derive(Clone)]
pub struct StoreSessions {
    store: String,
    sessions: Arc<dyn Sessions>,
    spaces: Arc<dyn Spaces>,
    outside: Arc<Mutex<BTreeMap<String, String>>>,
    untold: Arc<Mutex<BTreeSet<String>>>,
    unopened: Arc<Mutex<BTreeMap<String, Doing>>>,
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

pub(super) type Settling = Box<dyn FnOnce() -> Option<Settled> + Send>;

const NOT_ENDED: &str = "The session was not ended";

const NOT_TOLD: &str = "The session was not told";

const NOT_READY: &str = "it did not say in time that it is ready. Look at it, then ask again.";

fn listed(listed: &Listed) -> String {
    dumps(listed, NonAscii::Keep)
}

fn not_started(why: &str) -> Started {
    Started::Failed(format!("No session was started: {why}"))
}

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

fn outside(why: NoSpace) -> Option<String> {
    let why = match why {
        NoSpace::NoProgram => return None,
        NoSpace::Closed => "it was closed when this session started",
        NoSpace::NotMade => "herdr did not make its space",
    };
    Some(format!("Not in herdr's window: {why}."))
}

impl StoreSessions {
    pub fn new(store: String, sessions: Arc<dyn Sessions>, spaces: Arc<dyn Spaces>) -> StoreSessions {
        StoreSessions {
            store,
            sessions,
            spaces,
            outside: Arc::default(),
            untold: Arc::default(),
            unopened: Arc::default(),
        }
    }

    fn label(&self) -> Label<'_> {
        (STORE_LABEL, &self.store)
    }

    pub fn on(&self, address: &str) -> Option<On> {
        let own = self.own(address).ok()??;
        Some(On::labelled(&own.labels))
    }

    fn own(&self, address: &str) -> Result<Option<Held>, String> {
        let held = self.sessions.labelled(self.label())?;
        Ok(held.into_iter().find(|session| session.address == address))
    }

    pub fn tidy(&self) {
        if let Ok(line) = self.sessions.follow(self.label()) {
            line.gives.for_each(|held| drop(self.kept(held)));
        }
    }

    fn kept(&self, sessions: Vec<Held>) -> Vec<Held> {
        let (mut over, kept): (Vec<_>, Vec<_>) =
            sessions.into_iter().partition(|session| session.doing == Doing::Ended { well: true });
        over.retain(|session| {
            let mut unopened = held(&self.unopened);
            unopened.get_mut(&session.address).map(|doing| *doing = session.doing).is_none()
        });
        for session in over {
            let _ = self.sessions.remove(&session.address);
        }
        kept
    }

    fn listed(&self, sessions: Vec<Held>) -> Listed {
        let mut sessions = arranged(self.kept(sessions));
        let outside = held(&self.outside);
        for session in &mut sessions {
            session.outside = outside.get(&session.address).cloned();
        }
        Listed::Sessions(sessions)
    }

    fn placed(&self, labels: &mut BTreeMap<String, String>) -> Option<String> {
        if labels.contains_key(SPACE_LABEL) {
            return None;
        }
        match self.spaces.named(SPACE, &self.store) {
            Ok(space) => {
                labels.insert(SPACE_LABEL.to_owned(), space);
                None
            }
            Err(why) => outside(why),
        }
    }

    fn started(&self, mut start: Start) -> Started {
        let why_outside = self.placed(&mut start.labels);
        let mut outside = held(&self.outside);
        let mut unopened = held(&self.unopened);
        match self.sessions.start(&start) {
            Ok(address) => {
                unopened.insert(address.clone(), Doing::Running);
                outside.extend(why_outside.map(|why| (address.clone(), why)));
                held(&self.untold).insert(address.clone());
                Started::Session(address)
            }
            Err(why) => not_started(&why),
        }
    }

    pub(crate) fn start(
        &self,
        agent: Result<Agent, String>,
        on: &On,
        size: Size,
    ) -> Box<dyn FnOnce() -> Started + Send> {
        let agent = match agent {
            Ok(agent) => agent,
            Err(why) => return Box::new(move || not_started(&why)),
        };
        let on = on.labels().into_iter().filter(|(_, value)| !value.is_empty());
        let own = [self.label()].into_iter().chain(on).map(|(name, value)| (name.to_owned(), value.to_owned()));
        let others = agent.labels.into_iter().filter(|(name, _)| ![PAGE_LABEL, TASK_LABEL].contains(&name.as_str()));
        let labels: BTreeMap<_, _> = others.chain(own).collect();
        let folder = self.store.clone();
        let start = Start { program: agent.program, folder, environment: agent.environment, labels, size };
        let own = self.clone();
        Box::new(move || own.started(start))
    }

    pub(crate) fn follow(&self) -> Opening {
        let own = self.clone();
        Box::new(move || {
            let followed = own.sessions.follow(own.label());
            stream(followed, move |held| Message::Text(listed(&own.listed(held))), |why| listed(&Listed::Missing(why)))
        })
    }

    pub(crate) fn open(&self, address: String, size: Size) -> Box<dyn FnOnce() -> Option<Opening> + Send> {
        let own = self.clone();
        Box::new(move || {
            own.own(&address).ok()??;
            Some(Box::new(move || {
                let opened = own.sessions.open(&address, size);
                own.is_opened(&address);
                stream(opened, drawn, |why| why)
            }))
        })
    }

    fn is_opened(&self, address: &str) {
        let heard = held(&self.unopened).remove(address);
        if heard == Some(Doing::Ended { well: true }) {
            let _ = self.sessions.remove(address);
        }
    }

    fn settles(
        &self,
        address: String,
        settle: impl FnOnce(&StoreSessions, &Held) -> Result<(), String> + Send + 'static,
        not_asked: &'static str,
    ) -> Settling {
        let own = self.clone();
        Box::new(move || {
            let done = match own.own(&address) {
                Ok(held) => settle(&own, &held?),
                Err(why) => Err(format!("{not_asked}: {why}")),
            };
            Some(done.map_or_else(Settled::Failed, |()| Settled::Done))
        })
    }

    pub(crate) fn end(&self, address: String) -> Settling {
        let settle = |own: &StoreSessions, session: &Held| {
            if !matches!(session.doing, Doing::Ended { .. }) {
                own.sessions.end(&session.address).map_err(|why| format!("{NOT_ENDED}: {why}"))?;
            }
            own.sessions.remove(&session.address).map_err(|why| format!("The session was not closed: {why}"))
        };
        self.settles(address, settle, NOT_ENDED)
    }

    pub(crate) fn moves(&self, address: String, to: On, told: String) -> Settling {
        let settle = move |own: &StoreSessions, session: &Held| {
            own.sessions.tell(&session.address, &told).map_err(|why| format!("{NOT_TOLD}: {why}"))?;
            let noted = to.labels().into_iter().try_for_each(|label| own.sessions.label(&session.address, label));
            noted.map_err(|why| format!("The session was told, but what it is on was not changed: {why}"))
        };
        self.settles(address, settle, NOT_TOLD)
    }

    pub(crate) fn prepares(&self, address: String, told: String) -> Settling {
        let settle = move |own: &StoreSessions, session: &Held| {
            let address = &session.address;
            let may_still_start = session.doing == Doing::Running && held(&own.untold).contains(address);
            let ready = if may_still_start { own.sessions.is_ready(address) } else { Ok(true) };
            let told = ready.and_then(|is_ready| {
                held(&own.untold).remove(address);
                if is_ready { own.sessions.tell(address, &told) } else { Err(NOT_READY.to_owned()) }
            });
            told.map_err(|why| format!("{NOT_TOLD}: {why}"))
        };
        self.settles(address, settle, NOT_TOLD)
    }
}

shareable! {
    Settled => false,
    Started => false,
    Titles => false,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sessions::HeldSessions;

    fn held(address: &str, program: &str, title: &str, doing: Doing) -> Held {
        let (program, title) = (program.to_owned(), title.to_owned());
        Held {
            address: address.to_owned(),
            program,
            title,
            labels: BTreeMap::new(),
            started: 0,
            doing,
            attach: String::new(),
        }
    }

    #[test]
    fn a_session_is_called_by_its_title_or_its_program_whose_own_name_is_said_when_known() {
        let called = |program: &str, title: &str| {
            let Session { name, program, .. } = held("t1", program, title, Doing::Running).into();
            (name, program)
        };
        assert_eq!(called("claude", ""), ("Claude Code".to_owned(), "Claude Code".to_owned()));
        assert_eq!(called("claude", "A plan"), ("A plan".to_owned(), "Claude Code".to_owned()));
        assert_eq!(called("raw-agent", ""), ("raw-agent".to_owned(), "raw-agent".to_owned()));
    }

    #[test]
    fn a_session_is_on_a_page_a_task_or_the_day() {
        let id = "0a1b2c3d-1111-4111-8111-111111111111";
        let task = || On::Task(id.parse().expect("an id"));
        let started =
            |page: Option<&str>, task: Option<&str>| On::started(page.map(str::to_owned), task.map(str::to_owned));
        assert_eq!(started(None, None), None);
        assert_eq!(started(Some(""), None), Some(On::Day));
        assert_eq!(started(Some("x.md"), Some("")), Some(On::Page("x.md".to_owned())));
        assert_eq!(started(Some(""), Some(id)), Some(task()));
        assert_eq!(On::named(&format!("tasks/{id}")), task());
        assert_eq!(started(Some(""), Some(&id[..8])), Some(On::Day));
        assert_eq!(On::named("tasks/x.md"), On::Page("tasks/x.md".to_owned()));
        assert_eq!(task().labels(), [(TASK_LABEL, id), (PAGE_LABEL, "")]);
    }

    #[test]
    fn those_that_wait_come_first_then_the_one_started_last() {
        let states = [Doing::Waiting, Doing::Ended { well: false }, Doing::Waiting, Doing::Working, Doing::Running];
        let started =
            (1..).zip(states).map(|(n, doing)| Held { started: n, ..held(&format!("t{n}"), "claude", "", doing) });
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

    const STORE: &str = "/s/pinax";

    fn of_the_store(address: &str, doing: Doing) -> Held {
        let labels = [(STORE_LABEL, STORE), (PAGE_LABEL, "projects/a.md")];
        let labels = labels.map(|(name, value)| (name.to_owned(), value.to_owned())).into();
        Held { labels, ..held(address, "claude", "", doing) }
    }

    fn store_of(held: Vec<Held>, space: Result<&str, NoSpace>) -> (Arc<HeldSessions>, StoreSessions) {
        let sessions = Arc::new(HeldSessions { held: held.into(), ..HeldSessions::default() });
        let spaces = Arc::new(space.map(str::to_owned));
        (sessions.clone(), StoreSessions::new(STORE.to_owned(), sessions, spaces))
    }

    fn addresses(sessions: &HeldSessions) -> Vec<String> {
        sessions.held.lock().expect("one thread").iter().map(|held| held.address.clone()).collect()
    }

    fn agent(labels: &[(&str, &str)]) -> Agent {
        let labels = labels.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect();
        Agent { program: "claude".to_owned(), labels, environment: BTreeMap::new() }
    }

    #[test]
    fn a_session_of_the_day_has_no_page_whatever_the_labels_named_say() {
        let (sessions, own) = store_of(Vec::new(), Err(NoSpace::NoProgram));
        let size = Size { cols: 80, rows: 24 };
        own.start(Ok(agent(&[(PAGE_LABEL, "x.md"), ("a", "b")])), &On::Day, size)();
        let started = sessions.started.lock().expect("one thread");
        assert_eq!(started[0].labels.keys().collect::<Vec<_>>(), ["a", STORE_LABEL]);
    }

    #[test]
    fn a_session_is_in_the_space_named_or_the_one_found_and_says_why_it_is_in_none() {
        let placed = |space: Result<&str, NoSpace>, labels: &[(&str, &str)]| {
            let (sessions, own) = store_of(Vec::new(), space);
            own.start(Ok(agent(labels)), &On::named("projects/a.md"), Size { cols: 80, rows: 24 })();
            let started = sessions.started.lock().expect("one thread")[0].labels.get(SPACE_LABEL).cloned();
            let Listed::Sessions(listed) = own.listed(vec![of_the_store("t1", Doing::Running)]) else {
                panic!("a list");
            };
            (started, listed[0].outside.clone())
        };
        let says = |why: &str| Some(format!("Not in herdr's window: {why}."));
        assert_eq!(placed(Ok("sp1"), &[]), (Some("sp1".to_owned()), None));
        assert_eq!(placed(Err(NoSpace::Closed), &[(SPACE_LABEL, "sp2")]), (Some("sp2".to_owned()), None));
        assert_eq!(placed(Err(NoSpace::NoProgram), &[]), (None, None));
        assert_eq!(placed(Err(NoSpace::Closed), &[]), (None, says("it was closed when this session started")));
        assert_eq!(placed(Err(NoSpace::NotMade), &[]), (None, says("herdr did not make its space")));
    }

    #[test]
    fn one_that_ended_well_is_neither_listed_nor_kept() {
        let over = of_the_store("t2", Doing::Ended { well: true });
        let (sessions, own) =
            store_of(vec![over, of_the_store("t3", Doing::Ended { well: false })], Err(NoSpace::NoProgram));
        own.tidy();
        assert_eq!(addresses(&sessions), ["t3"]);
    }

    #[test]
    fn one_this_run_started_that_ended_well_is_not_listed_and_is_kept_until_it_is_opened() {
        let (sessions, own) = store_of(Vec::new(), Err(NoSpace::NoProgram));
        let size = Size { cols: 80, rows: 24 };
        own.start(Ok(agent(&[])), &On::Day, size)();
        let over = || of_the_store("t1", Doing::Ended { well: true });
        sessions.held.lock().expect("one thread").push(over());
        assert_eq!(own.listed(vec![over()]), Listed::Sessions(Vec::new()));
        assert_eq!(addresses(&sessions), ["t1"]);
        let open = own.open("t1".to_owned(), size)().expect("its screen");
        assert_eq!(open().gives.next(), Some(Message::Bytes(b"t1".to_vec())));
        assert_eq!(addresses(&sessions), Vec::<String>::new());
    }

    #[test]
    fn only_a_session_of_the_store_is_ended_or_told_and_the_one_told_is_on_the_page_named() {
        let other = held("t1", "claude", "", Doing::Running);
        let own = [of_the_store("t2", Doing::Working), of_the_store("t3", Doing::Running)];
        let (sessions, store) = store_of([vec![other], own.into()].concat(), Err(NoSpace::NoProgram));
        let moves = |address: &str| store.moves(address.to_owned(), On::named("x.md"), "now x".to_owned())();
        assert_eq!((store.end("t1".to_owned())(), moves("t1")), (None, None));
        assert_eq!((store.end("t2".to_owned())(), moves("t3")), (Some(Settled::Done), Some(Settled::Done)));
        assert_eq!(addresses(&sessions), ["t1", "t3"]);
        assert_eq!(*sessions.told.lock().expect("one thread"), ["t3: now x"]);
        assert_eq!((store.on("t3"), store.on("t1")), (Some(On::named("x.md")), None));
    }

    #[test]
    fn one_this_run_started_is_told_only_once_it_is_ready_and_one_asked_again_or_already_there_at_once() {
        let readiness = vec![Ok(false), Err("hc is away".to_owned())].into();
        let sessions = Arc::new(HeldSessions { readiness, ..HeldSessions::default() });
        let store = StoreSessions::new(STORE.to_owned(), sessions.clone(), Arc::new(Err(NoSpace::NoProgram)));
        store.start(Ok(agent(&[])), &On::Day, Size { cols: 80, rows: 24 })();
        sessions.held.lock().expect("one thread").extend(["t1", "t2"].map(|at| of_the_store(at, Doing::Running)));
        let prepares = |address: &str| store.prepares(address.to_owned(), "prepare".to_owned())();
        let not_told = |why: &str| Some(Settled::Failed(format!("{NOT_TOLD}: {why}")));
        assert_eq!(
            (prepares("t1"), prepares("t2"), prepares("t9")),
            (not_told("hc is away"), Some(Settled::Done), None)
        );
        assert_eq!(prepares("t1"), not_told(NOT_READY), "it is waited for again when hc could not say");
        assert_eq!(*sessions.told.lock().expect("one thread"), ["t2: prepare"]);
        assert_eq!(prepares("t1"), Some(Settled::Done));
    }
}
