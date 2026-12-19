//! Who a task is with, and whether it is owed or waited on (brain.py 8384–8411 `_person_tags`, `_owed_threshold`;
//! 8683–8701, the day's owed and waiting tasks).
//!
//! A task names people by its dstask tags: a person page's `dstask_tag`, else its file's stem; a series' tag stands
//! for the people it is `with`. A task tagged `tasks.owed_tag` is one I owe, one tagged `tasks.waiting_tag` one owed
//! to me (both tags: both); an owed task alerts past the smallest non-zero `owed_alert_days` among its people (a
//! person without one takes the store's), else the store's; 0 is never.

use std::collections::{BTreeMap, BTreeSet};

use pinax_config::resolved::Resolved;
use pinax_links::graph::Node;
use pinax_links::inherit::{PerPage, resolve};
use pinax_pages::page::{Page, Value, stem};
use pinax_pages::resolve::{RefIndex, ref_target};
use pinax_pages::schema::ShapeTag;

use crate::task::Task;

/// The key of the tag marking a task I owe.
const OWED_TAG: &str = "tasks.owed_tag";
/// The key of the tag marking a task I wait on.
const WAITING_TAG: &str = "tasks.waiting_tag";
/// The key of the store's owed alert.
const OWED_ALERT: &str = "tasks.owed_alert_days";

/// The text of `key` on `page` when Python reads it as true.
fn truthy(page: &Page, key: &str) -> Option<String> {
    page.get(key).filter(|v| !v.is_falsy()).map(Value::to_python_str)
}

/// The tags that mark a task owed or waited on, as the configuration sets them (empty: off).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tags {
    owed: String,
    waiting: String,
}

impl Tags {
    /// The tags `config` sets.
    pub fn of(config: &Resolved) -> Tags {
        let text = |key| config.value(key).as_str().unwrap_or_default().to_owned();
        Tags { owed: text(OWED_TAG), waiting: text(WAITING_TAG) }
    }

    fn carries(tag: &str, task: &Task) -> bool {
        !tag.is_empty() && task.tags.iter().any(|t| t == tag)
    }

    /// Whether either tag is set: whether the tasks are read for what they owe and are owed.
    pub fn any(&self) -> bool {
        !self.owed.is_empty() || !self.waiting.is_empty()
    }

    /// Whether `task` is one I owe.
    pub fn owed(&self, task: &Task) -> bool {
        Tags::carries(&self.owed, task)
    }

    /// Whether `task` is one owed to me.
    pub fn waiting(&self, task: &Task) -> bool {
        Tags::carries(&self.waiting, task)
    }
}

/// The store's people as dstask tags name them, and what each sets of the owed alert.
pub struct People<'a> {
    /// Each tag and the person stems it stands for.
    tags: BTreeMap<String, Vec<String>>,
    /// The person pages, by stem.
    persons: BTreeMap<&'a str, &'a Node>,
    index: RefIndex<'a>,
    config: &'a Resolved,
}

impl<'a> People<'a> {
    /// The people among `pages` (the store's pages with frontmatter), under `config`.
    pub fn of(pages: &'a [Node], config: &'a Resolved) -> People<'a> {
        let mut tags: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut persons = BTreeMap::new();
        for node in pages {
            let slug = stem(node.0.as_str());
            let tag = || truthy(&node.1, "dstask_tag").unwrap_or_else(|| slug.to_owned());
            if ShapeTag::Person.on(&node.1) {
                tags.entry(tag()).or_default().push(slug.to_owned());
                persons.insert(slug, node);
            } else if ShapeTag::Series.on(&node.1) {
                let with: Vec<String> = match node.1.get("with") {
                    Some(Value::List(items)) => items.clone(),
                    Some(Value::Text(t)) if !t.is_empty() => vec![t.clone()],
                    _ => Vec::new(),
                };
                let who = with.iter().map(|r| ref_target(r).rsplit('/').next().unwrap_or_default().to_owned());
                tags.entry(tag()).or_default().extend(who);
            }
        }
        People { tags, persons, index: RefIndex::of(pages), config }
    }

    /// The stems of the people `task` is with, sorted, each once.
    pub fn of_task(&self, task: &Task) -> Vec<String> {
        let found: BTreeSet<&String> = task.tags.iter().filter_map(|t| self.tags.get(t)).flatten().collect();
        found.into_iter().cloned().collect()
    }

    /// Whether an owed task with `people`, `age` days old, alerts: the threshold it is past, when it is.
    pub fn owed_alert(&self, people: &[String], age: Option<i64>) -> Option<i64> {
        let threshold = self.owed_threshold(people);
        age.filter(|&age| threshold > 0 && age > threshold).map(|_| threshold)
    }

    /// The days an owed task with `people` may age before it alerts; 0 is never.
    fn owed_threshold(&self, people: &[String]) -> i64 {
        let store = self.config.value(OWED_ALERT).as_int().unwrap_or(0);
        let values: Vec<i64> = people
            .iter()
            .map(|slug| match self.persons.get(slug.as_str()) {
                Some(node) => {
                    resolve(node, PerPage::OwedAlertDays, self.config, &self.index).value().as_int().unwrap_or(store)
                }
                None => store,
            })
            .collect();
        match values.iter().copied().filter(|&v| v > 0).min() {
            Some(least) => least,
            None if values.is_empty() => store,
            None => 0,
        }
    }
}
