use pinax_views::find::{Among, FoundWords};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::shared::answer::Request;
use crate::shared::asks::Offer;
use crate::shared::curtain::{Shareable, Sight, shareable};

type Finds<'a> = dyn Fn(Sight<'_>, &str, Among) -> FoundWords + 'a;

pub struct Asks<'a> {
    pub find: Box<Finds<'a>>,
}

shareable! {
    FoundWords => true,
}

impl<'a> Asks<'a> {
    pub(crate) fn offers(&self, request: &Request) -> Option<Offer<'_, 'a>> {
        (request.path == "/api/find").then(|| {
            Offer::takes(|run, asked| {
                let Sought { words, among } = asked.body()?;
                Ok(run.says(&(self.find)(asked.sight, &words, among)))
            })
        })
    }
}

/// The words typed to find a page, in the body of what asks for them, and among which pages it is sought.
#[derive(Serialize, Deserialize, JsonSchema)]
pub struct Sought {
    pub words: String,
    pub among: Among,
}
