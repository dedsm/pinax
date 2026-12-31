use pinax_views::changed::ChangedWords;
use pinax_views::day_text::PageWords;
use pinax_views::find::FoundWords;
use pinax_views::inbox::InboxWords;
use pinax_views::reports::ReportsWords;
use pinax_views::task_text::TasksWords;
use pinax_views::work::{ListWords, SideWords};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::changed::{self, SeenAsked, SeenKept};
use crate::computer::{
    self, ComputerWords, DailyAsked, DailyTold, LookTold, NextTold, PlanTold, PutTold, RetryTold, SyncTold, ToldAsked,
};
use crate::day::{self, DayMark};
use crate::find::{self, Sought};
use crate::inbox::{self, CaptureAsked, NoteAsked};
use crate::lists;
use crate::meetings::{self, MeetingAsked, Shows};
use crate::page::{self, AloneShown, PageScreen};
use crate::privacy::{self, Privacy, PrivacyAsked};
use crate::reports::{self, ReportDone, ReportsAsked, ReportsClosed};
use crate::reviews::{self, Lines};
use crate::sessions::{self, Listed, Settled, Started, Titles, TitlesAsked};
use crate::shared::answer::{Answer, App, File, Reply, Request, Status};
use crate::shared::asks::{Asked, Offer, Streams};
use crate::shared::changes::Changes;
use crate::shared::closed::{Closed, Shut};
use crate::shared::curtain::{Shareable, Sight};
use crate::shared::door::Token;
use crate::shared::following::{Followed, Follows, Since};
use crate::shared::run::Run;
use crate::shared::saving::{Answered, UndoAsked};
use crate::start::{
    self, Begins, BringAsked, Brought, ConnectAsked, Connections, Copied, CopyAsked, Made, MakeAsked, OpenAsked,
    Opened, PlaceAsked, Settled as Placed, WeighAsked, Weighed, Words,
};
use crate::tasks::{self, TaskAsked, TaskScreen};
use crate::work::{self, ChangeAsked, MilestoneAsked};

const APP: &str = "index.html";

pub struct Features<'a> {
    pub changed: changed::Asks<'a, Screen>,
    pub computer: computer::Asks<'a, Screen>,
    pub day: day::Asks<'a, Screen>,
    pub find: find::Asks<'a>,
    pub inbox: inbox::Asks<'a, Screen>,
    pub lists: lists::Asks<'a, Screen>,
    pub meetings: meetings::Asks<'a>,
    pub page: page::Asks<'a, Screen>,
    pub privacy: privacy::Asks,
    pub reports: reports::Asks<'a, Screen>,
    pub reviews: reviews::Asks<'a>,
    pub sessions: sessions::Asks<'a>,
    pub start: start::Asks<'a>,
    pub tasks: tasks::Asks<'a, Screen>,
    pub work: work::Asks<'a>,
}

impl<'a> Features<'a> {
    fn offers(&self, request: &Request) -> Option<Offer<'_, 'a>> {
        let Features {
            changed,
            computer,
            day,
            find,
            inbox,
            lists,
            meetings,
            page,
            privacy,
            reports,
            reviews,
            sessions,
            start,
            tasks,
            work,
        } = self;
        (changed.offers(request))
            .or_else(|| computer.offers(request))
            .or_else(|| day.offers(request))
            .or_else(|| find.offers(request))
            .or_else(|| inbox.offers(request))
            .or_else(|| lists.offers(request))
            .or_else(|| meetings.offers(request))
            .or_else(|| page.offers(request))
            .or_else(|| privacy.offers(request))
            .or_else(|| reports.offers(request))
            .or_else(|| reviews.offers(request))
            .or_else(|| sessions.offers(request))
            .or_else(|| start.offers(request))
            .or_else(|| tasks.offers(request))
            .or_else(|| work.offers(request))
    }

    fn streams(&self, request: &Request) -> Option<Streams<'_>> {
        self.sessions.streams(request)
    }
}

fn is_a_place(path: &str) -> bool {
    path == "/"
        || computer::is_a_place(path)
        || page::is_a_place(path)
        || lists::is_a_place(path)
        || reports::is_a_place(path)
        || tasks::is_a_place(path)
}

type Serves<'a> = dyn Fn(&str) -> Option<File> + 'a;

pub struct Site<'a> {
    pub run: Run<'a>,
    pub features: Features<'a>,
    pub file: Box<Serves<'a>>,
}

fn offers<'o, 'a>(features: &'o Features<'a>, request: &Request) -> Option<Offer<'o, 'a>> {
    Run::offers::<Screen>(request).or_else(|| features.offers(request))
}

impl Site<'_> {
    fn streams(&self, request: &Request, protocols: &str) -> Result<Reply, Status> {
        if !self.run.door.is_ours(request) {
            return Err(Status::Refused);
        }
        let opens = self.features.streams(request).ok_or(Status::WrongMethod)?;
        if !self.run.door.admits_stream(protocols) {
            return Err(Status::Refused);
        }
        if self.run.curtain.is_drawn() {
            return Err(Status::NotFound);
        }
        opens(self.run.curtain.now())
    }

    fn answers(&mut self, request: &Request) -> Result<Reply, Status> {
        if !self.run.door.is_ours(request) {
            return Err(Status::Refused);
        }
        let Some(offer) = offers(&self.features, request) else {
            return self.gives_a_file(request);
        };
        if !offer.is_asked_by(&request.method) {
            return Err(Status::WrongMethod);
        }
        if offer.needs_the_token && !self.run.door.admits(request) {
            return Err(Status::Refused);
        }
        let is_hidden = self.run.curtain.is_drawn();
        if is_hidden && offer.is_private {
            return Err(Status::NotFound);
        }
        let sight = if is_hidden { Sight::Shared } else { Sight::Whole };
        let asked = Asked { request, sight, is_alone: is_hidden && request.is_given("alone") };
        (offer.answers)(&mut self.run, &asked)
    }

    fn gives_a_file(&self, request: &Request) -> Result<Reply, Status> {
        if request.method != "GET" {
            return Err(Status::WrongMethod);
        }
        let path = if is_a_place(&request.path) { APP } else { request.path.trim_start_matches('/') };
        Ok(Reply::Answer(Answer::file((self.file)(path).ok_or(Status::NotFound)?, path)))
    }
}

impl Site<'_> {
    pub fn tells_anew(&mut self) {
        self.run.news.turns();
    }
}

impl App for Site<'_> {
    fn takes_a_body(&self, head: &Request) -> bool {
        head.method == "POST"
            && offers(&self.features, head).is_some_and(|offer| offer.takes_a_body)
            && self.run.door.is_ours(head)
            && self.run.door.admits(head)
    }

    fn answer(&mut self, request: &Request) -> Reply {
        let answered = match &request.opens {
            Some(protocols) => self.streams(request, protocols),
            None => self.answers(request),
        };
        answered.unwrap_or_else(|no| Reply::Answer(Answer::no(no)))
    }

    fn changed(&mut self) {
        self.run.hears();
    }
}

/// What `/api/day`, `/api/list`, `/api/task`, `/api/computer` and `/api/reports` answer when first asked: the day, a list, the
/// tasks, what changed, the Inbox, one task, what Pinax is on this computer or the reports about it, or why it cannot be shown,
/// and what is `now` of a page: the store is locked, another command is unlocking it, there is none, or the page cannot be read.
/// `/api/unlocked` answers one too, when its wait for that command passes the bound: the store, locked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Screen {
    Day(Box<PageWords>),
    Page(Box<PageScreen>),
    List(Box<ListWords>),
    Changed(Box<ChangedWords>),
    Inbox(Box<InboxWords>),
    Tasks(Box<TasksWords>),
    Task(Box<TaskScreen>),
    Computer(Box<ComputerWords>),
    Reports(Box<ReportsWords>),
    Locked(Closed),
    Unlocking(Closed),
    Absent(Closed),
    Unreadable(Closed),
}

/// What changed on a screen: on the day the rows, each by its id, and on a page each block.
#[derive(Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Marked {
    Day(Vec<DayMark>),
    Page(Box<PageScreen>),
}

/// Every answer the app reads, and what it sends to find a page, to follow a screen, to change a page, to
/// hide what is private, to capture, to empty the Inbox, to change a meeting or a task, to name the pages of sessions, to
/// make a store, to bring one here, to open it, to sync it, to look for a newer Pinax and
/// have it, and to be done with reports about it, ask for them and close their message.
#[derive(Serialize, JsonSchema)]
pub struct Answers<'a> {
    pub screen: Screen,
    pub side: SideWords,
    pub sought: Sought,
    pub found: FoundWords,
    pub since: Since<Screen>,
    pub seen: SeenAsked,
    pub kept: SeenKept,
    pub evidence: Lines,
    pub followed: Followed<Screen, Marked>,
    pub change: ChangeAsked,
    pub milestone: MilestoneAsked,
    pub capture: CaptureAsked,
    pub note: NoteAsked,
    pub task: TaskAsked,
    pub meeting: MeetingAsked,
    pub undo: UndoAsked,
    pub answered: Answered,
    pub changes: Changes,
    pub token: Token<'a>,
    pub listed: Listed,
    pub started: Started,
    pub settled: Settled,
    pub pages: TitlesAsked,
    pub titles: Titles,
    pub privacy: Privacy,
    pub hides: PrivacyAsked,
    pub alone: AloneShown<Screen>,
    pub begins: Begins,
    pub words: Words,
    pub weigh: WeighAsked,
    pub weighed: Weighed,
    pub place: PlaceAsked,
    pub placed: Placed,
    pub make: MakeAsked,
    pub made: Made,
    pub copy: CopyAsked,
    pub copied: Copied,
    pub bring: BringAsked,
    pub brought: Brought,
    pub open: OpenAsked,
    pub opened: Opened,
    pub connect: ConnectAsked,
    pub connections: Connections,
    pub planned: PlanTold,
    pub synced: SyncTold,
    pub looked: LookTold,
    pub daily: DailyAsked,
    pub turned: DailyTold,
    pub closed: ToldAsked,
    pub put: PutTold,
    pub next: NextTold,
    pub retried: RetryTold,
    pub done: ReportDone,
    pub asks: ReportsAsked,
    pub read: ReportsClosed,
}

impl From<Shut> for Screen {
    fn from(shut: Shut) -> Screen {
        match shut {
            Shut::Locked(closed) => Screen::Locked(closed),
            Shut::Unlocking(closed) => Screen::Unlocking(closed),
            Shut::Absent(closed) => Screen::Absent(closed),
            Shut::Unreadable(closed) => Screen::Unreadable(closed),
        }
    }
}

impl Shareable for Screen {
    fn may_be_shown(&self) -> bool {
        match self {
            Screen::Day(words) => words.may_be_shown(),
            Screen::Page(page) => page.may_be_shown(),
            Screen::List(words) => words.may_be_shown(),
            Screen::Changed(words) => words.may_be_shown(),
            Screen::Inbox(words) => words.may_be_shown(),
            Screen::Tasks(words) => words.may_be_shown(),
            Screen::Task(task) => task.may_be_shown(),
            Screen::Computer(words) => words.may_be_shown(),
            Screen::Reports(words) => words.may_be_shown(),
            Screen::Locked(_) | Screen::Unlocking(_) | Screen::Absent(_) | Screen::Unreadable(_) => true,
        }
    }
}

impl Follows for Screen {
    type Marked = Marked;

    fn marked(&self, was: &Screen) -> Option<Marked> {
        match (was, self) {
            (Screen::Day(was), Screen::Day(now)) => {
                let marked = day::marked(was, now);
                (!marked.is_empty()).then_some(Marked::Day(marked))
            }
            (Screen::Page(was), Screen::Page(now)) => {
                let marked = now.since(was);
                (marked != **now).then(|| Marked::Page(Box::new(marked)))
            }
            _ => None,
        }
    }

    fn told(&self, was: &Screen, stood: Screen) -> Screen {
        match (was, stood, self) {
            (Screen::Day(was), Screen::Day(stood), Screen::Day(now)) => Screen::day(day::told(was, &stood, now)),
            (Screen::Page(then), Screen::Page(stood), Screen::Page(_)) if stood.since(then) != *stood => was.clone(),
            _ => self.clone(),
        }
    }
}

impl Screen {
    pub fn day(words: PageWords) -> Screen {
        Screen::Day(Box::new(words))
    }

    pub fn page(page: PageScreen) -> Screen {
        Screen::Page(Box::new(page))
    }

    pub fn list(words: ListWords) -> Screen {
        Screen::List(Box::new(words))
    }

    pub fn changed(words: ChangedWords) -> Screen {
        Screen::Changed(Box::new(words))
    }

    pub fn inbox(words: InboxWords) -> Screen {
        Screen::Inbox(Box::new(words))
    }

    pub fn tasks(words: TasksWords) -> Screen {
        Screen::Tasks(Box::new(words))
    }

    pub fn task(task: TaskScreen) -> Screen {
        Screen::Task(Box::new(task))
    }

    pub fn computer(words: ComputerWords) -> Screen {
        Screen::Computer(Box::new(words))
    }

    pub fn reports(words: ReportsWords) -> Screen {
        Screen::Reports(Box::new(words))
    }

    pub fn alone(self, asked: Shows) -> Option<AloneShown<Screen>> {
        let screen = match self {
            Screen::Page(page) => Screen::page(page.alone(asked)?),
            shut @ (Screen::Locked(_) | Screen::Unlocking(_) | Screen::Absent(_)) => shut,
            Screen::Day(_)
            | Screen::List(_)
            | Screen::Changed(_)
            | Screen::Inbox(_)
            | Screen::Tasks(_)
            | Screen::Task(_)
            | Screen::Computer(_)
            | Screen::Reports(_)
            | Screen::Unreadable(_) => return None,
        };
        Some(AloneShown(screen))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use std::collections::BTreeSet;

    use pinax_kernel::relpath::RelPath;
    use pinax_views::change::Chosen;
    use pinax_views::day_text::{DayKind, GroupWords, RowWords};

    use super::*;
    use crate::sessions::{Agent, Doing, Held, HeldSessions, NoSpace, On, Said, Size, Start, StoreSessions};
    use crate::shared::changes::{News, Reading, Wrote};
    use crate::shared::curtain::Curtain;
    use crate::shared::door::Door;
    use crate::shared::following::{Drawn, OwnChange, opened as as_opened, told_since};
    use crate::shared::ports::CountedSecrets;
    use crate::shared::run::UnlockEnds;
    use crate::shared::saving::{Outcome, Undo, Undone, Undos};
    use crate::shared::stream::{Message, Stream};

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
        Titles { titles, unread: BTreeSet::new(), private: BTreeSet::new() }
    }

    fn now_on(on: &On) -> Option<String> {
        let page = on.page();
        (page == "raw/a & b.md").then(|| format!("now on {page}"))
    }

    fn of(sessions: Arc<HeldSessions>) -> StoreSessions {
        StoreSessions::new(STORE.to_owned(), sessions, Arc::new(Err(NoSpace::NoProgram)))
    }

    fn unlocking() -> Option<UnlockEnds> {
        Some(Box::new(|| Some(Shut::still_unlocking())))
    }

    fn absent() -> Screen {
        Shut::absent("", "make", "bring").into()
    }

    fn site<'a>(door: Door) -> Site<'a> {
        Site {
            run: Run {
                door,
                curtain: Curtain::default(),
                unlocking: Box::new(unlocking),
                read: Box::new(Reading::default),
                news: News::of_none_followed(),
                wrote: Box::new(Wrote::default),
                is_shut: Box::new(|| false),
                is_meeting: Box::new(|_| false),
                is_shown: Box::new(|path| path == "projects/a.md"),
                shown_of: Box::new(|_| Vec::new()),
                in_words: Box::new(|_, said| said.replace("made", "told")),
                undos: Undos::default(),
                secrets: Box::leak(Box::new(CountedSecrets::default())),
            },
            features: Features {
                changed: changed::Asks { changed: Box::new(|_| None), sees: Box::new(|_, _| ()) },
                computer: computer::Asks {
                    computer: Box::new(absent),
                    plans: Box::new(|| None),
                    syncs: Box::new(|| None),
                    looks: Box::new(|| Box::new(|| false)),
                    looks_daily: Box::new(|_| Ok(())),
                    closes: Box::new(|_| {}),
                    updates: Box::new(|| None),
                    is_put: Box::new(|| None),
                    is_in_place: Box::new(|| false),
                    gives_way: Box::new(|_| {}),
                    retries: Box::new(|| None),
                },
                day: day::Asks { day: Box::new(|_| absent()) },
                find: find::Asks {
                    find: Box::new(|_, words, _| FoundWords { note: Some(words.to_owned()), ..FoundWords::shut() }),
                },
                inbox: inbox::Asks {
                    inbox: Box::new(|| Screen::inbox(InboxWords::of(Vec::new()))),
                    capture: Box::new(|_, _| made(None)),
                    file: Box::new(|_| made(None)),
                },
                lists: lists::Asks { list: Box::new(|_, _| Some(absent())), side: Box::new(|_| SideWords::shut()) },
                meetings: meetings::Asks { meeting: Box::new(|_, _, _| Outcome::Already) },
                page: page::Asks { page: Box::new(|_, _| None), alone: Box::new(|_, _| None) },
                privacy: privacy::Asks { turned: Box::new(|| ()) },
                reports: reports::Asks {
                    reports: Box::new(|_| absent()),
                    puts_away: Box::new(|_| Outcome::Already),
                    turns: Box::new(|_| Outcome::Already),
                    closes: Box::new(|_| {}),
                },
                reviews: reviews::Asks { evidence: Box::new(|_| None) },
                sessions: sessions::Asks {
                    sessions: of(held()),
                    titles: Box::new(titles),
                    agent: Box::new(agent),
                    now_on: Box::new(now_on),
                    prepares: Box::new(|_| None),
                },
                start: start::Asks {
                    is_to_be_made: Box::new(|| false),
                    begins: Box::new(|| unreachable!("there is a store")),
                    words: Box::new(|| unreachable!("there is a store")),
                    is_easy: Box::new(|_| unreachable!("there is a store")),
                    places: Box::new(|_| unreachable!("there is a store")),
                    makes: Box::new(|_| unreachable!("there is a store")),
                    copies: None,
                    brings: Box::new(|_| unreachable!("there is a store")),
                    brought: Box::new(|| None),
                    stops: Box::new(|| {}),
                    opens: Box::new(|_, _| None),
                    connections: Box::new(|| None),
                    connects: Box::new(|_| None),
                },
                tasks: tasks::Asks {
                    tasks: Box::new(absent),
                    task: Box::new(|_| None),
                    change: Box::new(|_| Outcome::Already),
                },
                work: work::Asks { change: Box::new(change), milestone: Box::new(|_, _, _| Outcome::Already) },
            },
            file: Box::new(index),
        }
    }

    fn with_site(check: impl FnOnce(&mut Asking<'_>, &str, &Cell<usize>)) {
        let read = Cell::new(0);
        let door = Door::at(4000, &CountedSecrets::default()).expect("a door");
        let address = door.address();
        let key = address.strip_prefix("http://127.0.0.1:4000/#").expect("the served address");
        let mut site = site(door);
        site.features.day.day = Box::new(|_| {
            read.set(read.get() + 1);
            Shut::locked(&["unlock"]).into()
        });
        site.features.page.page = Box::new(|_, path| {
            read.set(read.get() + 1);
            (path == "raw/a & b.md").then(|| Drawn::from(Screen::from(Shut::absent(path, "make", "bring"))))
        });
        site.run.read = Box::new(|| {
            let mut store = Reading::default();
            store.page(RelPath::new("projects/a.md").expect("a path"), &[read.get() as u8]);
            store
        });
        site.run.news = News::from(Reading::default());
        check(&mut Asking(site), key, &read);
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
            assert_eq!(past, serde_json::json!(Screen::from(Shut::still_unlocking())));
            site.0.run.unlocking = Box::new(|| Some(Box::new(|| None)));
            assert_eq!(answered(site.0.answer(&ask)).status, Status::Nothing);
            site.0.run.unlocking = Box::new(|| None);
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
        let mut site = Asking(site(door));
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
            asking.0.run.news = News::of_none_followed();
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
                &serde_json::json!({"was": Screen::from(Shut::absent("none", "make", "bring")), "own": null})
                    .to_string(),
            ));
            let said: serde_json::Value = serde_json::from_slice(&answer.body).expect("JSON");
            assert_eq!(
                said,
                serde_json::json!({"now": Screen::from(Shut::locked(&["unlock"])), "marked": null, "was": null, "uncompared": null})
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
            assert_eq!(said, serde_json::json!({"titles": {"a.md": "The page a.md"}, "unread": [], "private": []}));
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
            assert!(!is_a_place(path), "{path:?}");
        }
        assert!(is_a_place("/tasks/x") && is_a_place("/lists/goals"));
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
                    serde_json::json!(as_opened(Drawn::from(Screen::from(Shut::absent(
                        "raw/a & b.md",
                        "make",
                        "bring"
                    )))))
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
            site.0.features.sessions.sessions = of(sessions.clone());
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
            site.0.features.sessions.sessions =
                of(Arc::new(HeldSessions { missing: Some("no hc".into()), ..HeldSessions::default() }));
            let Reply::Stream(follow) = opened(site, "/api/sessions", "", &offered) else { panic!("a stream") };
            assert_eq!(told(follow()), serde_json::json!({"missing": "no hc"}));
        });
    }

    #[test]
    fn a_session_starts_from_a_page_there_is_with_the_store_s_own_label_over_any_other() {
        with_site(|site, key, _| {
            let sessions = held();
            site.0.features.sessions.sessions = of(sessions.clone());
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
            site.0.features.sessions.sessions = of(sessions.clone());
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

    #[test]
    fn a_row_is_marked_new_or_changed_by_its_id_wherever_it_stands() {
        let row = |id: &str, line: &str| RowWords {
            id: id.to_owned(),
            kind: DayKind::Project,
            title: id.to_owned(),
            path: None,
            flags: Vec::new(),
            line: Some(line.to_owned()),
            at: None,
            change: None,
            settles: None,
        };
        let day = |groups: &[(&str, &str)], lists: &[(&str, &str)]| {
            let under = |rows: &[(&str, &str)]| {
                let rows: Vec<RowWords> = rows.iter().map(|(id, line)| row(id, line)).collect();
                vec![GroupWords { name: String::new(), shown: rows.len(), rows }]
            };
            Screen::day(PageWords {
                reports: None,
                date: String::new(),
                said: String::new(),
                nothing: None,
                groups: under(groups),
                lists: under(lists),
                coming: None,
                carry: None,
                about: None,
            })
        };
        let was = day(&[("a", "x"), ("b", "x")], &[("c", "x")]);
        let now = day(&[("c", "x"), ("b", "y")], &[("d", "x")]);
        let mark = |id: &str, new: bool| DayMark { id: id.to_owned(), new };
        let marks = |was: &Screen, stood: Option<&Screen>, now: Screen| {
            let followed = told_since(
                Since { was: was.clone(), own: stood.cloned().map(|stood| OwnChange { stood, at: 0 }) },
                now,
            );
            let marked = match followed.marked {
                Some(Marked::Day(marked)) => marked,
                _ => Vec::new(),
            };
            (marked, followed.was)
        };
        assert_eq!(marks(&was, None, now.clone()).0, [mark("b", false), mark("d", true)]);
        let same = day(&[("b", "x"), ("a", "x")], &[]);
        assert_eq!(marks(&was, None, same).0, []);
        let after = day(&[("d", "x"), ("b", "y")], &[("c", "z")]);
        let (marked, told) = marks(&was, Some(&now), after.clone());
        assert_eq!(marked, [mark("d", true), mark("b", false)], "what others changed stays marked, one's own is not");
        assert_eq!(marks(&told.expect("what is told from next"), None, after).0, marked, "and is told from there next");
    }
}
