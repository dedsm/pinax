use pinax_pages::milestones::Milestone;
use schemars::JsonSchema;
use serde::Serialize;

use crate::contract::{Contract, SchemaName};
use crate::head::{Made, StoreHead};
use crate::links::{Named, PageRef};

const NO_CODE: &str = "(no code yet: a commit gives it one)";

pub fn text(milestones: &[Milestone]) -> String {
    if milestones.is_empty() {
        return "no milestones\n".to_owned();
    }
    let line = |of: &Milestone| {
        let code = of.code.as_ref().map_or_else(|| NO_CODE.to_owned(), ToString::to_string);
        let tick = if of.ticked { "x" } else { " " };
        let date = of.dated.map(|date| format!("{date} — ")).unwrap_or_default();
        format!("{code}  [{tick}] {date}{}\n", of.text)
    };
    milestones.iter().map(line).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MilestoneList {
    pub of: Named,
    pub milestones: Vec<Milestone>,
}

impl MilestoneList {
    pub fn document(view: Option<&MilestoneList>, made: Made, store: StoreHead) -> MilestonesDoc {
        let entry = |of: &Milestone| MilestoneEntry {
            code: of.code.as_ref().map(ToString::to_string),
            date: of.dated.map(|date| date.to_string()),
            text: of.text.clone(),
            reached: of.ticked,
        };
        MilestonesDoc {
            schema: SchemaName::default(),
            date: made.date,
            generated_at: made.generated_at,
            store,
            page: view.map(|view| view.of.page_ref()),
            milestones: view.map(|view| view.milestones.iter().map(entry).collect()).unwrap_or_default(),
        }
    }
}

/// A milestone of a page, in the page's order. `code` is null until a commit gives it one, `date` when it has none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct MilestoneEntry {
    pub code: Option<String>,
    pub date: Option<String>,
    pub text: String,
    pub reached: bool,
}

/// pinax.milestones/1: the milestones of a page. Every key is always present; consumers ignore unknown keys.
#[derive(Serialize, JsonSchema)]
pub struct MilestonesDoc {
    pub schema: SchemaName<MilestonesDoc>,
    pub date: String,
    pub generated_at: String,
    pub store: StoreHead,
    pub page: Option<PageRef>,
    pub milestones: Vec<MilestoneEntry>,
}

impl Contract for MilestonesDoc {
    const NAME: &'static str = "pinax.milestones";
    const MAJOR: u32 = 1;
}
