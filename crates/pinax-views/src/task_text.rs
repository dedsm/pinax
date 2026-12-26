use std::collections::BTreeSet;

use pinax_attention::briefing::unread_tasks;
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_links::graph::ancestors;
use pinax_links::resolved::Files;
use pinax_meetings::evidence::is_review_or_evidence;
use pinax_meetings::meet::title;
use pinax_meetings::state::{meeting_of, people_of};
use pinax_pages::page::Page;
use pinax_pages::resolve::RefIndex;
use pinax_tasks::context::{Contexts, Mention};
use pinax_tasks::people::{People, Tags};
use pinax_tasks::task::{PermanentId, Task, Unread};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::change::{DayOffered, Settles, days, said, settled_as};
use crate::day_text::source;
use crate::find::Among;
use crate::inbox::PageNamed;
use crate::page::{names_one_of, private_pages};
use crate::words::{capital, counted, dated, days_to, listed_in_words, month};
use crate::work::{AtRight, ListName, NARROW, NONE_HOLDS, Presses};

type Node = (RelPath, Page);

pub const TASKS_AT: &str = "tasks/";

const NO_TASK: &str = "No tasks here yet";

pub fn task_path(uuid: &str) -> String {
    format!("{TASKS_AT}{uuid}")
}

pub fn task_at(path: &str) -> Option<PermanentId> {
    path.strip_prefix(TASKS_AT)?.parse().ok()
}

/// A row that opens a task: whom it is with and the page it is for or came from, and its date or how long it has been.
/// One that is finished has nothing that `settles` it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct TaskRow {
    pub path: String,
    pub title: String,
    pub line: Option<String>,
    pub at: Option<AtRight>,
    pub settles: Option<Settles>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TaskGroup {
    pub name: String,
    pub rows: Vec<TaskRow>,
}

/// The open tasks or the finished ones: how many, and by group, or that there is none.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TaskSide {
    pub name: String,
    pub count: usize,
    pub groups: Vec<TaskGroup>,
    pub nothing: Option<String>,
}

/// The list of the tasks, or why they are `unread`; `none` is what it says when no title holds the words typed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TasksWords {
    pub title: String,
    pub narrow: String,
    pub none: String,
    pub open: TaskSide,
    pub finished: TaskSide,
    pub unread: Option<String>,
}

/// The open tasks tied to a page, on that page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TasksOfPage {
    pub name: String,
    pub rows: Vec<TaskRow>,
}

/// Whom a task is with, after the words that say who owes it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct WithWhom {
    pub says: String,
    pub people: Vec<PageNamed>,
}

/// The date a task has, in words too, and the days it can be moved to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DateOfTask {
    pub due: Option<String>,
    pub said: Option<String>,
    pub days: Vec<DayOffered>,
}

/// Another open task with the same person, or for the same page, and how long it has been.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OtherTask {
    pub path: String,
    pub title: String,
    pub said: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OtherTasks {
    pub name: String,
    pub rows: Vec<OtherTask>,
}

/// A task as its screen says it: the pages `above` it, the furthest first, whom it is with and how long it has been, the
/// page it is for as `under`, the one it came `from` and what `also` is open there. One that is finished has nothing to
/// change. An `unfiled` one is with nobody and for no page, and can be put under one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TaskWords {
    pub id: String,
    pub title: String,
    pub above: Vec<PageNamed>,
    pub with: Option<WithWhom>,
    pub at: Option<AtRight>,
    pub settles: Option<Settles>,
    pub due: Option<String>,
    pub change: Option<DateOfTask>,
    pub unfiled: bool,
    pub added: Option<String>,
    pub under: Option<PageNamed>,
    pub from: Option<PageNamed>,
    pub also: Option<OtherTasks>,
}

pub struct TasksAround<'a> {
    pub pages: &'a [Node],
    pub people: &'a People<'a>,
    pub tags: &'a Tags,
    pub mentions: &'a [Mention],
    pub files: &'a Files,
    pub today: Date,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Owed,
    Waiting,
    Neither,
}

struct Told<'a> {
    task: &'a Task,
    way: Way,
    slugs: Vec<String>,
    with: Vec<&'a Node>,
    page: Option<&'a Node>,
    from: Option<(&'a Node, Option<Date>)>,
    is_private: bool,
}

struct Teller<'a> {
    around: &'a TasksAround<'a>,
    index: RefIndex<'a>,
    contexts: Contexts<'a>,
}

pub(crate) fn came_from(node: &Node, on: Option<Date>, index: &RefIndex<'_>, today: Date) -> String {
    let is_of_two = meeting_of(node, index).is_some_and(|(_, series)| people_of(&series.1, index).len() == 1);
    match on.filter(|_| is_of_two) {
        Some(on) => format!("your 1:1 on {}", dated(on, Some(today.year()))),
        None => title(&node.0, &node.1).to_owned(),
    }
}

fn page_of(node: &Node) -> PageNamed {
    PageNamed { path: node.0.to_string(), title: title(&node.0, &node.1).to_owned() }
}

fn by_age(task: &Task) -> (Option<Date>, &str) {
    (task.created, &task.uuid)
}

impl Way {
    fn settles(self, task: &Task) -> Option<Settles> {
        let name = settled_as(self == Way::Owed, self == Way::Waiting).to_owned();
        task.is_open().then(|| Settles { task: task.uuid.clone(), name })
    }
}

impl<'a> Teller<'a> {
    fn new(around: &'a TasksAround<'a>, private: &'a BTreeSet<RelPath>) -> Teller<'a> {
        let contexts = Contexts::of(around.pages, around.mentions, private);
        Teller { around, index: RefIndex::of(around.pages), contexts }
    }

    fn node(&self, path: &RelPath) -> Option<&'a Node> {
        self.around.pages.iter().find(|(at, _)| at == path)
    }

    fn tell(&self, task: &'a Task) -> Told<'a> {
        let around = self.around;
        let slugs = around.people.of_task(task);
        let context = self.contexts.of_task(task);
        let mut named = context.project.iter().chain(context.sources.iter().map(|source| &source.page));
        let is_private = named.any(|page| page.sensitive);
        let page = context.project.filter(|_| !is_private).and_then(|page| self.node(&page.path));
        let from = context.sources.into_iter().filter(|_| !is_private).find_map(|source| {
            let node = self.node(&source.page.path).filter(|node| page.is_none_or(|page| page.0 != node.0))?;
            Some((node, source.date))
        });
        Told {
            task,
            way: match (around.tags.owed(task), around.tags.waiting(task)) {
                (true, _) => Way::Owed,
                (false, true) => Way::Waiting,
                (false, false) => Way::Neither,
            },
            with: slugs.iter().filter_map(|slug| around.people.page(slug)).collect(),
            slugs,
            page,
            from,
            is_private,
        }
    }

    fn date(&self, on: Date) -> String {
        dated(on, Some(self.around.today.year()))
    }

    fn names(&self, told: &Told<'_>) -> Vec<String> {
        told.with.iter().map(|(path, page)| title(path, page).to_owned()).collect()
    }

    fn line(&self, told: &Told<'_>, on: Option<&RelPath>) -> Option<String> {
        let way = match told.way {
            Way::Owed => "To",
            Way::Waiting => "From",
            Way::Neither => "With",
        };
        let whom = (!told.with.is_empty()).then(|| format!("{way} {}", listed_in_words(&self.names(told))));
        let place = match (told.page, told.from) {
            _ if on.is_some() => None,
            (Some((path, page)), _) => Some(format!("for {}", title(path, page))),
            (None, Some((node, on))) => Some(format!("from {}", came_from(node, on, &self.index, self.around.today))),
            (None, None) => None,
        };
        match (whom, place) {
            (Some(whom), Some(place)) => Some(format!("{whom}, {place}")),
            (whom, place) => whom.or_else(|| place.map(|place| capital(&place))),
        }
    }

    fn is_owed_too_long(&self, told: &Told<'_>) -> bool {
        let age = told.task.age(self.around.today);
        told.way == Way::Owed && self.around.people.owed_alert(&told.slugs, age).is_some()
    }

    fn for_how_long(&self, told: &Told<'_>, waiting: &str) -> Option<String> {
        let days = told.task.age(self.around.today)?;
        let said = match told.way {
            _ if days <= 0 => return Some("Added today".to_owned()),
            Way::Owed => "Owed for",
            Way::Waiting => waiting,
            Way::Neither => "Open for",
        };
        Some(format!("{said} {}", counted(days)))
    }

    fn at(&self, told: &Told<'_>) -> Option<AtRight> {
        let task = told.task;
        if task.is_done() {
            return task.resolved.map(|on| AtRight::plain(self.date(on)));
        }
        let late = task.due.map(|due| due.days_since(self.around.today)).filter(|days| *days < 0);
        if let Some(days) = late {
            return Some(AtRight { said: days_to(days), presses: Presses::Late });
        }
        if self.is_owed_too_long(told) {
            return Some(AtRight { said: self.for_how_long(told, "For")?, presses: Presses::Late });
        }
        match task.due {
            Some(due) => Some(AtRight::plain(format!("Due {}", self.date(due)))),
            None => self.for_how_long(told, "For").map(AtRight::plain),
        }
    }

    fn row(&self, told: &Told<'_>, on: Option<&RelPath>) -> TaskRow {
        TaskRow {
            path: task_path(&told.task.uuid),
            title: told.task.summary.clone(),
            line: self.line(told, on),
            at: self.at(told),
            settles: told.way.settles(told.task),
        }
    }

    fn open(&self, tasks: &'a [Task]) -> Vec<TaskGroup> {
        let mut told: Vec<Told<'a>> = tasks.iter().map(|task| self.tell(task)).collect();
        told.sort_by_key(|told| (told.task.due.unwrap_or(Date::MAX), told.task.created, &told.task.uuid));
        let is_late =
            |told: &Told<'_>| told.task.due.is_some_and(|due| due < self.around.today) || self.is_owed_too_long(told);
        let group = |told: &Told<'_>| match (told.task.due, told.way) {
            _ if is_late(told) => "Late",
            (Some(_), _) => "With a date",
            (None, Way::Owed) => "You owe",
            (None, Way::Waiting) => "You wait for",
            (None, Way::Neither) => "Everything else",
        };
        ["Late", "With a date", "You owe", "You wait for", "Everything else"]
            .into_iter()
            .map(|name| TaskGroup {
                name: name.to_owned(),
                rows: told.iter().filter(|told| group(told) == name).map(|told| self.row(told, None)).collect(),
            })
            .filter(|group| !group.rows.is_empty())
            .collect()
    }

    fn finished(&self, tasks: &'a [Task]) -> Vec<TaskGroup> {
        let mut groups: Vec<TaskGroup> = Vec::new();
        for task in tasks {
            let name = task.resolved.map_or_else(|| "No day".to_owned(), |on| format!("{} {}", month(on), on.year()));
            let row = self.row(&self.tell(task), None);
            match groups.last_mut().filter(|group| group.name == name) {
                Some(group) => group.rows.push(row),
                None => groups.push(TaskGroup { name, rows: vec![row] }),
            }
        }
        groups
    }

    fn also(&self, of: &Told<'_>, open: &'a [Task], private: &BTreeSet<RelPath>) -> Option<OtherTasks> {
        let name = if of.with.is_empty() {
            let (path, page) = of.page?;
            format!("Also for {}", title(path, page))
        } else {
            let first = |name: String| name.split_whitespace().next().map_or_else(|| name.clone(), str::to_owned);
            let names: Vec<String> = self.names(of).into_iter().map(first).collect();
            format!("Also between you and {}", listed_in_words(&names))
        };
        let is_there = |told: &Told<'_>| {
            let is_with = told.with.iter().any(|node| of.with.iter().any(|with| with.0 == node.0));
            let is_for = told.page.zip(of.page).is_some_and(|(page, of)| page.0 == of.0);
            told.task.uuid != of.task.uuid
                && !told.is_private
                && !names_one_of(private, &told.task.summary, self.around.files)
                && if of.with.is_empty() { is_for } else { is_with }
        };
        let mut told: Vec<Told<'a>> = open.iter().map(|task| self.tell(task)).filter(is_there).collect();
        told.sort_by_key(|told| by_age(told.task));
        let rows: Vec<OtherTask> = told
            .iter()
            .map(|told| OtherTask {
                path: task_path(&told.task.uuid),
                title: told.task.summary.clone(),
                said: self.for_how_long(told, "Waiting for").unwrap_or_default(),
            })
            .collect();
        (!rows.is_empty()).then_some(OtherTasks { name, rows })
    }

    fn words(&self, task: &'a Task, open: &'a [Task], private: &BTreeSet<RelPath>) -> TaskWords {
        let told = self.tell(task);
        let today = self.around.today;
        let lowest = told.page.or_else(|| told.with.first().copied());
        let above = lowest.map(|node| {
            let above = ancestors(node, &self.index).into_iter().filter(|(_, page)| !is_review_or_evidence(page));
            let mut above: Vec<PageNamed> = above.map(page_of).collect();
            above.reverse();
            above.push(page_of(node));
            above
        });
        let at = if task.is_done() {
            Some(AtRight::plain(
                task.resolved.map_or_else(|| "Done".to_owned(), |on| format!("Done {}", self.date(on))),
            ))
        } else {
            self.for_how_long(&told, "Waiting for").map(|said| match self.is_owed_too_long(&told) {
                true => AtRight { said: format!("{said}, too long"), presses: Presses::Late },
                false => AtRight::plain(said),
            })
        };
        TaskWords {
            id: task.uuid.clone(),
            title: task.summary.clone(),
            above: above.unwrap_or_default(),
            with: (!told.with.is_empty()).then(|| WithWhom {
                says: match told.way {
                    Way::Owed => "You owe it to",
                    Way::Waiting => "You wait for it from",
                    Way::Neither => "With",
                }
                .to_owned(),
                people: told.with.iter().map(|node| page_of(node)).collect(),
            }),
            at,
            settles: told.way.settles(task),
            due: task.due.map(|due| format!("Due {}", self.date(due))),
            change: task.is_open().then(|| DateOfTask {
                due: task.due.map(|due| due.to_string()),
                said: task.due.map(|due| said(due, today)),
                days: days(task.due, today),
            }),
            unfiled: is_unfiled(task, self.around.people),
            added: task.created.map(|on| self.date(on)),
            under: told.page.map(page_of),
            from: told.from.map(|(node, on)| PageNamed {
                path: node.0.to_string(),
                title: capital(&came_from(node, on, &self.index, today)),
            }),
            also: self.also(&told, open, private),
        }
    }
}

pub fn is_unfiled(task: &Task, people: &People<'_>) -> bool {
    task.is_open() && task.project.is_empty() && people.of_task(task).is_empty()
}

pub fn unread(why: &Unread) -> String {
    source(&unread_tasks(why))
}

impl TasksWords {
    pub fn of(open: &[Task], finished: &[Task], around: &TasksAround<'_>) -> TasksWords {
        let private = private_pages(around.pages);
        let teller = Teller::new(around, &private);
        let nothing = |tasks: &[Task], said: &str| {
            let said = if open.is_empty() && finished.is_empty() { NO_TASK } else { said };
            tasks.is_empty().then(|| said.to_owned())
        };
        TasksWords {
            open: TaskSide {
                name: "Open".to_owned(),
                count: open.len(),
                groups: teller.open(open),
                nothing: nothing(open, "No task is open."),
            },
            finished: TaskSide {
                name: "Finished".to_owned(),
                count: finished.len(),
                groups: teller.finished(finished),
                nothing: nothing(finished, "No task is finished yet."),
            },
            ..TasksWords::unread(None)
        }
    }

    pub fn unread(why: Option<String>) -> TasksWords {
        TasksWords {
            title: ListName::Tasks.title().to_owned(),
            narrow: NARROW.to_owned(),
            none: NONE_HOLDS.to_owned(),
            open: TaskSide::default(),
            finished: TaskSide::default(),
            unread: why,
        }
    }
}

impl TaskWords {
    pub fn of(task: &Task, open: &[Task], around: &TasksAround<'_>) -> TaskWords {
        let private = private_pages(around.pages);
        Teller::new(around, &private).words(task, open, &private)
    }
}

impl TasksOfPage {
    pub fn of(node: &Node, open: &[Task], around: &TasksAround<'_>) -> Option<TasksOfPage> {
        if !Among::Work.holds(&node.1) {
            return None;
        }
        let private = private_pages(around.pages);
        let teller = Teller::new(around, &private);
        let is_tied = |task: &&Task| {
            !task.project.is_empty() && teller.index.resolve(&task.project).is_some_and(|(path, _)| *path == node.0)
        };
        let mut tied: Vec<&Task> = open.iter().filter(is_tied).collect();
        tied.sort_by_key(|task| by_age(task));
        let rows: Vec<TaskRow> = tied.into_iter().map(|task| teller.row(&teller.tell(task), Some(&node.0))).collect();
        (!rows.is_empty()).then(|| TasksOfPage { name: ListName::Tasks.title().to_owned(), rows })
    }
}
