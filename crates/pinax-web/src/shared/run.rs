use serde::Serialize;

use crate::shared::answer::{Answer, Reply, Request, Status};
use crate::shared::asks::{Asked, Offer};
use crate::shared::changes::{Changes, News, OwnStep, PageChanged, Reading, Wrote};
use crate::shared::closed::Shut;
use crate::shared::curtain::{Curtain, Shareable, Sight};
use crate::shared::door::{Door, Token};
use crate::shared::following::{Drawn, Follows, Since, opened, told_since};
use crate::shared::ports::Secrets;
use crate::shared::saving::{Answered, Of, Outcome, UndoAsked, Undos, Written};

pub type UnlockEnds = Box<dyn FnOnce() -> Option<Shut> + Send>;

type Rewords<'a> = dyn Fn(Sight<'_>, &str) -> String + 'a;

pub struct Run<'a> {
    pub door: Door,
    pub curtain: Curtain,
    pub unlocking: Box<dyn Fn() -> Option<UnlockEnds> + 'a>,
    pub read: Box<dyn Fn() -> Reading + 'a>,
    pub news: News,
    pub wrote: Box<dyn Fn() -> Wrote + 'a>,
    pub is_shut: Box<dyn Fn() -> bool + 'a>,
    pub is_meeting: Box<dyn Fn(&str) -> bool + 'a>,
    pub is_shown: Box<dyn Fn(&str) -> bool + 'a>,
    pub shown_of: Box<dyn Fn(Vec<PageChanged>) -> Vec<PageChanged> + 'a>,
    pub in_words: Box<Rewords<'a>>,
    pub undos: Undos<'a>,
    pub secrets: &'a dyn Secrets,
}

fn heard(query: &str) -> Option<u64> {
    query.strip_prefix("since=")?.parse().ok()
}

fn unlocked<S: Follows>(instead: Option<Shut>, is_hidden: bool) -> Reply {
    Reply::Answer(instead.map_or_else(Answer::nothing_yet, |shut| Answer::json(&S::from(shut), is_hidden)))
}

fn asked_since<S: Follows>(asked: &Asked<'_>) -> Result<Option<Since<S>>, Status> {
    let is_given = asked.request.method == "POST";
    is_given.then(|| asked.body()).transpose()
}

impl<'a> Run<'a> {
    pub(crate) fn offers<'o, S: Follows>(request: &Request) -> Option<Offer<'o, 'a>> {
        Some(match request.path.as_str() {
            "/api/token" => Offer::takes(|run, asked| run.lets_in(asked)).with_no_body().with_no_token(),
            "/api/undo" => Offer::takes(|run, asked| run.takes_back(asked)),
            "/api/changes" => Offer::reads(|run, asked| run.tells_what_changed(asked)),
            "/api/unlocked" => Offer::reads(|run, _| run.waits_for_the_unlock::<S>()),
            _ => return None,
        })
    }

    fn lets_in(&mut self, asked: &Asked<'_>) -> Result<Reply, Status> {
        let token = self.door.exchange(asked.request).ok_or(Status::Refused)?;
        Ok(Reply::Answer(Answer::json(&Token { token }, self.curtain.is_drawn())))
    }

    fn takes_back(&mut self, asked: &Asked<'_>) -> Result<Reply, Status> {
        let UndoAsked { undo } = asked.body()?;
        let is_hidden = self.curtain.is_drawn();
        let made = self.undos.of(&undo).filter(|_| is_hidden).map(|(of, path)| (of, path.to_owned()));
        let sight = match &made {
            _ if !is_hidden => Sight::Whole,
            Some((Of::Page, path)) if !asked.is_alone && (self.is_shown)(path) => Sight::Shared,
            Some((Of::Meeting, path)) if asked.is_alone && (self.is_meeting)(path) => Sight::Alone(path),
            _ => return Ok(self.writes(Sight::Shared, |_| Written::spent())),
        };
        Ok(self.writes(sight, |run| run.undos.undone(&undo)))
    }

    fn tells_what_changed(&self, asked: &Asked<'_>) -> Result<Reply, Status> {
        let heard = asked.request.query.as_deref().and_then(heard);
        Ok(self.news.since(heard).map_or(Reply::Held, |changes| self.says(&self.told(changes))))
    }

    fn waits_for_the_unlock<S: Follows>(&self) -> Result<Reply, Status> {
        let is_hidden = self.curtain.is_drawn();
        Ok(match (self.unlocking)() {
            Some(ends) => Reply::Later(Box::new(move || unlocked::<S>(ends(), is_hidden))),
            None => unlocked::<S>(None, is_hidden),
        })
    }

    pub(crate) fn says<T: Serialize + Shareable>(&self, value: &T) -> Reply {
        Reply::Answer(Answer::json(value, self.curtain.is_drawn()))
    }

    pub(crate) fn hears(&mut self) {
        if self.news.is_followed() {
            self.news.hears((self.read)());
        }
    }

    pub(crate) fn shows<S: Follows>(
        &mut self,
        asked: &Asked<'_>,
        draw: impl FnOnce() -> Option<Drawn<S>>,
    ) -> Result<Reply, Status> {
        self.follows(asked, asked.request.method == "POST", draw)
    }

    pub(crate) fn opens<S: Follows>(
        &mut self,
        asked: &Asked<'_>,
        draw: impl FnOnce() -> Option<Drawn<S>>,
    ) -> Result<Reply, Status> {
        self.follows(asked, true, draw)
    }

    fn follows<S: Follows>(
        &mut self,
        asked: &Asked<'_>,
        is_followed: bool,
        draw: impl FnOnce() -> Option<Drawn<S>>,
    ) -> Result<Reply, Status> {
        let is_as_shown = asked.request.is_given("hidden") == self.curtain.is_drawn();
        let since = asked_since(asked)?.filter(|_| is_as_shown);
        let drawn = draw();
        let since = self.is_its_own(since);
        let drawn = drawn.ok_or(Status::NotFound)?;
        Ok(match since {
            Some(since) => self.says(&told_since(since, drawn.now)),
            None if is_followed => self.says(&opened(drawn)),
            None => self.says(&drawn.now),
        })
    }

    fn is_its_own<S>(&mut self, mut since: Option<Since<S>>) -> Option<Since<S>> {
        if let Some(Since { own: own @ Some(_), .. }) = &mut since {
            self.hears();
            own.take_if(|own| own.at != self.news.now());
        }
        since
    }

    pub(crate) fn makes(&mut self, of: Of, sight: Sight<'_>, make: impl FnOnce() -> Outcome<'a>) -> Reply {
        self.writes(sight, |run| run.undos.made(of, run.secrets, make))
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

    pub(crate) fn made(&mut self) -> Option<OwnStep> {
        let wrote = (self.wrote)();
        if self.news.is_followed() {
            self.news.makes((self.read)(), &wrote)
        } else {
            Some(OwnStep { from: self.news.now(), to: self.news.now() })
        }
    }

    fn writes(&mut self, sight: Sight<'_>, write: impl FnOnce(&mut Self) -> Written) -> Reply {
        let written = write(self);
        let written = match sight {
            Sight::Whole => written,
            sight => written.in_words(&|said| (self.in_words)(sight, said)),
        };
        let step = self.made();
        let is_gone = matches!(written, Written::Gone(_));
        let answer = Answer::json(&Answered::of(written, step), self.curtain.is_drawn());
        Reply::Answer(if is_gone { Answer { status: Status::NotFound, ..answer } } else { answer })
    }
}
