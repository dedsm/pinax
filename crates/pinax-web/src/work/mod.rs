use pinax_views::change::milestone::{MilestoneChosen, MilestoneWanted};
use pinax_views::change::{Chosen, Wanted};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::shared::answer::{Request, Status};
use crate::shared::asks::Offer;
use crate::shared::curtain::Sight;
use crate::shared::saving::{Of, Outcome};

type Changes<'a> = dyn Fn(Sight<'_>, &str, Chosen) -> Outcome<'a> + 'a;

type MilestoneChanges<'a> = dyn Fn(Sight<'_>, &str, &MilestoneChosen) -> Outcome<'a> + 'a;

pub struct Asks<'a> {
    pub change: Box<Changes<'a>>,
    pub milestone: Box<MilestoneChanges<'a>>,
}

impl<'a> Asks<'a> {
    pub(crate) fn offers(&self, request: &Request) -> Option<Offer<'_, 'a>> {
        Some(match request.path.as_str() {
            "/api/change" => Offer::takes(|run, asked| {
                let ChangeAsked { path, change } = asked.body()?;
                let chosen = change.chosen().ok_or(Status::Unreadable)?;
                Ok(run.makes(Of::Page, asked.sight, || (self.change)(asked.sight, &path, chosen)))
            }),
            "/api/milestone" => Offer::takes(|run, asked| {
                let MilestoneAsked { path, change } = asked.body()?;
                let chosen = change.chosen().ok_or(Status::Unreadable)?;
                Ok(run.makes(Of::Page, asked.sight, || (self.milestone)(asked.sight, &path, &chosen)))
            })
            .private(),
            _ => return None,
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

/// A change the browser asks for of a page's milestones.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MilestoneAsked {
    pub path: String,
    pub change: MilestoneWanted,
}
