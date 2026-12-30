mod ports;
mod store;

use std::collections::BTreeSet;

#[cfg(any(test, feature = "testing"))]
pub use ports::HeldSessions;
pub use ports::{Drawn, Label, NoSpace, Said, Sessions, Spaces, Start};
use store::Settling;
pub use store::{
    Agent, Doing, Held, Listed, On, PAGE_LABEL, SPACE_LABEL, STORE_LABEL, Session, Settled, Size, Started, State,
    StoreSessions, TASK_LABEL, Titles, TitlesAsked,
};

use crate::shared::answer::{Answer, Reply, Request, Status};
use crate::shared::asks::{Asked, Offer, Streams};
use crate::shared::run::Run;

const START: &str = "/api/session";

type Names<'a> = dyn Fn(&BTreeSet<String>) -> Titles + 'a;

type Agents<'a> = dyn Fn(&On) -> Option<Result<Agent, String>> + 'a;

type NowOn<'a> = dyn Fn(&On) -> Option<String> + 'a;

type Prepares<'a> = dyn Fn(&str) -> Option<String> + 'a;

pub struct Asks<'a> {
    pub sessions: StoreSessions,
    pub titles: Box<Names<'a>>,
    pub agent: Box<Agents<'a>>,
    pub now_on: Box<NowOn<'a>>,
    pub prepares: Box<Prepares<'a>>,
}

fn given(request: &Request, name: &str) -> Result<String, Status> {
    request.given(name).ok_or(Status::NotFound)
}

fn size(request: &Request) -> Result<Size, Status> {
    Size::of(&given(request, "cols")?, &given(request, "rows")?).ok_or(Status::NotFound)
}

fn settles(run: &Run<'_>, settle: Settling) -> Reply {
    let (before, hidden) = (run.curtain.now(), run.curtain.clone());
    Reply::Later(Box::new(move || {
        let settled = settle().filter(|_| before.still_holds());
        let told = |settled| Answer::json(&settled, hidden.is_drawn());
        Reply::Answer(settled.map_or_else(|| Answer::no(Status::NotFound), told))
    }))
}

impl<'a> Asks<'a> {
    pub(crate) fn offers(&self, request: &Request) -> Option<Offer<'_, 'a>> {
        let answers = match request.path.as_str() {
            "/api/titles" => Offer::takes(|run, asked| {
                let TitlesAsked { pages } = asked.body()?;
                Ok(run.says(&(self.titles)(&pages)))
            }),
            START => Offer::takes(|run, asked| self.start(run, asked)).with_no_body(),
            "/api/session/end" => {
                Offer::takes(|run, asked| Ok(settles(run, self.sessions.end(given(asked.request, "at")?))))
                    .with_no_body()
            }
            "/api/session/page" => Offer::takes(|run, asked| self.moves(run, asked)).with_no_body(),
            "/api/session/prepare" => Offer::takes(|run, asked| self.prepares(run, asked)).with_no_body(),
            _ => return None,
        };
        Some(answers.private())
    }

    pub(crate) fn streams(&self, request: &Request) -> Option<Streams<'_>> {
        if request.method != "GET" {
            return None;
        }
        let sessions = &self.sessions;
        match request.path.as_str() {
            "/api/sessions" => Some(Box::new(|before| Ok(Reply::Stream(before.carries(sessions.follow()))))),
            START => {
                let asked = given(request, "at").and_then(|address| Ok((address, size(request)?)));
                Some(Box::new(|before| {
                    let (address, size) = asked?;
                    let open = sessions.open(address, size);
                    Ok(Reply::Later(Box::new(move || {
                        let opened = open().map(|open| before.carries(open));
                        opened.map_or_else(|| Reply::Answer(Answer::no(Status::NotFound)), Reply::Stream)
                    })))
                }))
            }
            _ => None,
        }
    }

    fn start(&self, run: &Run<'_>, asked: &Asked<'_>) -> Result<Reply, Status> {
        let on = On::named(&given(asked.request, "from")?);
        let size = size(asked.request)?;
        let start = self.sessions.start((self.agent)(&on).ok_or(Status::NotFound)?, &on, size);
        let hidden = run.curtain.clone();
        Ok(Reply::Later(Box::new(move || {
            let started = start();
            Reply::Answer(Answer::json(&started, hidden.is_drawn()))
        })))
    }

    fn moves(&self, run: &Run<'_>, asked: &Asked<'_>) -> Result<Reply, Status> {
        let to = On::named(&given(asked.request, "to")?);
        let told = (self.now_on)(&to).ok_or(Status::NotFound)?;
        Ok(settles(run, self.sessions.moves(given(asked.request, "at")?, to, told)))
    }

    fn prepares(&self, run: &Run<'_>, asked: &Asked<'_>) -> Result<Reply, Status> {
        let told = (self.prepares)(&given(asked.request, "for")?).ok_or(Status::NotFound)?;
        Ok(settles(run, self.sessions.prepares(given(asked.request, "at")?, told)))
    }
}
