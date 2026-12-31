mod newest;
mod updates;

use pinax_kernel::relpath::RelPath;
use pinax_views::words::listed_in_words;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::shared::answer::{Answer, Reply, Request, Status};
use crate::shared::asks::Offer;
use crate::shared::curtain::{Shareable, shareable};
use crate::shared::following::{Drawn, Follows};
use crate::start::Connections;

pub use self::newest::{DailyAsked, DailyTold, Had, LookTold, Newer, Newest, NewestWords, ToldAsked, message, rest};
pub use self::updates::{
    Brought, Fails, NextTold, PutTold, RetryTold, Update, UpdateWords, Updated, UpdatedWords, Which,
};

pub struct Asks<'a, S> {
    pub computer: Box<dyn Fn() -> S + 'a>,
    pub plans: Box<dyn Fn() -> Option<Result<Vec<String>, Stops>> + 'a>,
    pub syncs: Box<dyn Fn() -> Option<Result<Synced, Stops>> + 'a>,
    pub looks: Box<dyn Fn() -> Look + 'a>,
    pub looks_daily: Box<dyn Fn(bool) -> Result<(), String> + 'a>,
    pub closes: Box<dyn Fn(&str) + 'a>,
    pub updates: Box<dyn Fn() -> Option<Put> + 'a>,
    pub is_put: Box<dyn Fn() -> Option<Put> + 'a>,
    pub is_in_place: Box<dyn Fn() -> bool + 'a>,
    pub gives_way: Box<dyn Fn(String) + 'a>,
    pub retries: Box<dyn Fn() -> Option<Retry> + 'a>,
}

pub type Look = Box<dyn FnOnce() -> bool + Send>;

pub type Put = Box<dyn FnOnce() -> Option<PutTold> + Send>;

pub type Retry = Box<dyn FnOnce() -> RetryTold + Send>;

pub enum Stops {
    Uncommitted(Vec<RelPath>),
    Says(String),
    HalfWay(String),
}

pub enum Stand {
    Current(Option<String>),
    Behind(Behind),
    Newer,
}

pub enum Behind {
    TooOld,
    Older,
    Unstamped,
    Manual { has_news: bool },
    News(usize),
    GitFiles,
}

pub struct Synced {
    pub news: Vec<Noted>,
    pub to_check: Vec<RelPath>,
    pub besides: Vec<String>,
    pub asks: bool,
}

shareable! {
    ComputerWords => true,
    PlanTold => true,
    SyncTold => true,
    LookTold => true,
    DailyTold => true,
    PutTold => true,
    NextTold => true,
    RetryTold => true,
}

pub(crate) fn is_a_place(path: &str) -> bool {
    path == "/computer"
}

fn later<T: Serialize + Shareable + 'static>(does: Box<dyn FnOnce() -> T + Send>, is_hidden: bool) -> Reply {
    Reply::Later(Box::new(move || Reply::Answer(Answer::json(&does(), is_hidden))))
}

fn once_put(puts: Put, is_hidden: bool) -> Reply {
    Reply::Later(Box::new(move || {
        Reply::Answer(puts().map_or_else(Answer::nothing_yet, |told| Answer::json(&told, is_hidden)))
    }))
}

impl<S> Asks<'_, S> {
    fn offers_of_an_update<'a>(&self, request: &Request) -> Option<Offer<'_, 'a>> {
        Some(match (request.path.as_str(), request.method.as_str()) {
            ("/api/computer/update", "POST") => {
                Offer::takes(|run, _| Ok(once_put((self.updates)().ok_or(Status::NotFound)?, run.curtain.is_drawn())))
                    .with_no_body()
            }
            ("/api/computer/update", "GET") => {
                Offer::reads(|run, _| Ok(once_put((self.is_put)().ok_or(Status::NotFound)?, run.curtain.is_drawn())))
            }
            // D-108
            ("/api/computer/restart", "POST") => Offer::takes(|run, _| {
                if !(self.is_in_place)() {
                    return Err(Status::NotFound);
                }
                let next = run.door.of_the_next(run.secrets).map_err(|_| Status::NotFound)?;
                (self.gives_way)(next.key);
                Ok(run.says(&NextTold { address: next.address }))
            })
            .with_no_body(),
            ("/api/computer/retry", "POST") => Offer::takes(|run, _| {
                let retries = (self.retries)().ok_or(Status::NotFound)?;
                Ok(later(retries, run.curtain.is_drawn()))
            })
            .with_no_body(),
            _ => return None,
        })
    }

    pub(crate) fn offers<'a>(&self, request: &Request) -> Option<Offer<'_, 'a>>
    where
        S: Follows,
    {
        Some(match (request.path.as_str(), request.method.as_str()) {
            ("/api/computer", _) => {
                Offer::reads(|run, asked| run.shows(asked, || Some(Drawn::from((self.computer)()))))
            }
            ("/api/computer/sync", "POST") => Offer::takes(|run, _| {
                let synced = (self.syncs)().ok_or(Status::NotFound)?;
                run.made();
                Ok(run.says(&SyncTold::of(synced, run.curtain.is_drawn())))
            })
            .with_no_body(),
            ("/api/computer/sync", _) => Offer::reads(|run, _| {
                let plan = (self.plans)().ok_or(Status::NotFound)?;
                Ok(run.says(&PlanTold::of(plan, run.curtain.is_drawn())))
            }),
            ("/api/computer/newest", "POST") => Offer::takes(|run, _| {
                let look = (self.looks)();
                Ok(later(Box::new(|| LookTold { answered: look() }), run.curtain.is_drawn()))
            })
            .with_no_body(),
            ("/api/computer/daily", "POST") => Offer::takes(|run, asked| {
                let DailyAsked { on } = asked.body()?;
                Ok(run.says(&DailyTold { refused: (self.looks_daily)(on).err() }))
            }),
            ("/api/computer/told", "POST") => Offer::takes(|_, asked| {
                let ToldAsked { version } = asked.body()?;
                (self.closes)(&version);
                Ok(Reply::Answer(Answer::nothing_yet()))
            }),
            _ => return self.offers_of_an_update(request),
        })
    }
}

/// What Pinax is on this computer: its version, what the update that brought it did, what is known of the newest one, how
/// the manual of the store stands beside it, and what is connected.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ComputerWords {
    pub version: String,
    pub updated: Option<UpdatedWords>,
    pub newest: NewestWords,
    pub manual: Manual,
    pub connections: Connections,
}

/// The manual is `current`, and which Pinax synced it, it is `behind`, and why a sync is asked for, or it is of a `newer`
/// Pinax, which this one cannot sync.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Manual {
    Current(String),
    Behind(String),
    Newer(String),
}

/// What a sync would change is `ready` to be told, or a sync would be `refused`, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum PlanTold {
    Ready(PlanWords),
    Refused(WhyNot),
}

/// Each kind of change a sync would make, with its count.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct PlanWords {
    pub changes: Vec<String>,
}

/// The store was `synced`, and what there is to say of it, the sync was `refused`, why, and
/// nothing was changed, or it stopped `halfway`, and what it had begun could not be put back.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum SyncTold {
    Synced(SyncedWords),
    Refused(WhyNot),
    HalfWay(WhyNot),
}

/// What is new in Pinax since the last sync, what the agent is to check against the new manual, and what the command
/// says besides, and whether it `asks` the person if agents may report what goes wrong with Pinax, which nobody answered yet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SyncedWords {
    pub news: Vec<Noted>,
    pub to_check: Option<String>,
    pub besides: Vec<String>,
    pub asks: bool,
}

/// A new thing in Pinax, and how to get or try it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Noted {
    pub line: String,
    pub way: Option<String>,
}

/// Why a sync is refused, and what git or the gate said of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct WhyNot {
    pub said: String,
    pub detail: Option<String>,
}

const NOT_TOLD: &str = "Nothing was changed. What is private is hidden here: show it again to be told what stopped it.";

const HALF_WAY: &str = "The sync stopped, and what it had begun could not be put back. What is private is hidden here: \
                        show it again, and run `pinax sync` to be told what stopped it.";

const MORE: &str =
    "There is more to say. What is private is hidden here: show it again, and run `pinax sync` to be told.";

impl From<Stand> for Manual {
    fn from(stand: Stand) -> Manual {
        match stand {
            Stand::Current(Some(version)) => Manual::Current(format!("Synced with Pinax {version}.")),
            Stand::Current(None) => Manual::Current("It is the manual of this Pinax.".to_owned()),
            Stand::Behind(behind) => Manual::Behind(behind.said()),
            Stand::Newer => Manual::Newer(
                "Your brain was synced by a newer Pinax than the one on this computer. Bring this one up to date."
                    .to_owned(),
            ),
        }
    }
}

impl Behind {
    fn said(self) -> String {
        match self {
            Behind::TooOld => "Your brain has the form of a Pinax that is too old for this one to sync.",
            Behind::Older => "Your brain has the form of an older Pinax. A sync brings it to the form of this one.",
            Behind::Unstamped => {
                "Your brain does not say which form it has. A sync brings its files up to date, and says what is left \
                 to do."
            }
            Behind::Manual { has_news: true } => {
                "The manual in your brain is of an older Pinax. A sync brings it up to date, and tells what is new."
            }
            Behind::Manual { has_news: false } => {
                "The manual in your brain is of an older Pinax. A sync brings it up to date."
            }
            Behind::News(1) => "1 thing is new in Pinax, and your agent was not told yet. A sync tells it.",
            Behind::News(new) => {
                return format!("{new} things are new in Pinax, and your agent was not told yet. A sync tells them.");
            }
            Behind::GitFiles => {
                "The files that tell git what to encrypt and what to leave out are not as Pinax writes them. A sync \
                 puts them right."
            }
        }
        .to_owned()
    }
}

impl PlanTold {
    fn of(plan: Result<Vec<String>, Stops>, is_hidden: bool) -> PlanTold {
        match plan {
            Ok(changes) => PlanTold::Ready(PlanWords { changes }),
            Err(stops) => PlanTold::Refused(WhyNot::of(stops, is_hidden)),
        }
    }
}

impl SyncTold {
    // D-076
    fn of(synced: Result<Synced, Stops>, is_hidden: bool) -> SyncTold {
        let Synced { news, to_check, besides, asks } = match synced {
            Ok(synced) => synced,
            Err(stops @ Stops::HalfWay(_)) => return SyncTold::HalfWay(WhyNot::of(stops, is_hidden)),
            Err(stops) => return SyncTold::Refused(WhyNot::of(stops, is_hidden)),
        };
        let own = match to_check.len() {
            0 => None,
            count if is_hidden => Some(files(count)),
            _ => Some(named(&to_check)),
        };
        SyncTold::Synced(SyncedWords {
            news,
            to_check: own
                .map(|own| format!("You wrote your own instructions in {own}. Some may go against the new manual.")),
            besides: if is_hidden && !besides.is_empty() { vec![MORE.to_owned()] } else { besides },
            asks,
        })
    }
}

impl WhyNot {
    // D-076
    fn of(stops: Stops, is_hidden: bool) -> WhyNot {
        let alone = |said: String| WhyNot { said, detail: None };
        match stops {
            Stops::Uncommitted(paths) => {
                let which = if is_hidden { String::new() } else { format!(": {}", named(&paths)) };
                let holds = if paths.len() == 1 { "holds" } else { "hold" };
                alone(format!(
                    "{} {holds} changes that are not committed yet{which}. If your agent is at work, let it end first.",
                    files(paths.len())
                ))
            }
            Stops::Says(_) if is_hidden => alone(NOT_TOLD.to_owned()),
            Stops::HalfWay(_) if is_hidden => alone(HALF_WAY.to_owned()),
            Stops::Says(said) | Stops::HalfWay(said) => match said.trim().split_once('\n') {
                Some((said, detail)) => WhyNot { said: said.to_owned(), detail: Some(detail.to_owned()) },
                None => alone(said.trim().to_owned()),
            },
        }
    }
}

fn files(count: usize) -> String {
    format!("{count} {}", if count == 1 { "file" } else { "files" })
}

fn named(paths: &[RelPath]) -> String {
    listed_in_words(&paths.iter().map(ToString::to_string).collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sync_that_could_not_be_put_back_is_never_said_to_have_changed_nothing() {
        let stopped = |is_hidden| {
            let why = "sync stopped, and putting the store back failed too (full): projects/hall.md";
            SyncTold::of(Err(Stops::HalfWay(why.to_owned())), is_hidden)
        };
        assert!(matches!(stopped(false), SyncTold::HalfWay(WhyNot { said, .. }) if said.contains("projects/hall.md")));
        assert_eq!(stopped(true), SyncTold::HalfWay(WhyNot { said: HALF_WAY.to_owned(), detail: None }));
    }
}
