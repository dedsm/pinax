pub(crate) mod others;

use std::collections::BTreeMap;

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_links::graph::{ancestors, descendants};
use pinax_meetings::evidence::about;
use pinax_meetings::meet::title;
use pinax_meetings::state::{is_series, meeting_of};
use pinax_pages::page::{Page, Value};
use pinax_pages::query::{Listed, is_finished};
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::{Attention, Horizon, Kind, ShapeTag, Status};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use strum::{IntoStaticStr, VariantArray};

use crate::words::{counted, dated, days_to};

type Node = (RelPath, Page);

const NO_GOAL: &str = "none";

/// A list of the side bar, by the word of its address.
#[derive(Clone, Copy, Debug, PartialEq, Eq, IntoStaticStr, VariantArray, Serialize, Deserialize, JsonSchema)]
#[strum(serialize_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum ListName {
    Goals,
    Projects,
    Areas,
    People,
    Meetings,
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
            PageKind::Initiative | PageKind::Project | PageKind::Organisation | PageKind::Page => Some(ListName::Other),
            PageKind::Review => None,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            ListName::Goals => "Goals",
            ListName::Projects => "Projects",
            ListName::Areas => "Areas",
            ListName::People => "People",
            ListName::Meetings => "Meetings",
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum WorkKind {
    Goal,
    Initiative,
    Project,
    Area,
}

/// What a page is, which its icon says: a review is evidence too, and a page is any other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum PageKind {
    Goal,
    Initiative,
    Project,
    Area,
    Person,
    Meeting,
    Organisation,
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
    pub(crate) fn of(node: &Node, index: &RefIndex<'_>) -> PageKind {
        let page = &node.1;
        if about(page, index).is_some() {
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
            None => PageKind::Page,
        }
    }
}

/// The side bar: today, the lists with their counts, then the open work as a tree.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SideWords {
    pub today: String,
    pub lists: Vec<Entry>,
    pub heading: String,
    pub work: Vec<Branch>,
}

/// A row of a list: what is said under its title, and at its right.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ListRow {
    pub title: String,
    pub path: String,
    pub kind: PageKind,
    pub line: Option<String>,
    pub at: Option<AtRight>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AtRight {
    pub said: String,
    pub presses: Presses,
}

/// How what is said at a row's right presses, which its colour says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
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
}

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

fn kind_of(page: &Page) -> Option<Kind> {
    page.text("kind").and_then(|kind| kind.parse().ok())
}

fn status_of(page: &Page) -> Option<Status> {
    page.text("status").and_then(|status| status.parse().ok())
}

fn is_focus(page: &Page) -> bool {
    page.text("attention") == Some(Attention::Focus.name())
}

fn is_tree_work(page: &Page, index: &RefIndex<'_>) -> bool {
    !is_finished(page)
        && about(page, index).is_none()
        && matches!(kind_of(page), Some(Kind::Goal | Kind::Initiative | Kind::Project))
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
    match status_of(page) {
        _ if is_focus(page) => Some(0),
        Some(Status::Active) => Some(1),
        Some(Status::Blocked) => Some(2),
        Some(Status::Planned | Status::Idea) => Some(3),
        _ => None,
    }
}

pub(crate) fn above<'a>(page: &Page, index: &RefIndex<'a>) -> Option<&'a str> {
    let (path, parent) = index.parent_of(page).filter(|(_, parent)| about(parent, index).is_none())?;
    Some(title(path, parent))
}

fn is_counted(list: ListName, node: &Node, index: &RefIndex<'_>) -> bool {
    !is_finished(&node.1)
        && ListName::of(node, index) == Some(list)
        && (list != ListName::Meetings || meeting_of(node, index).is_some())
}

pub fn side(nodes: &[(RelPath, Page)], today: Date, id: &dyn Fn(&RelPath) -> String) -> SideWords {
    let index = RefIndex::of(nodes);
    let count = |list| Some(nodes.iter().filter(|node| is_counted(list, node, &index)).count());
    let counts = ListName::VARIANTS.iter().map(|&list| (list, count(list))).collect();
    SideWords { work: Tree { nodes, today }.branches(id), ..SideWords::unread(counts) }
}

impl<'a> Work<'a> {
    pub fn new(pages: &'a [Listed], today: Date, quiet: &'a BTreeMap<RelPath, i64>) -> Work<'a> {
        let nodes = pages.iter().map(|listed| (listed.path.clone(), listed.page.clone())).collect();
        Work { pages, nodes, today, quiet }
    }

    fn when(&self, placed: &Placed) -> Option<AtRight> {
        let due = placed.due?;
        Some(if placed.late {
            AtRight { said: days_to(due.days_since(self.today)), presses: Presses::Late }
        } else {
            AtRight::plain(format!("Due {}", dated(due, Some(self.today.year()))))
        })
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

    pub fn list(&self, list: ListName) -> ListWords {
        let groups = match list {
            ListName::Goals => self.goals(),
            ListName::Projects => self.projects(),
            ListName::Areas => self.areas(),
            ListName::People => self.people(),
            ListName::Meetings => self.meetings(),
            ListName::Other => self.other(),
        };
        ListWords {
            list,
            title: list.title().to_owned(),
            narrow: "Narrow down".to_owned(),
            none: "No title here holds those words.".to_owned(),
            groups: groups
                .into_iter()
                .filter(|(_, rows)| !rows.is_empty())
                .map(|(name, rows)| ListGroup { name: name.to_owned(), rows })
                .collect(),
        }
    }

    fn goals(&self) -> Vec<(&'static str, Vec<ListRow>)> {
        let open = self.open_of(ListName::Goals);
        [(Horizon::Quarter, "This quarter"), (Horizon::Half, "This half"), (Horizon::Year, "This year")]
            .into_iter()
            .map(|(horizon, name)| {
                let rows = open.iter().filter(|(listed, _)| Horizon::of(&listed.page) == horizon);
                (name, rows.map(|(listed, placed)| self.goal(listed, placed)).collect())
            })
            .collect()
    }

    fn goal(&self, listed: &Listed, placed: &Placed) -> ListRow {
        let milestones = &listed.milestones;
        let line = if milestones.is_empty() {
            said_of(&listed.page, "summary")
        } else {
            let reached = milestones.iter().filter(|milestone| milestone.ticked).count();
            let next = milestones.iter().filter(|m| !m.ticked).filter_map(|m| m.dated.as_ref()).min_by_key(|d| d.0);
            let mut line = format!("{reached} of {} milestones reached", milestones.len());
            if let Some((_, text)) = next {
                line.push_str(&format!(". Next: {text}"));
            }
            Some(line)
        };
        row(&listed.path, placed, PageKind::Goal, line, self.when(placed))
    }

    fn projects(&self) -> Vec<(&'static str, Vec<ListRow>)> {
        let index = RefIndex::of(&self.nodes);
        let mut groups: Vec<(&'static str, Vec<ListRow>)> =
            ["In focus", "Active", "Blocked", "Not started"].into_iter().map(|name| (name, Vec::new())).collect();
        for (listed, placed) in self.open_of(ListName::Projects) {
            let Some(at) = project_group(&listed.page) else { continue };
            let Some(kind) = work_kind(&listed.page) else { continue };
            let line = said_of(&listed.page, "next")
                .map(|next| format!("Next: {next}"))
                .or_else(|| Some(format!("Under {}", above(&listed.page, &index)?)));
            let quiet = || {
                let days = self.quiet.get(&listed.path)?;
                Some(AtRight::plain(format!("Quiet for {}", counted(*days))))
            };
            let right = self.when(&placed).or_else(quiet);
            groups[at].1.push(row(&listed.path, &placed, kind.into(), line, right));
        }
        groups
    }

    fn areas(&self) -> Vec<(&'static str, Vec<ListRow>)> {
        let index = RefIndex::of(&self.nodes);
        let mut areas = self.open_of(ListName::Areas);
        areas.sort_by_key(|(listed, placed)| (placed.title.to_lowercase(), listed.path.clone()));
        let rows = areas.iter().map(|(listed, placed)| {
            let node = (listed.path.clone(), listed.page.clone());
            let open =
                descendants(&node, &self.nodes).into_iter().filter(|(_, page)| is_tree_work(page, &index)).count();
            row(
                &listed.path,
                placed,
                PageKind::Area,
                said_of(&listed.page, "summary"),
                Some(AtRight::plain(format!("{open} open"))),
            )
        });
        vec![("All areas", rows.collect())]
    }
}

fn row(path: &RelPath, placed: &Placed, kind: PageKind, line: Option<String>, at: Option<AtRight>) -> ListRow {
    ListRow { title: placed.title.clone(), path: path.to_string(), kind, line, at }
}

impl Tree<'_> {
    fn branches(&self, id: &dyn Fn(&RelPath) -> String) -> Vec<Branch> {
        let index = RefIndex::of(self.nodes);
        let work: BTreeMap<&RelPath, &Node> =
            self.nodes.iter().filter(|(_, page)| is_tree_work(page, &index)).map(|node| (&node.0, node)).collect();
        let mut up: BTreeMap<&RelPath, &RelPath> = work
            .values()
            .filter_map(|node| {
                let above = ancestors(node, &index).into_iter().find(|(path, _)| work.contains_key(path))?;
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
        (branch, holds || is_focus(page))
    }
}

impl SideWords {
    pub fn unread(counts: Vec<(ListName, Option<usize>)>) -> SideWords {
        SideWords {
            today: "Today".to_owned(),
            lists: counts
                .into_iter()
                .map(|(list, count)| Entry { list, name: list.title().to_owned(), count })
                .collect(),
            heading: "Your work".to_owned(),
            work: Vec::new(),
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
}
