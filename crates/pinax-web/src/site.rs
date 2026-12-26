use std::collections::BTreeSet;

use data_encoding::BASE64URL_NOPAD;
use form_urlencoded::parse;
use pinax_kernel::relpath::RelPath;
use pinax_tasks::task::PermanentId;
use pinax_views::change::Chosen;
use pinax_views::find::{Among, FoundWords};
use pinax_views::task_text::TASKS_AT;
use pinax_views::work::{ListName, SideWords};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::answer::{Answer, App, File, Reply, Request, Status};
use crate::change::{
    Answered, CaptureAsked, ChangeAsked, MeetingAsked, NoteAsked, Of, OfAMeeting, OfATask, Outcome, TaskAsked,
    UndoAsked, Undos, Written,
};
use crate::changes::{Changes, News, OwnStep, PageChanged, Reading, Wrote};
use crate::door::Door;
use crate::ports::{Secrets, Tell};
use crate::privacy::{AloneShown, Curtain, Privacy, PrivacyAsked, Shareable, Shows, Sight};
use crate::screen::{Drawn, Followed, Screen, SeenAsked, SeenKept, Since, Sought, Token};
use crate::session::{Agent, On, Size, StoreSessions, Titles, TitlesAsked};
use crate::sheet::Lines;

const APP: &str = "index.html";

const START: &str = "/api/session";

const END: &str = "/api/session/end";

const MOVE: &str = "/api/session/page";

const WHAT_CHANGED: &str = "changed";

const INBOX: &str = "inbox";

// D-048
pub fn kept_id(path: &RelPath) -> String {
    BASE64URL_NOPAD.encode(&Sha256::digest(path.as_str())[..12])
}

pub type UnlockEnds = Box<dyn FnOnce() -> Option<Screen> + Send>;

pub struct Site<'a> {
    pub door: Door,
    pub file: &'a dyn Fn(&str) -> Option<File>,
    pub unlocking: &'a dyn Fn() -> Option<UnlockEnds>,
    pub curtain: Curtain,
    pub turned: Tell,
    pub is_meeting: &'a dyn Fn(&str) -> bool,
    pub shown_of: &'a dyn Fn(Vec<PageChanged>) -> Vec<PageChanged>,
    pub is_shown: &'a dyn Fn(&str) -> bool,
    pub in_words: &'a dyn Fn(Sight<'_>, &str) -> String,
    pub alone: &'a dyn Fn(&str, Shows) -> Option<AloneShown>,
    pub day: &'a dyn Fn(Sight<'_>) -> Screen,
    pub page: &'a dyn Fn(Sight<'_>, &str) -> Option<Drawn>,
    pub side: &'a dyn Fn(Sight<'_>) -> SideWords,
    pub list: &'a dyn Fn(Sight<'_>, ListName) -> Screen,
    pub changed: &'a dyn Fn(Sight<'_>) -> Option<Screen>,
    pub sees: &'a dyn Fn(Sight<'_>, &SeenAsked),
    pub inbox: &'a dyn Fn() -> Screen,
    pub find: &'a dyn Fn(Sight<'_>, &str, Among) -> FoundWords,
    pub titles: &'a dyn Fn(&BTreeSet<String>) -> Titles,
    pub evidence: &'a dyn Fn(&str) -> Option<Lines>,
    pub read: &'a dyn Fn() -> Reading,
    pub news: News,
    pub is_shut: &'a dyn Fn() -> bool,
    pub wrote: &'a dyn Fn() -> Wrote,
    pub change: &'a dyn Fn(Sight<'_>, &str, Chosen) -> Outcome<'a>,
    pub capture: &'a dyn Fn(Sight<'_>, &CaptureAsked) -> Outcome<'a>,
    pub file_note: &'a dyn Fn(&NoteAsked) -> Outcome<'a>,
    pub task: &'a dyn Fn(&PermanentId) -> Option<Screen>,
    pub change_task: &'a dyn Fn(&OfATask) -> Outcome<'a>,
    pub meeting: &'a dyn Fn(Sight<'_>, &str, &OfAMeeting) -> Outcome<'a>,
    pub undos: Undos<'a>,
    pub secrets: &'a dyn Secrets,
    pub sessions: StoreSessions,
    pub agent: &'a dyn Fn(&On) -> Option<Result<Agent, String>>,
    pub now_on: &'a dyn Fn(&On) -> Option<String>,
}

enum Asked<'r> {
    Token,
    Privacy(Option<String>),
    Hide,
    Alone(Option<String>, Shows),
    Day,
    Page(Option<String>),
    Side,
    List(Option<ListName>),
    WhatChanged,
    Inbox,
    Seen,
    Found,
    Titles,
    Change,
    Capture,
    Note,
    Task(Option<PermanentId>),
    ChangeTask,
    Meeting,
    Undo,
    Evidence(Option<String>),
    Changes(Option<u64>),
    Unlocked,
    File(&'r str),
}

impl Asked<'_> {
    fn of(request: &Request) -> Asked<'_> {
        match request.path.as_str() {
            "/api/token" => Asked::Token,
            "/api/privacy" if request.method == "POST" => Asked::Hide,
            "/api/privacy" => Asked::Privacy(given(request, "page")),
            "/api/alone" => {
                let shows = Shows { notes: is_asked(request, "notes"), between: is_asked(request, "between") };
                Asked::Alone(given(request, "path"), shows)
            }
            "/api/day" => Asked::Day,
            "/api/page" => Asked::Page(given(request, "path")),
            "/api/side" => Asked::Side,
            "/api/list" => match given(request, "of") {
                Some(of) if of == WHAT_CHANGED => Asked::WhatChanged,
                Some(of) if of == INBOX => Asked::Inbox,
                of => Asked::List(of.and_then(|of| ListName::named(&of))),
            },
            "/api/seen" => Asked::Seen,
            "/api/find" => Asked::Found,
            "/api/titles" => Asked::Titles,
            "/api/change" => Asked::Change,
            "/api/capture" => Asked::Capture,
            "/api/inbox" => Asked::Note,
            "/api/task" if request.method == "POST" => Asked::ChangeTask,
            "/api/task" => Asked::Task(given(request, "id").and_then(|id| id.parse().ok())),
            "/api/meeting" => Asked::Meeting,
            "/api/undo" => Asked::Undo,
            "/api/evidence" => Asked::Evidence(given(request, "of")),
            "/api/changes" => Asked::Changes(request.query.as_deref().and_then(heard)),
            "/api/unlocked" => Asked::Unlocked,
            "/" => Asked::File(APP),
            path if path.ends_with(".md") => Asked::File(APP),
            path if is_a_screen(path) => Asked::File(APP),
            path => Asked::File(path.trim_start_matches('/')),
        }
    }

    fn is_asked_by(&self, method: &str) -> bool {
        match self {
            Asked::Token
            | Asked::Hide
            | Asked::Found
            | Asked::Titles
            | Asked::Change
            | Asked::Capture
            | Asked::Note
            | Asked::ChangeTask
            | Asked::Meeting
            | Asked::Undo
            | Asked::Seen => method == "POST",
            Asked::Day | Asked::Page(_) => ["GET", "POST"].contains(&method),
            Asked::Privacy(_)
            | Asked::Alone(..)
            | Asked::Side
            | Asked::List(_)
            | Asked::WhatChanged
            | Asked::Inbox
            | Asked::Task(_)
            | Asked::Evidence(_)
            | Asked::Changes(_)
            | Asked::Unlocked
            | Asked::File(_) => method == "GET",
        }
    }

    // D-076
    fn is_private(&self) -> bool {
        match self {
            Asked::Inbox | Asked::Titles | Asked::Note | Asked::Task(_) | Asked::ChangeTask | Asked::Evidence(_) => {
                true
            }
            Asked::List(list) => list.is_some_and(|list| !list.may_be_shown()),
            Asked::Token
            | Asked::Privacy(_)
            | Asked::Hide
            | Asked::Alone(..)
            | Asked::Day
            | Asked::Page(_)
            | Asked::Side
            | Asked::WhatChanged
            | Asked::Seen
            | Asked::Found
            | Asked::Change
            | Asked::Capture
            | Asked::Meeting
            | Asked::Undo
            | Asked::Changes(_)
            | Asked::Unlocked
            | Asked::File(_) => false,
        }
    }
}

fn is_a_screen(path: &str) -> bool {
    path.strip_prefix('/').is_some_and(|under| ["lists/", TASKS_AT].iter().any(|screens| under.starts_with(screens)))
}

fn given(request: &Request, name: &str) -> Option<String> {
    let query = request.query.as_deref()?;
    parse(query.as_bytes()).find(|(given, _)| given == name).map(|(_, value)| value.into_owned())
}

fn is_asked(request: &Request, name: &str) -> bool {
    given(request, name).as_deref() == Some("true")
}

fn size(request: &Request) -> Option<Size> {
    Size::of(&given(request, "cols")?, &given(request, "rows")?)
}

fn heard(query: &str) -> Option<u64> {
    query.strip_prefix("since=")?.parse().ok()
}

fn asked_since(request: &Request) -> Result<Option<Since>, Status> {
    let is_given = request.method == "POST";
    is_given.then(|| serde_json::from_slice(&request.body)).transpose().map_err(|_| Status::Unreadable)
}

fn shown(request: &Request, was: Option<Since>, drawn: Option<Drawn>, is_hidden: bool) -> Answer {
    let is_followed = request.method == "POST" || matches!(Asked::of(request), Asked::Page(_));
    match (was, drawn) {
        (_, None) => Answer::no(Status::NotFound),
        (None, Some(drawn)) if is_followed => Answer::json(&Followed::opened(drawn), is_hidden),
        (None, Some(drawn)) => Answer::json(&drawn.now, is_hidden),
        (Some(was), Some(drawn)) => Answer::json(&Followed::since(was, drawn.now), is_hidden),
    }
}

impl App for Site<'_> {
    fn takes_a_body(&self, head: &Request) -> bool {
        head.method == "POST"
            && matches!(
                Asked::of(head),
                Asked::Day
                    | Asked::Hide
                    | Asked::Page(_)
                    | Asked::Found
                    | Asked::Titles
                    | Asked::Change
                    | Asked::Capture
                    | Asked::Note
                    | Asked::ChangeTask
                    | Asked::Meeting
                    | Asked::Undo
                    | Asked::Seen
            )
            && self.door.is_ours(head)
            && self.door.admits(head)
    }

    fn answer(&mut self, request: &Request) -> Reply {
        if let Some(protocols) = &request.opens {
            return self.stream(request, protocols).unwrap_or_else(|no| Reply::Answer(Answer::no(no)));
        }
        if [START, END, MOVE].contains(&request.path.as_str()) {
            return self.of_a_session(request).unwrap_or_else(|no| Reply::Answer(Answer::no(no)));
        }
        self.asked(request).unwrap_or_else(|no| Reply::Answer(Answer::no(no)))
    }

    fn changed(&mut self) {
        if self.news.is_followed() {
            self.news.hears((self.read)());
        }
    }
}

impl Site<'_> {
    fn of_a_session(&self, request: &Request) -> Result<Reply, Status> {
        if !self.door.is_ours(request) {
            return Err(Status::Refused);
        }
        if request.method != "POST" {
            return Err(Status::WrongMethod);
        }
        if !self.door.admits(request) {
            return Err(Status::Refused);
        }
        if self.curtain.is_drawn() {
            return Err(Status::NotFound);
        }
        let (before, hidden) = (self.curtain.now(), self.curtain.clone());
        let asked = |name: &str| given(request, name).ok_or(Status::NotFound);
        let settle = match request.path.as_str() {
            END => self.sessions.end(asked("at")?),
            MOVE => {
                let to = On::named(&asked("to")?);
                let told = (self.now_on)(&to).ok_or(Status::NotFound)?;
                self.sessions.moves(asked("at")?, to, told)
            }
            _ => return self.start(request, &On::named(&asked("from")?)),
        };
        Ok(Reply::Later(Box::new(move || {
            let settled = settle().filter(|_| before.still_holds());
            let told = |settled| Answer::json(&settled, hidden.is_drawn());
            Reply::Answer(settled.map_or_else(|| Answer::no(Status::NotFound), told))
        })))
    }

    fn start(&self, request: &Request, on: &On) -> Result<Reply, Status> {
        let size = size(request).ok_or(Status::NotFound)?;
        let start = self.sessions.start((self.agent)(on).ok_or(Status::NotFound)?, on, size);
        let hidden = self.curtain.clone();
        Ok(Reply::Later(Box::new(move || {
            let started = start();
            Reply::Answer(Answer::json(&started, hidden.is_drawn()))
        })))
    }

    fn stream(&self, request: &Request, protocols: &str) -> Result<Reply, Status> {
        if !self.door.is_ours(request) {
            return Err(Status::Refused);
        }
        let followed = match (request.method.as_str(), request.path.as_str()) {
            ("GET", "/api/sessions") => true,
            ("GET", START) => false,
            _ => return Err(Status::WrongMethod),
        };
        if !self.door.admits_stream(protocols) {
            return Err(Status::Refused);
        }
        if self.curtain.is_drawn() {
            return Err(Status::NotFound);
        }
        let before = self.curtain.now();
        if followed {
            return Ok(Reply::Stream(before.carries(self.sessions.follow())));
        }
        let (address, size) = given(request, "at").zip(size(request)).ok_or(Status::NotFound)?;
        let open = self.sessions.open(address, size);
        Ok(Reply::Later(Box::new(move || {
            let opened = open().map(|open| before.carries(open));
            opened.map_or_else(|| Reply::Answer(Answer::no(Status::NotFound)), Reply::Stream)
        })))
    }

    fn asked(&mut self, request: &Request) -> Result<Reply, Status> {
        if !self.door.is_ours(request) {
            return Err(Status::Refused);
        }
        let asked = Asked::of(request);
        if !asked.is_asked_by(&request.method) {
            return Err(Status::WrongMethod);
        }
        if !matches!(asked, Asked::Token | Asked::File(_)) && !self.door.admits(request) {
            return Err(Status::Refused);
        }
        let is_hidden = self.curtain.is_drawn();
        if is_hidden && asked.is_private() {
            return Err(Status::NotFound);
        }
        let sight = if is_hidden { Sight::Shared } else { Sight::Whole };
        let is_alone = is_hidden && is_asked(request, "alone");
        Ok(Reply::Answer(match asked {
            Asked::Token => {
                let token = self.door.exchange(request).ok_or(Status::Refused)?;
                Answer::json(&Token { token }, is_hidden)
            }
            Asked::Privacy(page) => {
                let meeting = page.is_some_and(|page| (self.is_meeting)(&page));
                Answer::json(&Privacy { hidden: is_hidden, meeting }, is_hidden)
            }
            Asked::Hide => match serde_json::from_slice(&request.body) {
                Ok(PrivacyAsked { hidden }) => {
                    self.hides(hidden);
                    Answer::json(&Privacy { hidden, meeting: false }, hidden)
                }
                Err(_) => Answer::no(Status::Unreadable),
            },
            Asked::Alone(path, shows) => {
                let alone = path.filter(|_| is_hidden).and_then(|path| (self.alone)(&path, shows));
                self.says(&alone.ok_or(Status::NotFound)?)
            }
            Asked::Day => self.shows(request, |site| Some((site.day)(sight).into()))?,
            Asked::Page(path) => self.shows(request, |site| path.and_then(|path| (site.page)(sight, &path)))?,
            Asked::Side => self.says(&(self.side)(sight)),
            Asked::List(list) => self.shows(request, |site| list.map(|list| (site.list)(sight, list).into()))?,
            Asked::WhatChanged => self.shows(request, |site| (site.changed)(sight).map(Drawn::from))?,
            Asked::Inbox => self.shows(request, |site| Some((site.inbox)().into()))?,
            Asked::Seen => match serde_json::from_slice(&request.body) {
                Ok(asked) => {
                    (self.sees)(sight, &asked);
                    let step = self.made();
                    self.says(&SeenKept { step })
                }
                Err(_) => Answer::no(Status::Unreadable),
            },
            Asked::Found => match serde_json::from_slice(&request.body) {
                Ok(Sought { words, among }) => self.says(&(self.find)(sight, &words, among)),
                Err(_) => Answer::no(Status::Unreadable),
            },
            Asked::Titles => match serde_json::from_slice(&request.body) {
                Ok(TitlesAsked { pages }) => self.says(&(self.titles)(&pages)),
                Err(_) => Answer::no(Status::Unreadable),
            },
            Asked::Change => {
                let asked = serde_json::from_slice::<ChangeAsked>(&request.body).ok();
                let asked = asked.and_then(|asked| Some((asked.path, asked.change.chosen()?)));
                let change = self.change;
                self.makes(Of::Page, sight, asked, |(path, chosen)| change(sight, &path, chosen))
            }
            Asked::Capture => {
                let capture = self.capture;
                self.makes(Of::Private, sight, CaptureAsked::read(&request.body), |asked| capture(sight, &asked))
            }
            Asked::Note => {
                let file_note = self.file_note;
                self.makes(Of::Private, sight, NoteAsked::read(&request.body), |asked| file_note(&asked))
            }
            Asked::Task(id) => self.shows(request, |site| id.and_then(|id| (site.task)(&id)).map(Drawn::from))?,
            Asked::ChangeTask => {
                let change_task = self.change_task;
                self.makes(Of::Private, sight, TaskAsked::read(&request.body), |asked| change_task(&asked))
            }
            Asked::Meeting => {
                let meeting = self.meeting;
                let asked = MeetingAsked::read(&request.body);
                let path = asked.as_ref().map(|(path, _)| path.clone()).unwrap_or_default();
                let sight = if is_alone { Sight::Alone(&path) } else { sight };
                self.makes(Of::Meeting, sight, asked, |(path, change)| meeting(sight, &path, &change))
            }
            Asked::Undo => match serde_json::from_slice(&request.body) {
                Ok(UndoAsked { undo }) => self.takes_back(&undo, is_alone),
                Err(_) => Answer::no(Status::Unreadable),
            },
            Asked::Evidence(of) => self.says(&of.and_then(|of| (self.evidence)(&of)).ok_or(Status::NotFound)?),
            Asked::Changes(heard) => match self.news.since(heard) {
                Some(changes) => self.says(&self.told(changes)),
                None => return Ok(Reply::Held),
            },
            Asked::Unlocked => match (self.unlocking)() {
                Some(ends) => {
                    return Ok(Reply::Later(Box::new(move || Reply::Answer(unlocked(ends(), is_hidden)))));
                }
                None => unlocked(None, is_hidden),
            },
            Asked::File(path) => Answer::file((self.file)(path).ok_or(Status::NotFound)?, path),
        }))
    }
}

impl<'a> Site<'a> {
    fn says<T: Serialize + Shareable>(&self, value: &T) -> Answer {
        Answer::json(value, self.curtain.is_drawn())
    }

    fn hides(&mut self, is_hidden: bool) {
        if self.curtain.turns(is_hidden) {
            self.news.turns();
            (self.turned)();
        }
    }

    fn takes_back(&mut self, undo: &str, is_alone: bool) -> Answer {
        let is_hidden = self.curtain.is_drawn();
        let made = self.undos.of(undo).filter(|_| is_hidden).map(|(of, path)| (of, path.to_owned()));
        let sight = match &made {
            _ if !is_hidden => Sight::Whole,
            Some((Of::Page, path)) if !is_alone && (self.is_shown)(path) => Sight::Shared,
            Some((Of::Meeting, path)) if is_alone && (self.is_meeting)(path) => Sight::Alone(path),
            _ => return self.writes(Sight::Shared, |_| Written::spent()),
        };
        self.writes(sight, |site| site.undos.undone(undo))
    }

    fn shows(&mut self, request: &Request, draw: impl FnOnce(&Self) -> Option<Drawn>) -> Result<Answer, Status> {
        let is_hidden = self.curtain.is_drawn();
        let mut since = asked_since(request)?.filter(|_| is_asked(request, "hidden") == is_hidden);
        let drawn = draw(self);
        if let Some(Since { own: own @ Some(_), .. }) = &mut since {
            self.changed();
            own.take_if(|own| own.at != self.news.now());
        }
        Ok(shown(request, since, drawn, is_hidden))
    }

    fn makes<T>(&mut self, of: Of, sight: Sight<'_>, asked: Option<T>, make: impl FnOnce(T) -> Outcome<'a>) -> Answer {
        let Some(asked) = asked else { return Answer::no(Status::Unreadable) };
        self.writes(sight, |site| site.undos.made(of, site.secrets, || make(asked)))
    }

    fn told(&self, changes: Changes) -> Changes {
        let hidden = self.curtain.is_drawn();
        let pages = match changes.pages {
            pages if pages.is_empty() || (self.is_shut)() => Vec::new(),
            pages if hidden => (self.shown_of)(pages),
            pages => pages,
        };
        Changes { pages, hidden, ..changes }
    }

    fn made(&mut self) -> Option<OwnStep> {
        let wrote = (self.wrote)();
        if self.news.is_followed() {
            self.news.makes((self.read)(), &wrote)
        } else {
            Some(OwnStep { from: self.news.now(), to: self.news.now() })
        }
    }

    fn writes(&mut self, sight: Sight<'_>, write: impl FnOnce(&mut Self) -> Written) -> Answer {
        let written = write(self);
        let written = match sight {
            Sight::Whole => written,
            sight => written.in_words(&|said| (self.in_words)(sight, said)),
        };
        let step = self.made();
        let is_gone = matches!(written, Written::Gone(_));
        let answer = self.says(&Answered::of(written, step));
        if is_gone { Answer { status: Status::NotFound, ..answer } } else { answer }
    }
}

fn unlocked(instead: Option<Screen>, is_hidden: bool) -> Answer {
    instead.map_or_else(Answer::nothing_yet, |screen| Answer::json(&screen, is_hidden))
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use super::*;
    use pinax_views::inbox::InboxWords;

    use crate::change::{Undo, Undone};
    use crate::ports::{CountedSecrets, HeldSessions, NoSpace, Said, Start};
    use crate::session::{Doing, Held, Message, Stream};

    const HERE: &str = "127.0.0.1:4000";

    fn request(method: &str, path: &str, secret: Option<&str>) -> Request {
        Request {
            method: method.to_owned(),
            path: path.to_owned(),
            query: None,
            host: Some(HERE.to_owned()),
            origin: None,
            fetched_from: None,
            authorization: secret.map(|secret| format!("Bearer {secret}")),
            opens: None,
            body: Vec::new(),
        }
    }

    struct Asking<'a>(Site<'a>);

    impl Asking<'_> {
        fn answer(&mut self, request: &Request) -> Answer {
            match self.0.answer(request) {
                Reply::Answer(answer) => answer,
                _ => panic!("expected an answer at once"),
            }
        }
    }

    fn index(path: &str) -> Option<File> {
        (path == "index.html").then(|| File { kind: "text/html".to_owned(), bytes: b"<html>" })
    }

    const STORE: &str = "/s/pinax";

    fn labels(all: &[(&str, &str)]) -> BTreeMap<String, String> {
        all.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect()
    }

    fn held() -> Arc<HeldSessions> {
        let session = |address: &str, own: &[(&str, &str)]| Held {
            address: address.to_owned(),
            program: "claude".to_owned(),
            title: String::new(),
            labels: labels(own),
            started: 0,
            doing: Doing::Waiting,
            attach: format!("hc attach {address}"),
        };
        let held = vec![
            session("t1", &[("pinax.store", STORE), ("pinax.page", "projects/a.md"), ("a", "b")]),
            session("t2", &[("pinax.store", "/s/pinax2")]),
            session("t3", &[]),
        ];
        Arc::new(HeldSessions { held: held.into(), ..HeldSessions::default() })
    }

    fn agent(on: &On) -> Option<Result<Agent, String>> {
        let page = on.page();
        let given = [("a", "b"), ("pinax.store", "/elsewhere"), ("pinax.page", "x.md")];
        if page == "bad.md" {
            return Some(Err("local.toml: a problem".to_owned()));
        }
        (page == "raw/a & b.md").then(|| {
            Ok(Agent {
                program: "claude".to_owned(),
                labels: given.map(|(name, value)| (name.to_owned(), value.to_owned())).to_vec(),
                environment: labels(&[("PINAX_PAGE", page)]),
            })
        })
    }

    fn made<'a>(path: Option<String>) -> Outcome<'a> {
        let undo: Undo<'a> = Box::new(|| Undone::Made("undone".to_owned()));
        Outcome::Made { said: "made".to_owned(), path, undo: Some(undo) }
    }

    fn change<'a>(_: Sight<'_>, page: &str, _: Chosen) -> Outcome<'a> {
        if page == "projects/a.md" { made(Some(page.to_owned())) } else { Outcome::Gone(format!("{page} is gone")) }
    }

    fn titles(pages: &BTreeSet<String>) -> Titles {
        let titles = pages.iter().map(|page| (page.clone(), format!("The page {page}"))).collect();
        Titles { titles, unread: BTreeSet::new() }
    }

    fn now_on(on: &On) -> Option<String> {
        let page = on.page();
        (page == "raw/a & b.md").then(|| format!("now on {page}"))
    }

    fn of(sessions: Arc<HeldSessions>) -> StoreSessions {
        StoreSessions::new(STORE.to_owned(), sessions, Arc::new(Err(NoSpace::NoProgram)))
    }

    fn unlocking() -> Option<UnlockEnds> {
        Some(Box::new(|| Some(Screen::still_unlocking())))
    }

    fn with_site(check: impl FnOnce(&mut Asking<'_>, &str, &Cell<usize>)) {
        let read = Cell::new(0);
        let day = |_: Sight<'_>| {
            read.set(read.get() + 1);
            Screen::locked(&["unlock"])
        };
        let door = Door::at(4000, &CountedSecrets::default()).expect("a door");
        let address = door.address();
        let key = address.strip_prefix("http://127.0.0.1:4000/#").expect("the served address");
        let page = |_: Sight<'_>, path: &str| {
            read.set(read.get() + 1);
            (path == "raw/a & b.md").then(|| Screen::absent(path, "make", "bring").into())
        };
        let store = || {
            let mut store = Reading::default();
            store.page(RelPath::new("projects/a.md").expect("a path"), &[read.get() as u8]);
            store
        };
        let news = News::from(Reading::default());
        let sessions = of(held());
        let side = |_: Sight<'_>| SideWords::shut();
        let list = |_: Sight<'_>, _| Screen::absent("list", "make", "bring");
        let (day, page) = (&day, &page);
        check(
            &mut Asking(Site {
                curtain: Curtain::default(),
                turned: Box::new(|| ()),
                is_meeting: &|_| false,
                shown_of: &|_| Vec::new(),
                is_shown: &|path| path == "projects/a.md",
                in_words: &|_, said| said.replace("made", "told"),
                alone: &|_, _| None,
                door,
                file: &index,
                unlocking: &unlocking,
                day,
                page,
                side: &side,
                list: &list,
                changed: &|_| None,
                sees: &|_, _| (),
                evidence: &|_| None,
                titles: &titles,
                find: &|_, words, _| FoundWords { note: Some(words.to_owned()), ..FoundWords::shut() },
                read: &store,
                news,
                is_shut: &|| false,
                wrote: &Wrote::default,
                change: &change,
                capture: &|_, _| made(None),
                file_note: &|_| made(None),
                inbox: &|| Screen::inbox(InboxWords::of(Vec::new())),
                task: &|_| None,
                change_task: &|_| Outcome::Already,
                meeting: &|_, _, _| Outcome::Already,
                undos: Undos::default(),
                secrets: &CountedSecrets::default(),
                sessions,
                agent: &agent,
                now_on: &now_on,
            }),
            key,
            &read,
        );
    }

    fn token(answer: &Answer) -> String {
        let said: serde_json::Value = serde_json::from_slice(&answer.body).expect("JSON");
        said["token"].as_str().expect("a token").to_owned()
    }

    fn now(reply: Reply) -> Reply {
        match reply {
            Reply::Later(later) => now(later()),
            reply => reply,
        }
    }

    fn answered(reply: Reply) -> Answer {
        match now(reply) {
            Reply::Answer(answer) => answer,
            _ => panic!("expected an answer, not a stream"),
        }
    }

    fn told(line: Stream) -> serde_json::Value {
        match line.gives.collect::<Vec<_>>().as_slice() {
            [Message::Text(text)] => serde_json::from_str(text).expect("JSON"),
            other => panic!("expected one text, not {other:?}"),
        }
    }

    #[test]
    fn the_key_works_once_and_its_token_opens_the_day() {
        with_site(|site, key, read| {
            let first = site.answer(&request("POST", "/api/token", Some(key)));
            let token = token(&first);
            assert_ne!(token, key);
            assert_eq!(site.answer(&request("POST", "/api/token", Some(key))).status, Status::Refused);
            assert_eq!(site.answer(&request("GET", "/api/day", Some(&token))).status, Status::Ok);
            assert_eq!(read.get(), 1);
        });
    }

    #[test]
    fn the_end_of_an_unlock_is_waited_for_with_the_token_alone_and_away_from_every_other_answer() {
        with_site(|site, key, read| {
            let token = token(&site.answer(&request("POST", "/api/token", Some(key))));
            for wrong in [None, Some(key)] {
                assert_eq!(site.answer(&request("GET", "/api/unlocked", wrong)).status, Status::Refused);
            }
            let ask = request("GET", "/api/unlocked", Some(&token));
            let waits = site.0.answer(&ask);
            assert!(matches!(waits, Reply::Later(_)));
            assert_eq!(site.answer(&request("GET", "/", None)).status, Status::Ok);
            let past: serde_json::Value = serde_json::from_slice(&answered(waits).body).expect("JSON");
            assert_eq!(past, serde_json::json!(Screen::still_unlocking()));
            site.0.unlocking = &|| Some(Box::new(|| None));
            assert_eq!(answered(site.0.answer(&ask)).status, Status::Nothing);
            site.0.unlocking = &|| None;
            assert_eq!(site.answer(&ask).status, Status::Nothing);
            assert_eq!(read.get(), 0);
        });
    }

    #[test]
    fn a_wrong_key_spends_nothing_and_neither_secret_stands_for_the_other() {
        with_site(|site, key, read| {
            for wrong in [None, Some(""), Some("x"), Some(&key[1..])] {
                assert_eq!(site.answer(&request("POST", "/api/token", wrong)).status, Status::Refused, "{wrong:?}");
                assert_eq!(site.answer(&request("GET", "/api/day", wrong)).status, Status::Refused, "{wrong:?}");
            }
            assert_eq!(site.answer(&request("GET", "/api/day", Some(key))).status, Status::Refused);
            let token = token(&site.answer(&request("POST", "/api/token", Some(key))));
            assert_eq!(site.answer(&request("POST", "/api/token", Some(&token))).status, Status::Refused);
            assert_eq!(read.get(), 0);
        });
    }

    #[test]
    fn another_host_or_origin_is_refused_everything_and_spends_no_key() {
        with_site(|site, key, read| {
            let elsewhere = |host: Option<&str>, origin: Option<&str>, method: &str, path: &str| Request {
                host: host.map(str::to_owned),
                origin: origin.map(str::to_owned),
                ..request(method, path, Some(key))
            };
            for (method, path) in [("GET", "/"), ("POST", "/api/token"), ("GET", "/api/day")] {
                for host in [None, Some(""), Some("127.0.0.1"), Some("localhost:4000"), Some("127.0.0.1:4000, x")] {
                    let answer = site.answer(&elsewhere(host, None, method, path));
                    assert_eq!(answer.status, Status::Refused, "{host:?} {path}");
                }
                for origin in ["null", "", "https://127.0.0.1:4000", "http://127.0.0.1:4001"] {
                    let answer = site.answer(&elsewhere(Some(HERE), Some(origin), method, path));
                    assert_eq!(answer.status, Status::Refused, "{origin} {path}");
                }
            }
            let own = elsewhere(Some(HERE), Some("http://127.0.0.1:4000"), "POST", "/api/token");
            assert_eq!(site.answer(&own).status, Status::Ok);
            assert_eq!(read.get(), 0);
        });
    }

    #[test]
    fn at_the_port_a_browser_leaves_out_the_host_is_the_one_it_sends() {
        let door = Door::at(80, &CountedSecrets::default()).expect("a door");
        assert!(door.address().starts_with("http://127.0.0.1:80/#"));
        let mut site = Asking(Site {
            curtain: Curtain::default(),
            turned: Box::new(|| ()),
            is_meeting: &|_| false,
            shown_of: &|_| Vec::new(),
            is_shown: &|path| path == "projects/a.md",
            in_words: &|_, said| said.replace("made", "told"),
            alone: &|_, _| None,
            changed: &|_| None,
            sees: &|_, _| (),
            door,
            file: &index,
            unlocking: &unlocking,
            day: &|_| Screen::absent("", "make", "bring"),
            page: &|_, _| None,
            side: &|_| SideWords::shut(),
            list: &|_, _| Screen::absent("", "make", "bring"),
            find: &|_, _, _| FoundWords::shut(),
            evidence: &|_| None,
            titles: &titles,
            read: &Reading::default,
            news: News::of_none_followed(),
            is_shut: &|| false,
            wrote: &Wrote::default,
            change: &change,
            capture: &|_, _| Outcome::Already,
            file_note: &|_| Outcome::Already,
            inbox: &|| Screen::absent("", "make", "bring"),
            task: &|_| None,
            change_task: &|_| Outcome::Already,
            meeting: &|_, _, _| Outcome::Already,
            undos: Undos::default(),
            secrets: &CountedSecrets::default(),
            sessions: of(held()),
            agent: &agent,
            now_on: &now_on,
        });
        for (host, origin, status) in [
            ("127.0.0.1", Some("http://127.0.0.1"), Status::Ok),
            ("127.0.0.1", None, Status::Ok),
            ("127.0.0.1", Some("http://127.0.0.1:81"), Status::Refused),
            ("localhost", None, Status::Refused),
        ] {
            let asked =
                Request { host: Some(host.to_owned()), origin: origin.map(str::to_owned), ..request("GET", "/", None) };
            assert_eq!(site.answer(&asked).status, status, "{host} {origin:?}");
        }
    }

    #[test]
    fn changes_are_held_until_there_are_some_and_told_to_the_token_alone() {
        with_site(|asking, key, _| {
            let since = |heard: Option<&str>, secret: Option<&str>| Request {
                query: heard.map(str::to_owned),
                ..request("GET", "/api/changes", secret)
            };
            let token = token(&asking.answer(&request("POST", "/api/token", Some(key))));
            let first = asking.answer(&since(None, Some(&token)));
            let nothing = Changes { at: 0, followed: true, hidden: false, pages: Vec::new() };
            assert_eq!(first.body, Answer::json(&nothing, false).body);
            assert!(matches!(asking.0.answer(&since(Some("since=0"), Some(&token))), Reply::Held));
            for wrong in [None, Some(key)] {
                assert_eq!(asking.answer(&since(Some("since=0"), wrong)).status, Status::Refused);
            }
            let elsewhere = Request { origin: Some("null".to_owned()), ..since(Some("since=0"), Some(&token)) };
            assert_eq!(asking.answer(&elsewhere).status, Status::Refused);
            let posted = Request { method: "POST".to_owned(), ..since(Some("since=0"), Some(&token)) };
            assert_eq!(asking.answer(&posted).status, Status::WrongMethod);
            asking.0.changed();
            let told = asking.answer(&since(Some("since=0"), Some(&token)));
            let said: serde_json::Value = serde_json::from_slice(&told.body).expect("JSON");
            assert_eq!(
                said,
                serde_json::json!({"at": 1, "followed": true, "hidden": false, "pages": [{"path": "projects/a.md", "gone": false, "at": 1}]})
            );
            assert!(matches!(asking.0.answer(&since(Some("since=1"), Some(&token))), Reply::Held));
            asking.0.news = News::of_none_followed();
            asking.0.changed();
            let not_followed = asking.answer(&since(None, Some(&token)));
            let said: serde_json::Value = serde_json::from_slice(&not_followed.body).expect("JSON");
            assert_eq!(said, serde_json::json!({"at": 0, "followed": false, "hidden": false, "pages": []}));
            assert!(matches!(asking.0.answer(&since(Some("since=0"), Some(&token))), Reply::Held));
        });
    }

    #[test]
    fn a_screen_given_as_it_was_shown_is_answered_with_what_changed_and_one_not_understood_is_refused() {
        with_site(|asking, key, read| {
            let token = token(&asking.answer(&request("POST", "/api/token", Some(key))));
            let given = |body: &str| Request { body: body.into(), ..request("POST", "/api/day", Some(&token)) };
            let answer = asking.answer(&given(
                &serde_json::json!({"was": Screen::absent("none", "make", "bring"), "own": null}).to_string(),
            ));
            let said: serde_json::Value = serde_json::from_slice(&answer.body).expect("JSON");
            assert_eq!(
                said,
                serde_json::json!({"now": Screen::locked(&["unlock"]), "marked": null, "was": null, "uncompared": null})
            );
            assert_eq!(asking.answer(&given("{}")).status, Status::Unreadable);
            assert!(asking.0.takes_a_body(&given("")));
            for refused in [
                request("POST", "/api/day", Some(key)),
                request("POST", "/api/token", Some(&token)),
                request("GET", "/api/day", Some(&token)),
                Request { origin: Some("null".to_owned()), ..given("") },
            ] {
                assert!(!asking.0.takes_a_body(&refused), "{refused:?}");
            }
            assert_eq!(read.get(), 1);
        });
    }

    #[test]
    fn what_is_typed_to_find_a_page_is_read_from_the_body_of_the_token_s_own_request_alone() {
        with_site(|asking, key, _| {
            let token = token(&asking.answer(&request("POST", "/api/token", Some(key))));
            let typed = |secret: &str, body: &str| Request {
                body: body.into(),
                query: Some("words=route".to_owned()),
                ..request("POST", "/api/find", Some(secret))
            };
            assert!(asking.0.takes_a_body(&typed(&token, "")) && !asking.0.takes_a_body(&typed(key, "")));
            let answer = asking.answer(&typed(&token, "{\"words\": \"café\", \"among\": \"all\"}"));
            let said: serde_json::Value = serde_json::from_slice(&answer.body).expect("JSON");
            assert_eq!(said, serde_json::json!({"heading": null, "rows": [], "note": "café", "none": false}));
            assert_eq!(asking.answer(&typed(&token, "")).status, Status::Unreadable);
            assert_eq!(asking.answer(&typed(key, "{\"words\": \"café\", \"among\": \"all\"}")).status, Status::Refused);
            assert_eq!(asking.answer(&request("GET", "/api/find", Some(&token))).status, Status::WrongMethod);
        });
    }

    #[test]
    fn the_titles_of_the_pages_of_sessions_are_asked_for_in_the_body_of_the_token_s_own_request() {
        with_site(|asking, key, _| {
            let token = token(&asking.answer(&request("POST", "/api/token", Some(key))));
            let asked = |secret: &str, body: &str| Request {
                body: body.into(),
                ..request("POST", "/api/titles", Some(secret))
            };
            assert!(asking.0.takes_a_body(&asked(&token, "")) && !asking.0.takes_a_body(&asked(key, "")));
            let answer = asking.answer(&asked(&token, "{\"pages\": [\"a.md\"]}"));
            let said: serde_json::Value = serde_json::from_slice(&answer.body).expect("JSON");
            assert_eq!(said, serde_json::json!({"titles": {"a.md": "The page a.md"}, "unread": []}));
            assert_eq!(asking.answer(&asked(&token, "")).status, Status::Unreadable);
            assert_eq!(asking.answer(&asked(key, "{\"pages\": []}")).status, Status::Refused);
            assert_eq!(asking.answer(&request("GET", "/api/titles", Some(&token))).status, Status::WrongMethod);
        });
    }

    #[test]
    fn a_change_and_its_undoing_are_asked_with_the_token_and_told_with_when_the_store_changed() {
        with_site(|asking, key, _| {
            let token = token(&asking.answer(&request("POST", "/api/token", Some(key))));
            let ask = |path: &str, secret: &str, body: &serde_json::Value| Request {
                body: body.to_string().into(),
                ..request("POST", path, Some(secret))
            };
            let moves =
                |path: &str| serde_json::json!({"path": path, "change": {"due": {"was": null, "to": "2026-12-20"}}});
            let own = ask("/api/change", &token, &moves("projects/a.md"));
            assert!(asking.0.takes_a_body(&own));
            let elsewhere = Request { fetched_from: Some("cross-site".to_owned()), ..own.clone() };
            for refused in [ask("/api/change", key, &moves("projects/a.md")), elsewhere] {
                assert!(!asking.0.takes_a_body(&refused));
                assert_eq!(asking.answer(&refused).status, Status::Refused);
            }
            let from_here = Request { fetched_from: Some("same-origin".to_owned()), ..own };
            let read = |answer: Answer| serde_json::from_slice::<serde_json::Value>(&answer.body).expect("JSON");
            let made = read(asking.answer(&from_here));
            let undo = made["made"]["undo"].as_str().expect("an undo").to_owned();
            assert_eq!(
                made,
                serde_json::json!({"made": {"said": "made", "path": "projects/a.md", "step": null, "undo": undo}})
            );
            let undone = read(asking.answer(&ask("/api/undo", &token, &serde_json::json!({"undo": undo}))));
            assert_eq!(undone["made"]["said"], "undone");
            assert_eq!(undone["made"]["step"], serde_json::json!({"from": 1, "to": 1}));
            let none = asking.answer(&ask("/api/change", &token, &moves("projects/b.md")));
            assert_eq!(none.status, Status::NotFound);
            assert_eq!(read(none)["stopped"]["said"], "projects/b.md is gone");
            for (path, body) in [
                ("/api/change", serde_json::json!({"path": "projects/a.md"})),
                (
                    "/api/change",
                    serde_json::json!({"path": "projects/a.md", "change": {"due": {"was": null, "to": "soon"}}}),
                ),
                ("/api/undo", serde_json::json!({})),
            ] {
                assert_eq!(asking.answer(&ask(path, &token, &body)).status, Status::Unreadable, "{body}");
            }
            assert_eq!(asking.answer(&request("GET", "/api/change", Some(&token))).status, Status::WrongMethod);
        });
    }

    #[test]
    fn a_path_that_is_empty_or_starts_with_no_slash_is_no_screen_and_ends_nothing() {
        for path in ["", "tasks/", "é"] {
            assert!(matches!(Asked::of(&request("CONNECT", path, None)), Asked::File(_)), "{path:?}");
            assert!(!is_a_screen(path), "{path:?}");
        }
        assert!(is_a_screen("/tasks/x") && is_a_screen("/lists/goals"));
    }

    #[test]
    fn a_page_is_answered_by_its_path_and_only_with_the_token() {
        with_site(|site, key, read| {
            let asking = |query: Option<&str>, secret: Option<&str>| Request {
                query: query.map(str::to_owned),
                ..request("GET", "/api/page", secret)
            };
            let there = Some("path=raw/a%20%26%20b.md");
            for wrong in [None, Some(""), Some(key)] {
                assert_eq!(site.answer(&asking(there, wrong)).status, Status::Refused);
            }
            assert_eq!(read.get(), 0);
            let token = token(&site.answer(&request("POST", "/api/token", Some(key))));
            let answer = site.answer(&asking(there, Some(&token)));
            let said: serde_json::Value = serde_json::from_slice(&answer.body).expect("JSON");
            assert_eq!(
                (answer.status, said),
                (
                    Status::Ok,
                    serde_json::json!(Followed::opened(Screen::absent("raw/a & b.md", "make", "bring").into()))
                )
            );
            for none in [None, Some(""), Some("path="), Some("raw/a & b.md"), Some("path=%ff.md"), Some("path=x.md")] {
                assert_eq!(site.answer(&asking(none, Some(&token))), Answer::no(Status::NotFound), "{none:?}");
            }
            for address in ["/raw/a%20b.md", "/x.md", "/..%2Fx.md"] {
                let shell = site.answer(&request("GET", address, None));
                assert_eq!((shell.status, shell.body.as_ref()), (Status::Ok, &b"<html>"[..]), "{address}");
            }
        });
    }

    #[test]
    fn a_stream_opens_with_the_token_for_a_session_of_the_store_alone() {
        with_site(|site, key, _| {
            let sessions = held();
            site.0.sessions = of(sessions.clone());
            let token = token(&site.answer(&request("POST", "/api/token", Some(key))));
            let opened = |site: &mut Asking<'_>, path: &str, query: &str, protocols: &str| {
                let query = Some(query.to_owned());
                now(site.0.answer(&Request { query, opens: Some(protocols.to_owned()), ..request("GET", path, None) }))
            };
            let offered = format!("pinax, {token}");
            let refusal = |reply: Reply| match reply {
                Reply::Answer(answer) => answer.status,
                _ => Status::Ok,
            };
            for wrong in ["", "pinax", "pinax, ", &token, &format!("other, {token}"), &format!("pinax, {key}")] {
                for (path, query) in [("/api/sessions", ""), ("/api/session", "at=t1&cols=80&rows=24")] {
                    assert_eq!(refusal(opened(site, path, query, wrong)), Status::Refused, "{wrong:?} {path}");
                }
            }
            for none in ["at=t2&cols=80&rows=24", "at=t3&cols=80&rows=24", "at=t9&cols=80&rows=24", "at=t1", ""] {
                assert_eq!(refusal(opened(site, "/api/session", none, &offered)), Status::NotFound, "{none}");
            }
            assert_eq!(refusal(opened(site, "/api/day", "", &offered)), Status::WrongMethod);
            let bare =
                Request { query: Some("at=t1&cols=80&rows=24".to_owned()), ..request("GET", "/api/session", None) };
            assert_eq!(refusal(site.0.answer(&bare)), Status::WrongMethod);

            let Reply::Stream(open) = opened(site, "/api/session", "at=t1&cols=80&rows=24", &offered) else {
                panic!("a stream");
            };
            let mut line = open();
            assert_eq!(line.gives.collect::<Vec<_>>(), [Message::Bytes(b"t1".to_vec())]);
            (line.takes)(Message::Bytes(b"\x1b".to_vec()));
            (line.takes)(Message::Text("what".to_owned()));
            (line.takes)(Message::Text("took 2".to_owned()));
            assert_eq!(*sessions.said.lock().expect("one thread"), [Said::Typed(b"\x1b".to_vec()), Said::Took(2)]);

            let Reply::Stream(follow) = opened(site, "/api/sessions", "", &offered) else { panic!("a stream") };
            let shown = serde_json::json!({"sessions": [{
                "address": "t1", "page": "projects/a.md", "name": "Claude Code", "program": "Claude Code", "state": "Waiting for you", "attach": "hc attach t1",
                "outside": null
            }]});
            assert_eq!(told(follow()), shown);
            site.0.sessions = of(Arc::new(HeldSessions { missing: Some("no hc".into()), ..HeldSessions::default() }));
            let Reply::Stream(follow) = opened(site, "/api/sessions", "", &offered) else { panic!("a stream") };
            assert_eq!(told(follow()), serde_json::json!({"missing": "no hc"}));
        });
    }

    #[test]
    fn a_session_starts_from_a_page_there_is_with_the_store_s_own_label_over_any_other() {
        with_site(|site, key, _| {
            let sessions = held();
            site.0.sessions = of(sessions.clone());
            let start = |query: &str, secret: Option<&str>| Request {
                query: Some(query.to_owned()),
                ..request("POST", "/api/session", secret)
            };
            let there = "from=raw/a%20%26%20b.md&cols=90&rows=30";
            assert_eq!(answered(site.0.answer(&start(there, Some(key)))).status, Status::Refused);
            let token = token(&site.answer(&request("POST", "/api/token", Some(key))));
            for none in ["from=x.md&cols=90&rows=30", "from=raw/a%20%26%20b.md", "cols=90&rows=30"] {
                assert_eq!(answered(site.0.answer(&start(none, Some(&token)))).status, Status::NotFound, "{none}");
            }
            let bad = answered(site.0.answer(&start("from=bad.md&cols=90&rows=30", Some(&token))));
            let said: serde_json::Value = serde_json::from_slice(&bad.body).expect("JSON");
            assert_eq!(said, serde_json::json!({"failed": "No session was started: local.toml: a problem"}));
            assert_eq!(*sessions.started.lock().expect("one thread"), []);
            let reply = site.0.answer(&start(there, Some(&token)));
            assert_eq!(*sessions.started.lock().expect("one thread"), [], "hc was asked before the next request");
            let answer = answered(reply);
            let said: serde_json::Value = serde_json::from_slice(&answer.body).expect("JSON");
            assert_eq!(said, serde_json::json!({"session": "t1"}));
            let started = Start {
                program: "claude".to_owned(),
                folder: STORE.to_owned(),
                environment: labels(&[("PINAX_PAGE", "raw/a & b.md")]),
                labels: labels(&[("a", "b"), ("pinax.store", STORE), ("pinax.page", "raw/a & b.md")]),
                size: Size { cols: 90, rows: 30 },
            };
            assert_eq!(*sessions.started.lock().expect("one thread"), [started]);
        });
    }

    #[test]
    fn a_session_is_moved_and_ended_by_the_token_s_own_request_and_only_to_a_page_there_is() {
        with_site(|site, key, _| {
            let sessions = held();
            site.0.sessions = of(sessions.clone());
            let ask = |path: &str, query: &str, secret: &str| Request {
                query: Some(query.to_owned()),
                ..request("POST", path, Some(secret))
            };
            let token = token(&site.answer(&request("POST", "/api/token", Some(key))));
            let (end, moves) = ("/api/session/end", "/api/session/page");
            let there = "at=t1&to=raw/a%20%26%20b.md";
            for (path, query) in [(end, "at=t1"), (moves, there)] {
                assert_eq!(answered(site.0.answer(&ask(path, query, key))).status, Status::Refused);
                let read = Request { method: "GET".to_owned(), ..ask(path, query, &token) };
                assert_eq!(answered(site.0.answer(&read)).status, Status::WrongMethod);
            }
            for (path, query) in [(end, ""), (end, "at=t2"), (moves, "at=t1&to=x.md"), (moves, "to=raw/a%20%26%20b.md")]
            {
                assert_eq!(answered(site.0.answer(&ask(path, query, &token))).status, Status::NotFound, "{query}");
            }
            assert_eq!(*sessions.told.lock().expect("one thread"), Vec::<String>::new());
            for (path, query) in [(moves, there), (end, "at=t1")] {
                assert_eq!(answered(site.0.answer(&ask(path, query, &token))).body.trim_ascii_end(), b"\"done\"");
            }
            assert_eq!(*sessions.told.lock().expect("one thread"), ["t1: now on raw/a & b.md"]);
        });
    }

    #[test]
    fn the_app_s_files_need_no_token_and_what_is_not_there_is_not_found() {
        with_site(|site, _, _| {
            let page = site.answer(&request("GET", "/", None));
            assert_eq!(
                (page.status, page.kind.as_ref(), page.body.as_ref()),
                (Status::Ok, "text/html", &b"<html>"[..])
            );
            assert_eq!(site.answer(&request("GET", "/x.js", None)).status, Status::NotFound);
            assert_eq!(site.answer(&request("POST", "/", None)).status, Status::WrongMethod);
            assert_eq!(site.answer(&request("GET", "/api/token", None)).status, Status::WrongMethod);
        });
    }

    #[test]
    fn while_it_is_hidden_what_is_private_is_not_answered_even_when_a_view_would_give_it() {
        with_site(|site, key, _| {
            let mut asked = |method: &str, path: &str, query: Option<&str>, body: &str| {
                let query = query.map(str::to_owned);
                let request = Request { query, body: body.as_bytes().to_vec(), ..request(method, path, Some(key)) };
                site.answer(&request)
            };
            let token = asked("POST", "/api/token", None, "").body;
            let token: serde_json::Value = serde_json::from_slice(&token).expect("a token");
            let token = token["token"].as_str().expect("a token").to_owned();
            let mut asked = |method: &str, path: &str, query: Option<&str>, body: &str| {
                let query = query.map(str::to_owned);
                let request = Request { query, body: body.as_bytes().to_vec(), ..request(method, path, Some(&token)) };
                site.answer(&request)
            };
            let private = [
                ("GET", "/api/list", Some("of=inbox"), ""),
                ("GET", "/api/side", None, ""),
                ("POST", "/api/titles", None, r#"{"pages":["projects/a.md"]}"#),
            ];
            for (method, path, query, body) in private {
                let answer = asked(method, path, query, body);
                assert_ne!(answer.status, Status::NotFound, "{path} is answered while nothing is hidden");
            }
            assert_eq!(asked("POST", "/api/privacy", None, r#"{"hidden":true}"#).status, Status::Ok);
            for (method, path, query, body) in private {
                assert_eq!(asked(method, path, query, body), Answer::no(Status::NotFound), "{path}");
            }
            let change = r#"{"path":"projects/a.md","change":{"focus":{"was":false,"to":true}}}"#;
            let made = asked("POST", "/api/change", None, change);
            assert!(String::from_utf8_lossy(&made.body).contains("\"said\": \"told\""), "what is said is read again");
        });
    }
}
