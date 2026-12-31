pub(crate) mod others;
pub(crate) mod reviews;

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_links::graph::{ancestors, descendants};
use pinax_meetings::cycles::Cycle;
use pinax_meetings::evidence::is_review_or_evidence;
use pinax_meetings::meet::title;
use pinax_meetings::state::{is_series, meeting_of};
use pinax_pages::page::{Page, Value};
use pinax_pages::query::{Listed, is_finished};
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::{Horizon, Kind, ShapeTag};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use strum::{IntoStaticStr, VariantArray};

use crate::change::{Changeable, Is};
use crate::changed::ChangedEntry;
use crate::inbox::InboxEntry;
use crate::page::{FactOf, Reached, is_in_focus, kind_of, status_of, summary};
use crate::words::{counted, dated, due};

pub(crate) type Node = (RelPath, Page);

type Groups = Vec<(&'static str, Vec<ListRow>)>;

pub(crate) const NARROW: &str = "Narrow down";

pub(crate) const NONE_HOLDS: &str = "No title here holds those words.";

const NO_GOAL: &str = "none";

/// A list of the side bar, by the word of its address.
#[derive(Clone, Copy, Debug, PartialEq, Eq, IntoStaticStr, VariantArray, Serialize, Deserialize, JsonSchema)]
#[strum(serialize_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum ListName {
    Goals,
    Projects,
    Tasks,
    Areas,
    People,
    Meetings,
    Reviews,
    Other,
}

impl ListName {
    pub fn named(word: &str) -> Option<ListName> {
        ListName::VARIANTS.iter().copied().find(|list| <&str>::from(list) == word)
    }

    pub fn of(node: &Node, index: &RefIndex<'_>) -> Option<ListName> {
        match PageKind::of(node, index) {
            PageKind::Goal => Some(ListName::Goals),
            PageKind::Initiative | PageKind::Project if is_finished(&node.1) || project_group(&node.1).is_some() => {
                Some(ListName::Projects)
            }
            PageKind::Area => Some(ListName::Areas),
            PageKind::Person => Some(ListName::People),
            PageKind::Meeting => Some(ListName::Meetings),
            PageKind::Initiative
            | PageKind::Project
            | PageKind::Organisation
            | PageKind::Event
            | PageKind::Map
            | PageKind::Page => Some(ListName::Other),
            PageKind::Review => Some(ListName::Reviews),
        }
    }

    // D-076
    pub fn may_be_shown(self) -> bool {
        match self {
            ListName::Goals | ListName::Projects | ListName::Areas | ListName::Other => true,
            ListName::Tasks | ListName::People | ListName::Meetings | ListName::Reviews => false,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            ListName::Goals => "Goals",
            ListName::Projects => "Projects",
            ListName::Tasks => "Tasks",
            ListName::Areas => "Areas",
            ListName::People => "People",
            ListName::Meetings => "Meetings",
            ListName::Reviews => "Reviews",
            ListName::Other => "Other pages",
        }
    }
}

/// What the side bar says of a list: how many rows it holds, unless the store cannot be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Entry {
    pub list: ListName,
    pub name: String,
    pub count: Option<usize>,
}

/// A goal, an initiative or a project of the tree, or the group of those under no goal, which has no path. `id` is
/// all the browser keeps of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Branch {
    pub id: String,
    pub title: String,
    pub page: Option<BranchPage>,
    pub unfolded: bool,
    pub under: Vec<Branch>,
}

/// The page a branch is of: the group of those under no goal is of none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BranchPage {
    pub path: String,
    pub kind: WorkKind,
}

/// The kind of a piece of work, which its icon says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum WorkKind {
    Goal,
    Initiative,
    Project,
    Area,
}

/// What a page is, which its icon says: a review is evidence too, and a page is any other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum PageKind {
    Goal,
    Initiative,
    Project,
    Area,
    Person,
    Meeting,
    Organisation,
    Event,
    Map,
    Review,
    Page,
}

impl From<WorkKind> for PageKind {
    fn from(kind: WorkKind) -> PageKind {
        match kind {
            WorkKind::Goal => PageKind::Goal,
            WorkKind::Initiative => PageKind::Initiative,
            WorkKind::Project => PageKind::Project,
            WorkKind::Area => PageKind::Area,
        }
    }
}

impl PageKind {
    pub fn of(node: &Node, index: &RefIndex<'_>) -> PageKind {
        let page = &node.1;
        if is_review_or_evidence(page) {
            return PageKind::Review;
        }
        if ShapeTag::Person.on(page) {
            return PageKind::Person;
        }
        if is_series(page) || meeting_of(node, index).is_some() {
            return PageKind::Meeting;
        }
        match work_kind(page) {
            Some(kind) => kind.into(),
            None if ShapeTag::Org.on(page) => PageKind::Organisation,
            None if ShapeTag::Event.on(page) => PageKind::Event,
            None => match kind_of(page) {
                Some(Kind::Moc) => PageKind::Map,
                Some(Kind::Goal | Kind::Initiative | Kind::Project | Kind::Area | Kind::Resource) | None => {
                    PageKind::Page
                }
            },
        }
    }

    // D-076
    pub fn may_be_shown(self) -> bool {
        match self {
            PageKind::Goal
            | PageKind::Initiative
            | PageKind::Project
            | PageKind::Area
            | PageKind::Organisation
            | PageKind::Event
            | PageKind::Map
            | PageKind::Page => true,
            PageKind::Person | PageKind::Meeting | PageKind::Review => false,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            PageKind::Goal => "Goal",
            PageKind::Initiative => "Initiative",
            PageKind::Project => "Project",
            PageKind::Area => "Area",
            PageKind::Person => "Person",
            PageKind::Meeting => "Meeting",
            PageKind::Organisation => "Organisation",
            PageKind::Event => "Event",
            PageKind::Map => "Map",
            PageKind::Review => "Review",
            PageKind::Page => "Reference",
        }
    }
}

/// A newer Pinax than this one: what is `new` in it, whether its message was closed, `told`, and whether the page
/// `updates` this one to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NewerTold {
    pub version: String,
    pub new: Option<String>,
    pub told: bool,
    pub updates: bool,
}

/// The side bar: today, the lists with their counts, then the open work as a tree, and the `newer` Pinax the bar
/// over it tells of. There is no Inbox, and no list of what
/// is private or empty, while what is private is hidden.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SideWords {
    pub today: String,
    pub changed: Option<ChangedEntry>,
    pub inbox: Option<InboxEntry>,
    pub lists: Vec<Entry>,
    pub heading: String,
    pub work: Vec<Branch>,
    pub newer: Option<NewerTold>,
}

/// A row of a list: what is said under its title, and at its right. One with no page opens nothing. `change` is what its
/// menu changes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct ListRow {
    pub title: String,
    pub path: Option<String>,
    pub kind: PageKind,
    pub blocked: Option<String>,
    pub line: Option<String>,
    pub at: Option<AtRight>,
    pub change: Option<Changeable>,
}

/// The work under a goal or an area: the open rows, then the finished. An area's stand before its sections, a goal's
/// after its milestones. `count` is of all the open work anywhere under it, and `held` says how much of that is under
/// the rows and so is none of them.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Under {
    pub name: String,
    pub first: bool,
    pub count: usize,
    pub rows: Vec<ListRow>,
    pub held: Option<String>,
    pub finished: Vec<ListRow>,
}

impl Under {
    pub(crate) fn lists(&self, path: &RelPath) -> bool {
        self.rows.iter().chain(&self.finished).any(|row| row.path.as_deref() == Some(path.as_str()))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct AtRight {
    pub said: String,
    pub presses: Presses,
}

/// How what is said at a row's right presses, which its colour says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Presses {
    Late,
    Soon,
    Nothing,
}

impl AtRight {
    pub(crate) fn plain(said: String) -> AtRight {
        AtRight { said, presses: Presses::Nothing }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ListGroup {
    pub name: String,
    pub rows: Vec<ListRow>,
}

/// A list of one kind of page, as its screen says it; `none` is what it says when no title holds the words typed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ListWords {
    pub list: ListName,
    pub title: String,
    pub narrow: String,
    pub none: String,
    pub groups: Vec<ListGroup>,
}

struct Tree<'a> {
    nodes: &'a [Node],
    today: Date,
}

pub struct Work<'a> {
    pages: &'a [Listed],
    nodes: Vec<Node>,
    today: Date,
    quiet: &'a BTreeMap<RelPath, i64>,
    held_to_a_step: &'a BTreeSet<RelPath>,
}

static NONE_HELD: BTreeSet<RelPath> = BTreeSet::new();

struct Placed {
    due: Option<Date>,
    late: bool,
    title: String,
}

impl Placed {
    fn order(&self) -> (bool, Date, String) {
        (!self.late, self.due.unwrap_or(Date::MAX), self.title.to_lowercase())
    }
}

fn is_tree_work(page: &Page) -> bool {
    !is_finished(page)
        && !is_review_or_evidence(page)
        && matches!(kind_of(page), Some(Kind::Goal | Kind::Initiative | Kind::Project))
}

pub(crate) fn holds_tasks(page: &Page) -> bool {
    !is_finished(page) && !is_review_or_evidence(page) && work_kind(page).is_some()
}

fn count_open<'a>(under: impl IntoIterator<Item = &'a Node>) -> usize {
    under.into_iter().filter(|(_, page)| is_tree_work(page)).count()
}

fn held_under(held: usize) -> Option<String> {
    let are = if held == 1 { "is" } else { "are" };
    (held > 0).then(|| format!("{held} more {are} under the work above."))
}

fn work_kind(page: &Page) -> Option<WorkKind> {
    match kind_of(page)? {
        Kind::Goal => Some(WorkKind::Goal),
        Kind::Initiative => Some(WorkKind::Initiative),
        Kind::Project => Some(WorkKind::Project),
        Kind::Area => Some(WorkKind::Area),
        Kind::Resource | Kind::Moc => None,
    }
}

pub(crate) fn said_of(page: &Page, key: &str) -> Option<String> {
    page.get(key).filter(|value| !value.is_falsy()).map(Value::to_python_str)
}

fn placed(today: Date, path: &RelPath, page: &Page) -> Placed {
    let due = page.text("due").and_then(|due| due.parse::<Date>().ok());
    Placed { due, late: due.is_some_and(|due| due < today), title: title(path, page).to_owned() }
}

fn project_group(page: &Page) -> Option<usize> {
    match status_of(page).map(|(of, _)| of) {
        _ if is_in_focus(page) => Some(0),
        Some(FactOf::Active) => Some(1),
        Some(FactOf::Blocked) => Some(2),
        Some(FactOf::Waiting) => Some(3),
        _ => None,
    }
}

fn is_finished_work(page: &Page) -> bool {
    is_finished(page)
        && !is_review_or_evidence(page)
        && matches!(kind_of(page), Some(Kind::Goal | Kind::Initiative | Kind::Project))
}

fn node_above<'a>(page: &Page, index: &RefIndex<'a>) -> Option<&'a Node> {
    index.parent_of(page).filter(|(_, parent)| !is_review_or_evidence(parent))
}

pub(crate) fn above<'a>(page: &Page, index: &RefIndex<'a>) -> Option<&'a str> {
    node_above(page, index).map(|(path, parent)| title(path, parent))
}

fn is_counted(list: ListName, node: &Node, index: &RefIndex<'_>) -> bool {
    !is_finished(&node.1)
        && ListName::of(node, index) == Some(list)
        && (list != ListName::Meetings || meeting_of(node, index).is_some())
        && (list != ListName::Reviews || reviews::is_open(node))
}

pub fn side(
    nodes: &[(RelPath, Page)],
    cycles: &[Cycle<'_>],
    tasks: Option<usize>,
    today: Date,
    id: &dyn Fn(&RelPath) -> String,
) -> SideWords {
    let index = RefIndex::of(nodes);
    let missing = |list| cycles.iter().filter(|cycle| list == ListName::Reviews && cycle.missing).count();
    let count = |list| match list {
        ListName::Tasks => tasks,
        list => Some(nodes.iter().filter(|node| is_counted(list, node, &index)).count() + missing(list)),
    };
    let counts = ListName::VARIANTS.iter().map(|&list| (list, count(list))).collect();
    SideWords { work: Tree { nodes, today }.branches(id), ..SideWords::unread(counts) }
}

impl<'a> Work<'a> {
    pub fn new(pages: &'a [Listed], today: Date, quiet: &'a BTreeMap<RelPath, i64>) -> Work<'a> {
        let nodes = pages.iter().map(|listed| (listed.path.clone(), listed.page.clone())).collect();
        Work { pages, nodes, today, quiet, held_to_a_step: &NONE_HELD }
    }

    pub fn holding_to_a_step(self, held: &'a BTreeSet<RelPath>) -> Work<'a> {
        Work { held_to_a_step: held, ..self }
    }

    fn when(&self, placed: &Placed) -> Option<AtRight> {
        let said = due(placed.due?, self.today);
        Some(AtRight { said, presses: if placed.late { Presses::Late } else { Presses::Nothing } })
    }

    fn open_of(&self, list: ListName) -> Vec<(&Listed, Placed)> {
        let index = RefIndex::of(&self.nodes);
        let mut found: Vec<(&Listed, Placed)> = self
            .pages
            .iter()
            .zip(&self.nodes)
            .filter(|(_, node)| is_counted(list, node, &index))
            .map(|(listed, _)| (listed, placed(self.today, &listed.path, &listed.page)))
            .collect();
        found.sort_by_key(|(listed, placed)| (placed.order(), listed.path.clone()));
        found
    }

    pub fn list(&self, list: ListName, cycles: &[Cycle<'_>]) -> Option<ListWords> {
        let groups = match list {
            ListName::Goals => self.goals(),
            ListName::Projects => self.projects(),
            ListName::Tasks => return None,
            ListName::Areas => self.areas(),
            ListName::People => self.people(),
            ListName::Meetings => self.meetings(),
            ListName::Reviews => self.reviews(cycles),
            ListName::Other => self.other(),
        };
        Some(ListWords {
            list,
            title: list.title().to_owned(),
            narrow: NARROW.to_owned(),
            none: NONE_HOLDS.to_owned(),
            groups: groups
                .into_iter()
                .filter(|(_, rows)| !rows.is_empty())
                .map(|(name, rows)| ListGroup { name: name.to_owned(), rows })
                .collect(),
        })
    }

    fn change(&self, Listed { path, page, .. }: &Listed, index: &RefIndex<'_>) -> Option<Changeable> {
        let is = Is { quiet: self.quiet.contains_key(path), held_to_its_step: self.held_to_a_step.contains(path) };
        Changeable::of(path, page, index, self.today, is)
    }

    fn goals(&self) -> Vec<(&'static str, Vec<ListRow>)> {
        let open = self.open_of(ListName::Goals);
        let index = RefIndex::of(&self.nodes);
        [(Horizon::Quarter, "This quarter"), (Horizon::Half, "This half"), (Horizon::Year, "This year")]
            .into_iter()
            .map(|(horizon, name)| {
                let rows = open.iter().filter(|(listed, _)| Horizon::of(&listed.page) == horizon);
                (name, rows.map(|(listed, placed)| self.goal(listed, placed, &index)).collect())
            })
            .collect()
    }

    fn goal(&self, listed: &Listed, placed: &Placed, index: &RefIndex<'_>) -> ListRow {
        let line = match Reached::of(&listed.milestones) {
            None => summary(&listed.page),
            Some(Reached { done, of, next }) => {
                let next = next.map(|(_, text)| format!(". Next: {text}")).unwrap_or_default();
                Some(format!("{done} of {of} milestones reached{next}"))
            }
        };
        let row = row(&listed.path, placed, PageKind::Goal, line, self.when(placed));
        ListRow { change: self.change(listed, index), ..row }
    }

    fn projects(&self) -> Vec<(&'static str, Vec<ListRow>)> {
        let index = RefIndex::of(&self.nodes);
        let mut groups: Vec<(&'static str, Vec<ListRow>)> =
            ["In focus", "Active", "Blocked", "Not started"].into_iter().map(|name| (name, Vec::new())).collect();
        for (listed, placed) in self.open_of(ListName::Projects) {
            let Some(at) = project_group(&listed.page) else { continue };
            let Some(kind) = work_kind(&listed.page) else { continue };
            groups[at].1.push(self.project(listed, &placed, kind, &index, None));
        }
        groups
    }

    fn project(
        &self,
        listed: &Listed,
        placed: &Placed,
        kind: WorkKind,
        index: &RefIndex<'_>,
        on: Option<&RelPath>,
    ) -> ListRow {
        let line = said_of(&listed.page, "next").map(|next| format!("Next: {next}")).or_else(|| {
            let (path, parent) = node_above(&listed.page, index).filter(|(path, _)| Some(path) != on)?;
            Some(format!("Under {}", title(path, parent)))
        });
        let quiet = || {
            let days = self.quiet.get(&listed.path)?;
            Some(AtRight::plain(format!("Quiet for {}", counted(*days))))
        };
        let row = row(&listed.path, placed, kind.into(), line, self.when(placed).or_else(quiet));
        ListRow { change: self.change(listed, index), ..row }
    }

    pub fn under(&self, path: &RelPath) -> Option<Under> {
        let node = self.nodes.iter().find(|(at, _)| at == path)?;
        let (name, is_area) = match kind_of(&node.1)? {
            Kind::Goal => ("The work under it", false),
            Kind::Area => ("Open work", true),
            _ => return None,
        };
        let index = RefIndex::of(&self.nodes);
        let below: BTreeMap<&RelPath, &Node> =
            descendants(node, &self.nodes).into_iter().map(|node| (&node.0, node)).collect();
        let held = held_by(&below, &index, Some(&node.0), |page| {
            is_tree_work(page) && matches!(kind_of(page), Some(Kind::Goal | Kind::Initiative))
        });
        let mut open: Vec<(&Listed, Placed)> = Vec::new();
        let mut finished: Vec<(&Listed, Placed)> = Vec::new();
        for listed in self.pages.iter().filter(|listed| below.contains_key(&listed.path)) {
            let placed = placed(self.today, &listed.path, &listed.page);
            if is_tree_work(&listed.page) {
                if !held.contains_key(&listed.path) {
                    open.push((listed, placed));
                }
            } else if is_area && is_finished_work(&listed.page) {
                finished.push((listed, placed));
            }
        }
        open.sort_by_key(|(listed, placed)| (placed.order(), listed.path.clone()));
        finished.sort_by_key(|(listed, placed)| {
            (Reverse(finished_on(&listed.page)), placed.title.to_lowercase(), listed.path.clone())
        });
        let rows = open.iter().filter_map(|(listed, placed)| {
            let row = match work_kind(&listed.page)? {
                WorkKind::Goal => self.goal(listed, placed, &index),
                kind => self.project(listed, placed, kind, &index, Some(&node.0)),
            };
            let blocked = status_of(&listed.page).filter(|(of, _)| *of == FactOf::Blocked);
            Some(ListRow { blocked: blocked.map(|(_, said)| said.to_owned()), change: None, ..row })
        });
        let finished = finished.iter().filter_map(|(listed, placed)| {
            let (of, status) = status_of(&listed.page)?;
            let on = finished_on(&listed.page).filter(|_| of == FactOf::Done);
            let on = on.map(|on| format!(" {}", dated(on, Some(self.today.year())))).unwrap_or_default();
            let said = format!("{status}{on}");
            Some(row(&listed.path, placed, work_kind(&listed.page)?.into(), None, Some(AtRight::plain(said))))
        });
        let count = count_open(below.values().copied());
        Some(Under {
            name: name.to_owned(),
            first: is_area,
            count,
            rows: rows.collect(),
            held: held_under(count - open.len()),
            finished: finished.collect(),
        })
        .filter(|under| !under.rows.is_empty() || !under.finished.is_empty())
    }

    fn areas(&self) -> Vec<(&'static str, Vec<ListRow>)> {
        let mut areas = self.open_of(ListName::Areas);
        areas.sort_by_key(|(listed, placed)| (placed.title.to_lowercase(), listed.path.clone()));
        let rows = areas.iter().map(|(listed, placed)| {
            let node = (listed.path.clone(), listed.page.clone());
            let open = count_open(descendants(&node, &self.nodes));
            row(
                &listed.path,
                placed,
                PageKind::Area,
                summary(&listed.page),
                Some(AtRight::plain(format!("{open} open"))),
            )
        });
        vec![("All areas", rows.collect())]
    }
}

fn row(path: &RelPath, placed: &Placed, kind: PageKind, line: Option<String>, at: Option<AtRight>) -> ListRow {
    let path = Some(path.to_string());
    ListRow { title: placed.title.clone(), path, kind, blocked: None, line, at, change: None }
}

fn finished_on(page: &Page) -> Option<Date> {
    page.text("finished").and_then(|date| date.parse().ok())
}

fn held_by<'a>(
    work: &BTreeMap<&'a RelPath, &'a Node>,
    index: &RefIndex<'a>,
    root: Option<&RelPath>,
    holds: impl Fn(&Page) -> bool,
) -> BTreeMap<&'a RelPath, &'a RelPath> {
    let mut up: BTreeMap<&RelPath, &RelPath> = work
        .values()
        .filter_map(|&node| {
            let mut above = ancestors(node, index).into_iter().take_while(|(path, _)| Some(path) != root);
            let above = above.find(|(path, page)| work.contains_key(path) && holds(page))?;
            Some((&node.0, &above.0))
        })
        .collect();
    for &path in work.keys() {
        let mut chain = vec![path];
        while let Some(&above) = chain.last().and_then(|at| up.get(at)) {
            if let Some(from) = chain.iter().position(|&at| at == above) {
                if let Some(&first) = chain[from..].iter().min() {
                    up.remove(first);
                }
                break;
            }
            chain.push(above);
        }
    }
    up
}

impl Tree<'_> {
    fn branches(&self, id: &dyn Fn(&RelPath) -> String) -> Vec<Branch> {
        let index = RefIndex::of(self.nodes);
        let work: BTreeMap<&RelPath, &Node> =
            self.nodes.iter().filter(|(_, page)| is_tree_work(page)).map(|node| (&node.0, node)).collect();
        let up = held_by(&work, &index, None, |_| true);
        let mut below: BTreeMap<Option<&RelPath>, Vec<&Node>> = BTreeMap::new();
        for (path, node) in &work {
            below.entry(up.get(path).copied()).or_default().push(node);
        }
        for nodes in below.values_mut() {
            nodes.sort_by_key(|(path, page)| {
                let top_goal = !up.contains_key(path) && kind_of(page) == Some(Kind::Goal);
                (top_goal.then(|| Horizon::of(page)), placed(self.today, path, page).order(), path.clone())
            });
        }
        let roots = below.get(&None).cloned().unwrap_or_default();
        let (goals, others): (Vec<&Node>, Vec<&Node>) =
            roots.into_iter().partition(|(_, page)| kind_of(page) == Some(Kind::Goal));
        let mut tree: Vec<Branch> = goals.into_iter().map(|node| self.branch(node, &below, id).0).collect();
        if !others.is_empty() {
            let (under, focus): (Vec<Branch>, Vec<bool>) =
                others.into_iter().map(|node| self.branch(node, &below, id)).unzip();
            tree.push(Branch {
                id: NO_GOAL.to_owned(),
                title: "Under no goal".to_owned(),
                page: None,
                unfolded: focus.contains(&true),
                under,
            });
        }
        tree
    }

    fn branch(
        &self,
        node: &Node,
        below: &BTreeMap<Option<&RelPath>, Vec<&Node>>,
        id: &dyn Fn(&RelPath) -> String,
    ) -> (Branch, bool) {
        let (path, page) = node;
        let (under, focus): (Vec<Branch>, Vec<bool>) =
            below.get(&Some(path)).into_iter().flatten().map(|child| self.branch(child, below, id)).unzip();
        let holds = focus.contains(&true);
        let branch = Branch {
            id: id(path),
            title: title(path, page).to_owned(),
            page: work_kind(page).map(|kind| BranchPage { path: path.to_string(), kind }),
            unfolded: holds,
            under,
        };
        (branch, holds || is_in_focus(page))
    }
}

impl SideWords {
    pub fn unread(counts: Vec<(ListName, Option<usize>)>) -> SideWords {
        SideWords {
            today: "Today".to_owned(),
            changed: None,
            inbox: Some(InboxEntry::of(None)),
            lists: counts
                .into_iter()
                .map(|(list, count)| Entry { list, name: list.title().to_owned(), count })
                .collect(),
            heading: "Your work".to_owned(),
            work: Vec::new(),
            newer: None,
        }
    }

    // D-076
    pub fn while_shared(self) -> SideWords {
        SideWords {
            changed: self.changed.filter(|changed| changed.count != Some(0)),
            inbox: None,
            lists: self.lists.into_iter().filter(|entry| entry.list.may_be_shown() && entry.count != Some(0)).collect(),
            ..self
        }
    }

    pub fn shut() -> SideWords {
        SideWords::unread(ListName::VARIANTS.iter().map(|&list| (list, None)).collect())
    }
}

#[cfg(test)]
mod tests {
    use pinax_pages::frontmatter::parse;

    use super::*;

    fn listed(path: &str, kind: &str, parent: &str) -> Listed {
        let text = format!("---\ntitle: {path}\nkind: {kind}\nstatus: active\nparent: \"[[{parent}]]\"\n---\n");
        Listed {
            path: RelPath::new(path).expect("a path"),
            page: parse(&text).expect("a page"),
            milestones: Vec::new(),
        }
    }

    fn shown(tree: &[Branch]) -> String {
        let said = |branch: &Branch| {
            let under = shown(&branch.under);
            if under.is_empty() { branch.title.clone() } else { format!("{}({under})", branch.title) }
        };
        tree.iter().map(said).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn a_chain_that_loops_is_cut_once_and_shows_every_page_once() {
        let pages = [
            listed("projects/a.md", "project", "b"),
            listed("projects/b.md", "project", "c"),
            listed("projects/c.md", "project", "a"),
            listed("projects/d.md", "project", "c"),
            listed("projects/e.md", "project", "e"),
        ];
        let nodes: Vec<Node> = pages.into_iter().map(|listed| (listed.path, listed.page)).collect();
        let today = "2026-12-09".parse().expect("a date");
        let tree = Tree { nodes: &nodes, today }.branches(&|path| path.to_string());
        assert_eq!(
            shown(&tree),
            "Under no goal(projects/a.md(projects/c.md(projects/b.md projects/d.md)) projects/e.md)"
        );
    }

    #[test]
    fn work_under_a_page_that_loops_or_hangs_from_a_finished_one_is_in_its_list_once() {
        let done = |listed: Listed| {
            let mut page = listed.page;
            page.set("status", Value::Text("done".to_owned()));
            Listed { page, ..listed }
        };
        let pages = [
            listed("goals/g.md", "goal", "i"),
            listed("projects/i.md", "initiative", "g"),
            listed("projects/held.md", "project", "p"),
            listed("projects/p.md", "project", "i"),
            done(listed("projects/old.md", "initiative", "g")),
            listed("projects/of-old.md", "project", "old"),
            listed("areas/a.md", "area", "g"),
        ];
        let quiet = BTreeMap::new();
        let work = Work::new(&pages, "2026-12-09".parse().expect("a date"), &quiet);
        let under = |path: &str| work.under(&RelPath::new(path).expect("a path"));
        let mut review = listed("resources/n-1.md", "resource", "g");
        review.page.set("tags", Value::List(vec!["perf-review".to_owned()]));
        review.page.set("title", Value::Text("Private".to_owned()));
        let under_review = [listed("goals/g.md", "goal", "none"), review, listed("projects/x.md", "project", "n-1")];
        let work_of = Work::new(&under_review, "2026-12-09".parse().expect("a date"), &quiet);
        let line = |rows: &[ListRow]| rows[0].line.clone();
        let goal = work_of.under(&RelPath::new("goals/g.md").expect("a path")).expect("work");
        assert_eq!((goal.rows.len(), line(&goal.rows)), (1, None), "a review is not named above a page");
        assert_eq!(line(&work_of.list(ListName::Projects, &[]).expect("a list of pages").groups[0].rows), None);
        let titles = |rows: &[ListRow]| rows.iter().filter_map(|row| row.path.clone()).collect::<Vec<_>>();
        let goal = under("goals/g.md").expect("work");
        assert_eq!(
            (titles(&goal.rows), titles(&goal.finished)),
            (vec!["projects/i.md".to_owned(), "projects/of-old.md".to_owned()], vec![])
        );
        assert_eq!(under("areas/a.md"), None);
        assert_eq!(under("projects/i.md"), None, "an initiative has no such list");
    }
}
