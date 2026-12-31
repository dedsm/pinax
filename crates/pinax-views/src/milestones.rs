use pinax_kernel::relpath::RelPath;
use pinax_links::generated::Catalog;
use pinax_pages::milestones::Milestone;
use pinax_pages::query::{Listed, is_over, open_milestones};
use schemars::JsonSchema;
use serde::Serialize;

use crate::contract::{Contract, SchemaName};
use crate::head::{Made, StoreHead};
use crate::links::{Named, PageRef};

const NO_CODE: &str = "(no code yet: a commit gives it one)";

const NO_DATE: &str = "no date";

fn code(of: &Milestone) -> String {
    of.code.as_ref().map_or_else(|| NO_CODE.to_owned(), ToString::to_string)
}

pub fn text(milestones: &[Milestone]) -> String {
    if milestones.is_empty() {
        return "no milestones\n".to_owned();
    }
    let line = |of: &Milestone| {
        let tick = if of.ticked { "x" } else { " " };
        let date = of.dated.map(|date| format!("{date} — ")).unwrap_or_default();
        format!("{}  [{tick}] {date}{}\n", code(of), of.text)
    };
    milestones.iter().map(line).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Open {
    reference: String,
    page: Named,
    milestone: Milestone,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenMilestones(Vec<Open>);

impl OpenMilestones {
    pub fn new(pages: &[Listed], catalog: &Catalog, sensitive: &dyn Fn(&RelPath) -> bool) -> OpenMilestones {
        let of_a_page = |listed: &Listed| {
            let page = Named::new(&listed.path, Some(&listed.page), sensitive(&listed.path));
            let reference = catalog.reference(&listed.path).to_owned();
            let open =
                |of: &Milestone| Open { reference: reference.clone(), page: page.clone(), milestone: of.clone() };
            open_milestones(listed).map(open).collect::<Vec<_>>()
        };
        let going_on = pages.iter().filter(|listed| !is_over(&listed.path, Some(&listed.page)));
        let mut open: Vec<Open> = going_on.flat_map(of_a_page).collect();
        open.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
        OpenMilestones(open)
    }

    pub fn text(&self) -> String {
        if self.0.is_empty() {
            return "no open milestones\n".to_owned();
        }
        self.0.iter().map(Open::line).collect()
    }
}

impl Open {
    fn sort_key(&self) -> impl Ord {
        let dated = self.milestone.dated;
        (dated.is_none(), dated, &self.reference)
    }

    fn line(&self) -> String {
        let Open { reference, milestone, .. } = self;
        let date = milestone.dated.map_or_else(|| NO_DATE.to_owned(), |date| date.to_string());
        format!("{date}  {}  [[{reference}]] — {}\n", code(milestone), milestone.text)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MilestoneList {
    OfAPage(Named, Vec<Milestone>),
    Open(OpenMilestones),
}

impl MilestoneList {
    pub fn document(view: Option<&MilestoneList>, made: Made, store: StoreHead) -> MilestonesDoc {
        let entry = |page: &Named, of: &Milestone| MilestoneEntry {
            page: page.page_ref(),
            code: of.code.as_ref().map(ToString::to_string),
            date: of.dated.map(|date| date.to_string()),
            text: of.text.clone(),
            reached: of.ticked,
        };
        let (page, milestones) = match view {
            None => (None, Vec::new()),
            Some(MilestoneList::OfAPage(page, of)) => {
                (Some(page.page_ref()), of.iter().map(|of| entry(page, of)).collect())
            }
            Some(MilestoneList::Open(OpenMilestones(open))) => {
                (None, open.iter().map(|of| entry(&of.page, &of.milestone)).collect())
            }
        };
        MilestonesDoc {
            schema: SchemaName::default(),
            date: made.date,
            generated_at: made.generated_at,
            store,
            page,
            milestones,
        }
    }
}

/// A milestone and the page it is on. `code` is null until a commit gives it one, `date` when it has none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct MilestoneEntry {
    pub page: PageRef,
    pub code: Option<String>,
    pub date: Option<String>,
    pub text: String,
    pub reached: bool,
}

/// pinax.milestones/2: the milestones of a page, or with no page asked for, where `page` is null, each that is not reached of every page
/// that is not over, by date and then by page, those with no date last. Every key is always present; consumers ignore unknown keys.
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
    const MAJOR: u32 = 2;
}
