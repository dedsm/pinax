use pinax_views::reports::ReportsWords;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::shared::answer::{Answer, Reply, Request};
use crate::shared::asks::Offer;
use crate::shared::curtain::{Shareable, Sight};
use crate::shared::following::Follows;
use crate::shared::saving::{Of, Outcome};

pub struct Asks<'a, S> {
    pub reports: Box<dyn Fn(Sight<'_>) -> S + 'a>,
    pub puts_away: Box<dyn Fn(&str) -> Outcome<'a> + 'a>,
    pub turns: Box<dyn Fn(bool) -> Outcome<'a> + 'a>,
    pub closes: Box<dyn Fn(String) + 'a>,
}

/// A report is done with: the one of this `id`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReportDone {
    pub id: String,
}

/// Agents are to write reports down, `on`, or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReportsAsked {
    pub on: bool,
}

/// The message of the reports was closed, the newest of which was written `at` this moment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReportsClosed {
    pub at: String,
}

impl Shareable for ReportsWords {
    fn may_be_shown(&self) -> bool {
        self.reports.is_empty() && self.unread.is_none()
    }
}

pub(crate) fn is_a_place(path: &str) -> bool {
    path == "/reports"
}

impl<'a, S> Asks<'a, S> {
    pub(crate) fn offers(&self, request: &Request) -> Option<Offer<'_, 'a>>
    where
        S: Follows,
    {
        Some(match request.path.as_str() {
            "/api/reports" => {
                Offer::follows(|run, asked| run.shows(asked, || Some((self.reports)(asked.sight).into())))
            }
            "/api/reports/done" => Offer::takes(|run, asked| {
                let ReportDone { id } = asked.body()?;
                Ok(run.makes(Of::Private, asked.sight, || (self.puts_away)(&id)))
            })
            .private(),
            "/api/reports/wanted" => Offer::takes(|run, asked| {
                let ReportsAsked { on } = asked.body()?;
                Ok(run.makes(Of::Private, asked.sight, || (self.turns)(on)))
            }),
            "/api/reports/told" => Offer::takes(|_, asked| {
                let ReportsClosed { at } = asked.body()?;
                (self.closes)(at);
                Ok(Reply::Answer(Answer::nothing_yet()))
            })
            .private(),
            _ => return None,
        })
    }
}
