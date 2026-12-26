use pinax_views::changed::ChangedWords;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::shared::answer::Request;
use crate::shared::asks::Offer;
use crate::shared::changes::OwnStep;
use crate::shared::curtain::{Shareable, Sight, shareable};
use crate::shared::following::{Drawn, Follows};

type Sees<'a> = dyn Fn(Sight<'_>, &SeenAsked) + 'a;

pub struct Asks<'a, S> {
    pub changed: Box<dyn Fn(Sight<'_>) -> Option<S> + 'a>,
    pub sees: Box<Sees<'a>>,
}

shareable! {
    ChangedWords => true,
    SeenKept => true,
}

impl<'a, S> Asks<'a, S> {
    pub(crate) fn offers(&self, request: &Request) -> Option<Offer<'_, 'a>>
    where
        S: Follows,
    {
        match request.path.as_str() {
            "/api/list" if request.given("of").as_deref() == Some("changed") => {
                Some(Offer::reads(|run, asked| run.shows(asked, || (self.changed)(asked.sight).map(Drawn::from))))
            }
            "/api/seen" => Some(Offer::takes(|run, asked| {
                (self.sees)(asked.sight, &asked.body()?);
                let step = run.made();
                Ok(run.says(&SeenKept { step }))
            })),
            _ => None,
        }
    }
}

/// How the store changed by what was seen, or none when another program changed it in that moment too.
#[derive(Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SeenKept {
    pub step: Option<OwnStep>,
}

/// The pages whose version shown is the one seen from now on, and whether they are all a list had.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SeenAsked {
    pub pages: Vec<VersionShown>,
    pub all: bool,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VersionShown {
    pub path: String,
    pub version: String,
}
