use std::cmp::Reverse;
use std::collections::BTreeSet;

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_links::region;
use pinax_links::wikilink::{page_targets, wikilink_targets};
use pinax_pages::page::Page;
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::Kind;
use pinax_tasks::context::{Contexts, mentions};
use pinax_tasks::people::Tags;
use pinax_tasks::task::{Task, TaskRead};

use super::{World, by_age};
use crate::evidence::is_review_or_evidence;
use crate::state::{Node, SeriesState, is_series, is_under_a_series, with_how_many};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Between<'t> {
    pub task: &'t Task,
    pub is_of_it: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Me,
    Them,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Done {
    pub uuid: String,
    pub by: By,
    pub summary: String,
    pub people: Vec<String>,
    pub on: Date,
}

#[derive(Clone, Debug)]
pub struct Since<'a> {
    pub on: Date,
    pub pages: Vec<&'a Node>,
    pub done: Vec<Done>,
}

pub fn is_work(page: &Page) -> bool {
    let kind = page.text("kind").and_then(|kind| kind.parse().ok());
    matches!(kind, Some(Kind::Goal | Kind::Initiative | Kind::Project | Kind::Area)) && !is_review_or_evidence(page)
}

fn kept_with<'a>(node: &'a Node, index: &RefIndex<'a>) -> Option<&'a Node> {
    let above = || index.parent_of(&node.1).filter(|(_, parent)| is_series(parent) && !is_work(&node.1));
    if is_series(&node.1) { Some(node) } else { above() }
}

fn is_of_a_one_to_one(node: &Node, index: &RefIndex<'_>) -> bool {
    kept_with(node, index).is_some_and(|(_, series)| with_how_many(series) == 1)
}

pub fn of_one_to_ones(pages: &[Node], index: &RefIndex<'_>) -> BTreeSet<RelPath> {
    pages.iter().filter(|node| is_of_a_one_to_one(node, index)).map(|(path, _)| path.clone()).collect()
}

fn linked<'a>(page: &Page, index: &RefIndex<'a>) -> Vec<&'a Node> {
    let targets = page_targets(Some(page), &region::blank(page.body()));
    targets.iter().filter_map(|target| index.resolve(target)).collect()
}

impl<'a> World<'a> {
    // D-088
    pub fn work(&self, series: &SeriesState<'a>) -> Vec<&'a Node> {
        let ahead_and_last = || series.held().last().into_iter().chain(series.planned());
        let from = std::iter::once(series.page).chain(ahead_and_last().map(|meeting| meeting.page));
        let named: BTreeSet<&RelPath> = from.flat_map(|page| linked(page, self.index)).map(|(path, _)| path).collect();
        let of_it: BTreeSet<&RelPath> = std::iter::once(series.path)
            .chain(series.held().chain(series.planned()).map(|meeting| meeting.path))
            .collect();
        let is_about = |(path, page): &&'a Node| {
            is_work(page)
                && !is_series(page)
                && (named.contains(path) || linked(page, self.index).iter().any(|(to, _)| of_it.contains(to)))
        };
        self.pages.iter().filter(is_about).collect()
    }

    // D-088
    pub fn between<'t>(&self, series: &SeriesState<'a>, work: &[&Node], tasks: &'t [Task]) -> Vec<Between<'t>> {
        let index = self.index;
        let is_told = |(_, page): &&Node| is_review_or_evidence(page) || is_under_a_series(page, index);
        let bodies: Vec<(&Node, String)> =
            self.pages.iter().filter(is_told).map(|node| (node, region::blank(node.1.body()))).collect();
        let mentions = mentions(bodies.iter().map(|(node, body)| (*node, body.as_str())));
        let none = BTreeSet::new();
        let contexts = Contexts::of(self.pages, &mentions, &none);
        let is_several = with_how_many(series.page) > 1;
        let tie = |task: &'t Task| {
            let context = contexts.of_task(task);
            let under = context.project.as_ref().and_then(|page| index.resolve(page.path.as_str()));
            let named = context.sources.iter().filter_map(|source| index.resolve(source.page.path.as_str()));
            let ties: Vec<&Node> = under.into_iter().chain(named).collect();
            let mut words = wikilink_targets(&task.summary).filter_map(|target| index.resolve(target));
            let is_left_out =
                |node: &Node| is_review_or_evidence(&node.1) || is_several && is_of_a_one_to_one(node, index);
            if ties.iter().any(|(_, page)| is_review_or_evidence(page)) || words.any(is_left_out) {
                return None;
            }
            let of: BTreeSet<&RelPath> =
                ties.iter().filter_map(|node| kept_with(node, index)).map(|(path, _)| path).collect();
            let is_its_own = of.contains(series.path);
            if is_several && !is_its_own && !of.is_empty() {
                return None;
            }
            let is_under_its_work = under.is_some_and(|(path, _)| work.iter().any(|(of, _)| of == path));
            Some(Between { task, is_of_it: !is_several || is_its_own || is_under_its_work })
        };
        self.with_them(series, tasks).into_iter().filter_map(tie).collect()
    }

    pub fn since(&self, series: &SeriesState<'a>, work: Vec<&'a Node>, finished: &TaskRead) -> Option<Since<'a>> {
        let on = series.held().last()?.date;
        let tags = Tags::of(self.config);
        let read = if matches!(self.tasks, TaskRead::Ok(_)) { finished.tasks() } else { &[] };
        let mut done: Vec<(Date, &Task)> = self
            .between(series, &work, read)
            .into_iter()
            .filter(|between| between.is_of_it && (tags.owed(between.task) || tags.waiting(between.task)))
            .filter_map(|between| Some((between.task.resolved.filter(|day| *day > on)?, between.task)))
            .collect();
        done.sort_by_cached_key(|(day, task)| (Reverse(*day), by_age(task)));
        let done = done.into_iter().map(|(on, task)| Done {
            uuid: task.uuid.clone(),
            by: if tags.owed(task) { By::Me } else { By::Them },
            summary: task.summary.clone(),
            people: self.task_people(task),
            on,
        });
        let done = done.collect();
        Some(Since { on, pages: work, done })
    }
}
