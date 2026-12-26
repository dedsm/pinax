use std::collections::BTreeSet;

use pinax_kernel::relpath::RelPath;
use pinax_links::graph::Node;
use pinax_pages::resolve::RefIndex;

use crate::context::{PageLink, title};
use crate::people::{People, Tags, carries};
use crate::task::{Progress, Task};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    pub owed: bool,
    pub waiting: bool,
    pub with: Option<String>,
    pub page: Option<RelPath>,
    pub tag: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub task: Task,
    pub owed: Vec<PageLink>,
    pub waiting: Vec<PageLink>,
    pub with: Vec<PageLink>,
    pub page: Option<PageLink>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub progress: Progress,
    pub placed: Placed,
}

pub struct Store<'a> {
    pub pages: &'a [Node],
    pub people: &'a People<'a>,
    pub tags: &'a Tags,
    pub sensitive: &'a BTreeSet<RelPath>,
}

impl Store<'_> {
    fn link(&self, node: &Node) -> PageLink {
        let (path, page) = node;
        PageLink { path: path.clone(), title: title(path, page), sensitive: self.sensitive.contains(path) }
    }

    pub fn placed(&self, task: Task, index: &RefIndex<'_>) -> Placed {
        let with: Vec<PageLink> = self
            .people
            .of_task(&task)
            .iter()
            .filter_map(|slug| self.people.page(slug))
            .map(|node| self.link(node))
            .collect();
        let page = (!task.project.is_empty()).then(|| index.resolve(&task.project)).flatten();
        Placed {
            owed: if self.tags.owed(&task) { with.clone() } else { Vec::new() },
            waiting: if self.tags.waiting(&task) { with.clone() } else { Vec::new() },
            page: page.map(|node| self.link(node)),
            with,
            task,
        }
    }

    fn keeps(&self, filter: &Filter, placed: &Placed) -> bool {
        let task = &placed.task;
        (!filter.owed || self.tags.owed(task))
            && (!filter.waiting || self.tags.waiting(task))
            && filter.with.as_ref().is_none_or(|slug| self.people.of_task(task).contains(slug))
            && filter.page.as_ref().is_none_or(|path| placed.page.as_ref().is_some_and(|page| page.path == *path))
            && filter.tag.as_ref().is_none_or(|tag| carries(&task.tags, tag))
    }

    pub fn list(&self, open: Vec<Task>, filter: &Filter) -> Vec<Listed> {
        let index = RefIndex::of(self.pages);
        let mut listed: Vec<Listed> = open
            .into_iter()
            .filter_map(|task| Some(Listed { progress: task.progress()?, placed: self.placed(task, &index) }))
            .filter(|listed| self.keeps(filter, &listed.placed))
            .collect();
        listed.sort_by_key(|l| (l.placed.task.created, l.placed.task.uuid.clone()));
        listed
    }
}
