use pinax_views::change::{Chosen, Wanted};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::shared::answer::{Request, Status};
use crate::shared::asks::Offer;
use crate::shared::curtain::Sight;
use crate::shared::saving::{Of, Outcome};

type Changes<'a> = dyn Fn(Sight<'_>, &str, Chosen) -> Outcome<'a> + 'a;

pub struct Asks<'a> {
    pub change: Box<Changes<'a>>,
}

impl<'a> Asks<'a> {
    pub(crate) fn offers(&self, request: &Request) -> Option<Offer<'_, 'a>> {
        (request.path == "/api/change").then(|| {
            Offer::takes(|run, asked| {
                let ChangeAsked { path, change } = asked.body()?;
                let chosen = change.chosen().ok_or(Status::Unreadable)?;
                Ok(run.makes(Of::Page, asked.sight, || (self.change)(asked.sight, &path, chosen)))
            })
        })
    }
}

/// A change the browser asks for: a page of work, and one fact of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangeAsked {
    pub path: String,
    pub change: Wanted,
}
