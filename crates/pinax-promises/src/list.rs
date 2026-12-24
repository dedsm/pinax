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
pub struct Listed {
    pub task: Task,
    pub progress: Progress,
    pub owed: Vec<PageLink>,
    pub waiting: Vec<PageLink>,
    pub with: Vec<PageLink>,
    pub page: Option<PageLink>,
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

    pub fn list(&self, open: Vec<Task>, filter: &Filter) -> Vec<Listed> {
        let index = RefIndex::of(self.pages);
        let mut listed: Vec<Listed> = open
            .into_iter()
            .filter_map(|task| {
                let progress = task.progress()?;
                let slugs = self.people.of_task(&task);
                let page = (!task.project.is_empty()).then(|| index.resolve(&task.project)).flatten();
                let owed = self.tags.owed(&task);
                let waiting = self.tags.waiting(&task);
                let kept = (!filter.owed || owed)
                    && (!filter.waiting || waiting)
                    && filter.with.as_ref().is_none_or(|slug| slugs.contains(slug))
                    && filter.page.as_ref().is_none_or(|path| page.is_some_and(|(p, _)| p == path))
                    && filter.tag.as_ref().is_none_or(|tag| carries(&task.tags, tag));
                let with: Vec<PageLink> =
                    slugs.iter().filter_map(|slug| self.people.page(slug)).map(|node| self.link(node)).collect();
                kept.then(|| Listed {
                    owed: if owed { with.clone() } else { Vec::new() },
                    waiting: if waiting { with.clone() } else { Vec::new() },
                    page: page.map(|node| self.link(node)),
                    with,
                    progress,
                    task,
                })
            })
            .collect();
        listed.sort_by_key(|l| (l.task.created, l.task.uuid.clone()));
        listed
    }
}
