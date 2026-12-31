use pinax_kernel::date::Date;
use pinax_meetings::evidence::is_review_or_evidence;
use pinax_pages::milestones::{Milestone, SectionPlace, Shown, has_milestones};
use pinax_pages::page::Page;
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::Kind;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Standing, a_line, again, due_said};
use crate::page::{is_kept_with_a_meeting, kind_of};
use crate::words::dated;

pub const NONE_YET: &str = "None yet. A milestone is something you can say was reached or not, by a day.";

/// A milestone as its page shows it: how many stand before it, its words, its day as the page writes it when it has
/// one, and whether it is reached. A change of it names it so, and is made while it reads the same.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MilestoneShown {
    pub nth: usize,
    pub text: String,
    #[serde(deserialize_with = "Option::deserialize")]
    pub on: Option<String>,
    pub reached: bool,
}

/// What is asked of a page's milestones: that one is reached or is not after all, that one has another day, or that
/// one is added.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum MilestoneWanted {
    Reached(MilestoneShown),
    Reopened(MilestoneShown),
    Dated(Dating),
    Added(Adding),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Dating {
    pub milestone: MilestoneShown,
    pub to: String,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Adding {
    pub text: String,
    pub on: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MilestoneChosen {
    Reached(Shown),
    Reopened(Shown),
    Dated(Shown, Date),
    Added { on: Date, text: String },
}

pub fn can_change_milestones(page: &Page, index: &RefIndex<'_>) -> bool {
    has_milestones(page)
        && Standing::of(page).is_some()
        && !is_review_or_evidence(page)
        && !is_kept_with_a_meeting(page, index)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MilestonesShown {
    Held(Vec<(usize, MilestoneShown)>),
    NoneAt(usize),
    NoneBefore(Option<usize>),
}

pub fn milestones_shown(
    page: &Page,
    index: &RefIndex<'_>,
    held: &[Milestone],
    place: SectionPlace,
) -> Option<MilestonesShown> {
    let is_offered = can_change_milestones(page, index) && (kind_of(page) != Some(Kind::Area) || !held.is_empty());
    let shown = |(nth, of): (usize, &Milestone)| {
        let (text, on) = (of.text.clone(), of.dated.map(|on| on.to_string()));
        (of.line, MilestoneShown { nth, text, on, reached: of.ticked })
    };
    is_offered.then(|| match place {
        _ if !held.is_empty() => MilestonesShown::Held(held.iter().enumerate().map(shown).collect()),
        SectionPlace::At(line) => MilestonesShown::NoneAt(line),
        SectionPlace::Before(line) => MilestonesShown::NoneBefore(Some(line)),
        SectionPlace::Last => MilestonesShown::NoneBefore(None),
    })
}

impl MilestoneShown {
    fn chosen(&self) -> Option<Shown> {
        let on = self.on.as_deref().map(str::parse).transpose().ok()?;
        Some(Shown { nth: self.nth, text: self.text.clone(), on, reached: self.reached })
    }
}

impl MilestoneWanted {
    pub fn chosen(&self) -> Option<MilestoneChosen> {
        Some(match self {
            MilestoneWanted::Reached(of) => MilestoneChosen::Reached(of.chosen()?),
            MilestoneWanted::Reopened(of) => MilestoneChosen::Reopened(of.chosen()?),
            MilestoneWanted::Dated(Dating { milestone, to }) => {
                MilestoneChosen::Dated(milestone.chosen()?, to.parse().ok()?)
            }
            MilestoneWanted::Added(Adding { text, on }) => {
                MilestoneChosen::Added { on: on.parse().ok()?, text: a_line(text)?? }
            }
        })
    }
}

impl MilestoneChosen {
    pub fn text(&self) -> &str {
        match self {
            MilestoneChosen::Reached(of) | MilestoneChosen::Reopened(of) | MilestoneChosen::Dated(of, _) => &of.text,
            MilestoneChosen::Added { text, .. } => text,
        }
    }

    pub fn is_so_already(&self) -> bool {
        match self {
            MilestoneChosen::Reached(of) => of.reached,
            MilestoneChosen::Reopened(of) => !of.reached,
            MilestoneChosen::Dated(of, to) => of.on == Some(*to),
            MilestoneChosen::Added { .. } => false,
        }
    }

    pub fn made(&self, today: Date) -> String {
        let did = match self {
            MilestoneChosen::Reached(_) => "reached".to_owned(),
            MilestoneChosen::Reopened(_) => "not reached any more".to_owned(),
            MilestoneChosen::Dated(_, to) => format!("moved to {}", dated(*to, Some(today.year()))),
            MilestoneChosen::Added { .. } => "added".to_owned(),
        };
        format!("{}: {did}.", self.text())
    }

    pub fn undone(&self, today: Date) -> String {
        let holds = match self {
            MilestoneChosen::Reached(_) => "is not reached".to_owned(),
            MilestoneChosen::Reopened(_) => "is reached".to_owned(),
            MilestoneChosen::Dated(of, _) => due_said(of.on, today),
            MilestoneChosen::Added { .. } => "is taken away".to_owned(),
        };
        again(self.text(), &holds)
    }

    pub fn changed_since(&self) -> String {
        let text = self.text();
        format!("“{text}” was changed or taken away since this page was read. The page shows what it is now.")
    }

    pub fn not_committed(&self, path: &str) -> String {
        let text = self.text();
        format!("The line of “{text}” is not committed yet. Run `pinax commit {path}` first, then try again.")
    }
}
