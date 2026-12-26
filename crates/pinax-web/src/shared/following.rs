use pinax_views::changed::NOT_COMPARED;
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::shared::closed::Shut;
use crate::shared::curtain::Shareable;

pub(crate) trait Follows: Clone + From<Shut> + Serialize + DeserializeOwned + Shareable {
    type Marked: Serialize;

    fn marked(&self, was: &Self) -> Option<Self::Marked>;

    fn told(&self, was: &Self, stood: Self) -> Self;
}

/// The screen as it was shown, which what changed is told from, and the browser's own change of the store, if it made one.
#[derive(Serialize, Deserialize, JsonSchema)]
#[schemars(rename = "Since")]
#[serde(deny_unknown_fields)]
pub struct Since<S> {
    pub was: S,
    pub own: Option<OwnChange<S>>,
}

/// A change the browser made: the screen as it stood before it, and when the store changed by it, or was last heard to.
/// What differs since then is its own: on the day it is told of as shown already, and on a page so too, unless the page
/// had something marked, beside which it then shows. When the store changed again since, nothing is taken for its own.
#[derive(Serialize, Deserialize, JsonSchema)]
#[schemars(rename = "OwnChange")]
#[serde(deny_unknown_fields)]
pub struct OwnChange<S> {
    pub stood: S,
    pub at: u64,
}

/// What they answer when given the screen as it was shown: the screen now, the same with what changed marked, if
/// anything did, and, past a change of the browser's own, what is told from next. A page first asked for is told from
/// the version last seen, `was`, and `uncompared` says that it cannot be read any more.
#[derive(Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(rename = "Followed")]
pub struct Followed<S, M> {
    pub now: S,
    pub marked: Option<M>,
    pub was: Option<S>,
    pub uncompared: Option<String>,
}

pub struct Drawn<S> {
    pub now: S,
    pub seen: Option<S>,
    pub is_compared: bool,
}

impl<S> From<S> for Drawn<S> {
    fn from(now: S) -> Drawn<S> {
        Drawn { now, seen: None, is_compared: true }
    }
}

pub(crate) fn opened<S: Follows>(Drawn { now, seen, is_compared }: Drawn<S>) -> Followed<S, S::Marked> {
    let uncompared = (!is_compared).then(|| NOT_COMPARED.to_owned());
    let marked = seen.as_ref().and_then(|was| now.marked(was));
    Followed { now, marked, was: seen, uncompared }
}

pub(crate) fn told_since<S: Follows>(Since { was, own }: Since<S>, now: S) -> Followed<S, S::Marked> {
    let own = own.map(|own| now.told(&was, own.stood));
    let marked = now.marked(own.as_ref().unwrap_or(&was));
    Followed { now, marked, was: own, uncompared: None }
}

impl<S: Shareable, M> Shareable for Followed<S, M> {
    fn may_be_shown(&self) -> bool {
        self.now.may_be_shown() && self.was.as_ref().is_none_or(Shareable::may_be_shown)
    }
}
