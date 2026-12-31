use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::shared::answer::{Request, Status};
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
}

shareable! {
    Begins => true,
    Words => true,
    Weighed => true,
    Settled => true,
    Made => true,
    Copied => true,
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
            _ => return None,
        })
    }

    fn has_no_store(&self) -> Result<(), Status> {
        (self.is_to_be_made)().then_some(()).ok_or(Status::NotFound)
    }
}

/// What the first start opens with: the place a store is kept in unless another is chosen, the programs Pinax needs,
/// how this system installs those that are missing (none for a system Pinax does not know), whether git knows whose the
/// commits are, the GPG keys that are here, where a copy of a key file goes unless another place is said, and whether
/// this is a Mac.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Begins {
    pub place: String,
    pub programs: Vec<Program>,
    pub install: Option<Install>,
    pub is_named: bool,
    pub keys: Vec<Key>,
    pub copy: String,
    pub is_mac: bool,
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

/// The store to be made: its place, whose its commits are when git does not know, and what opens it.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MakeAsked {
    pub place: String,
    pub who: Option<Who>,
    pub opens: Opens,
}

/// Whose the commits are.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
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
    Made(At),
    Refused(String),
}

/// Where a store was made.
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
