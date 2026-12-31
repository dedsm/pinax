use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::shared::answer::{Reply, Request, Status};
use crate::shared::asks::Offer;
use crate::shared::curtain::{Shareable, shareable};

type Answers<'a, Of, With> = Box<dyn Fn(Of) -> With + 'a>;

pub struct Asks<'a> {
    pub is_to_be_made: Box<dyn Fn() -> bool + 'a>,
    pub begins: Box<dyn Fn() -> Begins + 'a>,
    pub words: Box<dyn Fn() -> String + 'a>,
    pub is_easy: Box<dyn Fn(&str) -> bool + 'a>,
    pub places: Answers<'a, PlaceAsked, Settled>,
    pub makes: Answers<'a, MakeAsked, Made>,
    pub copies: Option<Answers<'a, CopyAsked, Copied>>,
    pub brings: Answers<'a, BringAsked, Settled>,
    pub brought: Box<dyn Fn() -> Option<Brought> + 'a>,
    pub stops: Box<dyn Fn() + 'a>,
    pub opens: Box<dyn Fn(OpenAsked, Names) -> Option<Opened> + 'a>,
    pub connections: Box<dyn Fn() -> Option<Connections> + 'a>,
    pub connects: Answers<'a, ConnectAsked, Option<Connections>>,
}

// D-076
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Names {
    Pages,
    NoPage,
}

shareable! {
    Begins => true,
    Words => true,
    Weighed => true,
    Settled => true,
    Made => true,
    Copied => true,
    Brought => true,
    Opened => true,
    Connections => true,
}

impl Asks<'_> {
    pub(crate) fn offers<'a>(&self, request: &Request) -> Option<Offer<'_, 'a>> {
        Some(match request.path.as_str() {
            "/api/start" => Offer::reads(|run, _| {
                self.has_no_store()?;
                Ok(run.says(&(self.begins)()))
            }),
            "/api/start/words" => Offer::takes(|run, _| {
                self.has_no_store()?;
                Ok(run.says(&Words { words: (self.words)() }))
            })
            .with_no_body(),
            "/api/start/weigh" => Offer::takes(|run, asked| {
                self.has_no_store()?;
                let WeighAsked { password } = asked.body()?;
                Ok(run.says(&Weighed { easy: (self.is_easy)(&password) }))
            }),
            "/api/start/place" => Offer::takes(|run, asked| {
                self.has_no_store()?;
                Ok(run.says(&(self.places)(asked.body()?)))
            }),
            "/api/start/make" => Offer::takes(|run, asked| {
                self.has_no_store()?;
                Ok(run.says(&(self.makes)(asked.body()?)))
            }),
            "/api/start/copy" => Offer::takes(|run, asked| {
                let copies = self.copies.as_ref().ok_or(Status::NotFound)?;
                Ok(run.says(&copies(asked.body()?)))
            }),
            "/api/start/bring" => Offer::takes(|run, asked| {
                self.has_no_store()?;
                Ok(run.says(&(self.brings)(asked.body()?)))
            }),
            "/api/start/brought" => {
                Offer::reads(|run, _| Ok((self.brought)().map_or(Reply::Held, |became| run.says(&became))))
            }
            "/api/start/stop" => Offer::takes(|run, _| {
                (self.stops)();
                Ok(run.says(&Brought::Stopped))
            })
            .with_no_body(),
            "/api/start/open" => Offer::takes(|run, asked| {
                let names = if run.curtain.is_drawn() { Names::NoPage } else { Names::Pages };
                Ok(run.says(&(self.opens)(asked.body()?, names).ok_or(Status::NotFound)?))
            }),
            "/api/start/connections" => {
                Offer::reads(|run, _| Ok(run.says(&(self.connections)().ok_or(Status::NotFound)?)))
            }
            "/api/start/connect" => {
                Offer::takes(|run, asked| Ok(run.says(&(self.connects)(asked.body()?).ok_or(Status::NotFound)?)))
            }
            _ => return None,
        })
    }

    fn has_no_store(&self) -> Result<(), Status> {
        (self.is_to_be_made)().then_some(()).ok_or(Status::NotFound)
    }
}

/// What the first start opens with: the place a store is kept in unless another is chosen, the programs Pinax needs,
/// how this system installs those that are missing (none for a system Pinax does not know), the GPG keys that could open here again what they lock, where a copy of a key file goes unless another place is said, whether
/// this is a Mac, and the store that is on its way here, when one is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Begins {
    pub place: String,
    pub programs: Vec<Program>,
    pub install: Option<Install>,
    pub keys: Vec<Key>,
    pub copy: String,
    pub is_mac: bool,
    pub bringing: Option<BringAsked>,
}

/// A program Pinax needs, and what for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Program {
    pub name: String,
    pub does: String,
    pub is_here: bool,
}

/// The line that installs what is missing, and whether Homebrew, which it asks, is to be installed first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Install {
    pub line: String,
    pub needs_homebrew: bool,
}

/// A GPG key whose secret part is here, by its fingerprint, and whose it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Key {
    pub id: String,
    pub whose: String,
}

/// Six words chosen at random.
#[derive(Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Words {
    pub words: String,
}

/// A password to be weighed.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WeighAsked {
    pub password: String,
}

/// Whether a password is easy to guess.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Weighed {
    pub easy: bool,
}

/// The folder a store is to be kept in, as it was typed or chosen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlaceAsked {
    pub place: String,
}

/// Whether a store can be kept there: the place `settled`, `taken` by what is in it already, or `refused`, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Settled {
    Settled(String),
    Taken(String),
    Refused(String),
}

/// The store to be made: its place, and what opens it.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MakeAsked {
    pub place: String,
    pub opens: Opens,
}

/// The name and the address the commits of a store carry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Who {
    pub name: String,
    pub address: String,
}

/// What opens a store: a password, a GPG key by its fingerprint, or its key alone, in a file.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Opens {
    Password(String),
    Gpg(String),
    File,
}

/// The store was `made`, and where, or it was `refused`, why, and nothing is left of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Made {
    Made(Ready),
    Refused(String),
}

/// Where a store that is open is, and the name and the address its commits carry when git lacked one of them and Pinax gave
/// it, told once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Ready {
    pub place: String,
    pub named: Option<Who>,
}

/// Where a store is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct At {
    pub place: String,
}

/// Where a copy of the key is to be saved, and whether it replaces a file that is there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CopyAsked {
    pub to: String,
    pub replaces: bool,
}

/// What became of a copy of the key: it is `whole`, it was `unwritten`, or it reads back `different`, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Copied {
    Whole(Kept),
    Unwritten(String),
    Different(String),
}

/// A copy of the key: its file, its folder, and the stick it is on, none when it is on this computer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Kept {
    pub file: String,
    pub at: String,
    pub stick: Option<String>,
}

/// The store to be brought here: its address, as `git clone` takes it, and the folder it is to be kept in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BringAsked {
    pub address: String,
    pub place: String,
}

/// What became of the store that was on its way: it is `here`, and where, it was `unfetched`, in git's own words, or
/// `refused`, why, and nothing is left of it, or it was `stopped`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Brought {
    Here(At),
    Unfetched(String),
    Refused(String),
    Stopped,
}

/// What is to open a locked store: its password, the GPG key that is here, or the bytes of a file of its key.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum OpenAsked {
    Password(String),
    Gpg,
    File(Vec<u8>),
}

/// The store was `opened`, and where it is, what was given is `wrong`, the GPG key left it `unopened`, why, it was `refused`
/// for another reason, and which, and nothing was changed, or what gave its key opened it and it was `halted` before each
/// page was, why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Opened {
    Opened(Ready),
    Wrong,
    Unopened(String),
    Refused(String),
    Halted(String),
}

/// What is to be connected to this computer: the agents, the reminders, both or neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConnectAsked {
    pub agents: bool,
    pub reminders: bool,
}

/// How each agent and the reminders stand on this computer, how often the reminders look, in minutes, and the place
/// of the store they are of when it is not this one, as when a variable names this one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Connections {
    pub agents: Vec<AgentStands>,
    pub reminders: Stands,
    pub every_minutes: u8,
    pub reminds_of: Option<String>,
}

/// An agent, by its name, and how it stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AgentStands {
    pub name: String,
    pub stands: Stands,
}

/// It is `offered`, it is `connected`, it is `configured`, connected by Home Manager, it was asked for and `failed`, why, or it
/// is `left` as it is: another wrote it, or this computer runs no timer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Stands {
    Offered,
    Connected,
    Configured,
    Failed(String),
    Left,
}
