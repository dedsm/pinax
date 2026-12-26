use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::shared::answer::Request;
use crate::shared::asks::Offer;
use crate::shared::curtain::{Shareable, shareable};
use crate::shared::ports::Tell;
use crate::shared::run::Run;

pub struct Asks {
    pub turned: Tell,
}

shareable! {
    Privacy => true,
}

impl Asks {
    pub(crate) fn offers<'a>(&self, request: &Request) -> Option<Offer<'_, 'a>> {
        if request.path != "/api/privacy" {
            return None;
        }
        if request.method == "POST" {
            return Some(Offer::takes(|run, asked| {
                let PrivacyAsked { hidden } = asked.body()?;
                self.hides(run, hidden);
                Ok(run.says(&Privacy { hidden, meeting: false }))
            }));
        }
        let page = request.given("page");
        Some(Offer::reads(|run, _| {
            let meeting = page.is_some_and(|page| (run.is_meeting)(&page));
            Ok(run.says(&Privacy { hidden: run.curtain.is_drawn(), meeting }))
        }))
    }

    fn hides(&self, run: &mut Run<'_>, is_hidden: bool) {
        if run.curtain.turns(is_hidden) {
            run.news.turns();
            (self.turned)();
        }
    }
}

/// Whether what is private is hidden, and whether the page asked of is a `meeting`, which can be shown alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Privacy {
    pub hidden: bool,
    pub meeting: bool,
}

/// What is private is to be hidden, or to be shown again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PrivacyAsked {
    pub hidden: bool,
}
