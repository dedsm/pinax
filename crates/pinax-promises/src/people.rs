use std::collections::{BTreeMap, BTreeSet};

use pinax_config::resolved::Resolved;
use pinax_links::graph::Node;
use pinax_links::inherit::{PerPage, resolve};
use pinax_pages::page::{Page, Value, stem};
use pinax_pages::resolve::{RefIndex, ref_target};
use pinax_pages::schema::ShapeTag;

use crate::task::Task;

pub(crate) const OWED_TAG: &str = "tasks.owed_tag";
pub(crate) const WAITING_TAG: &str = "tasks.waiting_tag";
const OWED_ALERT: &str = "tasks.owed_alert_days";

fn truthy(page: &Page, key: &str) -> Option<String> {
    page.get(key).filter(|v| !v.is_falsy()).map(Value::to_python_str)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tags {
    owed: String,
    waiting: String,
}

impl Tags {
    pub fn of(config: &Resolved) -> Tags {
        let text = |key| config.value(key).as_str().unwrap_or_default().to_owned();
        Tags { owed: text(OWED_TAG).to_lowercase(), waiting: text(WAITING_TAG).to_lowercase() }
    }

    #[cfg(test)]
    pub(crate) fn named(owed: &str, waiting: &str) -> Tags {
        Tags { owed: owed.to_owned(), waiting: waiting.to_owned() }
    }

    fn carries(tag: &str, task: &Task) -> bool {
        !tag.is_empty() && carries(&task.tags, tag)
    }

    pub fn owed_tag(&self) -> Option<&str> {
        Some(self.owed.as_str()).filter(|t| !t.is_empty())
    }

    pub fn waiting_tag(&self) -> Option<&str> {
        Some(self.waiting.as_str()).filter(|t| !t.is_empty())
    }

    pub fn any(&self) -> bool {
        !self.owed.is_empty() || !self.waiting.is_empty()
    }

    pub fn owed(&self, task: &Task) -> bool {
        Tags::carries(&self.owed, task)
    }

    pub fn waiting(&self, task: &Task) -> bool {
        Tags::carries(&self.waiting, task)
    }
}

pub fn carries(tags: &[String], tag: &str) -> bool {
    tags.iter().any(|t| t.to_lowercase() == tag.to_lowercase())
}

pub fn own_tag(page: &Page) -> Option<String> {
    truthy(page, "dstask_tag").map(|tag| tag.to_lowercase())
}

pub fn tag_of(path: &str, page: &Page) -> String {
    own_tag(page).unwrap_or_else(|| stem(path).to_lowercase())
}

pub fn persons(pages: &[Node]) -> BTreeMap<&str, &Node> {
    pages.iter().filter(|(_, page)| ShapeTag::Person.on(page)).map(|node| (stem(node.0.as_str()), node)).collect()
}

pub struct People<'a> {
    tags: BTreeMap<String, Vec<String>>,
    persons: BTreeMap<&'a str, &'a Node>,
    index: RefIndex<'a>,
    config: &'a Resolved,
}

impl<'a> People<'a> {
    pub fn of(pages: &'a [Node], config: &'a Resolved) -> People<'a> {
        let mut tags: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for node in pages {
            let slug = stem(node.0.as_str());
            let tag = || tag_of(node.0.as_str(), &node.1);
            if ShapeTag::Person.on(&node.1) {
                tags.entry(tag()).or_default().push(slug.to_owned());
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
        People { tags, persons: persons(pages), index: RefIndex::of(pages), config }
    }

    pub fn of_task(&self, task: &Task) -> Vec<String> {
        let found: BTreeSet<&String> =
            task.tags.iter().filter_map(|t| self.tags.get(&t.to_lowercase())).flatten().collect();
        found.into_iter().cloned().collect()
    }

    pub fn tags_with_someone<'t>(&self, task: &'t Task) -> impl Iterator<Item = &'t String> {
        task.tags.iter().filter(|t| self.tags.get(&t.to_lowercase()).is_some_and(|who| !who.is_empty()))
    }

    pub fn page(&self, slug: &str) -> Option<&'a Node> {
        self.persons.get(slug).copied()
    }

    pub fn owed_alert(&self, people: &[String], age: Option<i64>) -> Option<i64> {
        let threshold = self.owed_threshold(people);
        age.filter(|&age| threshold > 0 && age > threshold).map(|_| threshold)
    }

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
