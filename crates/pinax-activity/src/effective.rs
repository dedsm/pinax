use std::collections::BTreeSet;

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_links::graph::{Node, descendants};
use pinax_pages::page::Page;
use pinax_pages::schema::{Kind, is_live_work};

use crate::clock::{Activity, Dated, Evidence};

fn is_kind(page: &Page, kind: Kind) -> bool {
    page.text("kind") == Some(kind.name())
}

pub fn effective(node: &Node, activity: &Activity, pages: &[Node]) -> Option<Dated> {
    let mut best = activity.dates.get(&node.0).cloned();
    if !is_kind(&node.1, Kind::Area) {
        return best;
    }
    for d in descendants(node, pages) {
        if let Some(h) = activity.dates.get(&d.0)
            && best.as_ref().is_none_or(|b| h.date > b.date)
        {
            best =
                Some(Dated { date: h.date, evidence: Evidence::Descendant(d.0.clone(), Box::new(h.evidence.clone())) });
        }
    }
    best
}

pub fn live_children<'a>(goal: &'a Node, pages: &'a [Node]) -> Vec<&'a Node> {
    pages
        .iter()
        .filter(|c| c.0 != goal.0 && is_live_work(&c.1))
        .filter(|c| !descendants(goal, std::slice::from_ref(*c)).is_empty())
        .collect()
}

pub fn stale(pages: &[Node], activity: &Activity, today: Date, days: u64, all: bool) -> BTreeSet<RelPath> {
    let days_of = |node: &Node| effective(node, activity, pages).map(|d| today.days_since(d.date));
    let limit = i64::try_from(days).unwrap_or(i64::MAX);
    let over = |n: Option<i64>| n.is_some_and(|n| n > limit);
    let mut found = BTreeSet::new();
    for node in pages {
        let quiet = if is_live_work(&node.1) {
            if is_kind(&node.1, Kind::Goal) {
                std::iter::once(node).chain(live_children(node, pages)).all(|p| days_of(p).is_none_or(|n| n > limit))
            } else {
                over(days_of(node))
            }
        } else {
            all && over(days_of(node))
        };
        if quiet {
            found.insert(node.0.clone());
        }
    }
    found
}
