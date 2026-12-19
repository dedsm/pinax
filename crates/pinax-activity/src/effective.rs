//! Effective activity and staleness (brain.py 7902–7913 `_effective_activity`, 7922–7924 `_live_children`, 7927–7950
//! `_quiet`, 3791–3820 `_stale_paths`): an area's activity is the newest of its own and every descendant's (area
//! bodies rarely change; their work happens below them), and `q --stale DAYS` lists the live work quiet for more than
//! DAYS, the flag standing in for every page's threshold, a blocked page's included. A goal is never quiet itself: it
//! stalls when it and every live child have been quiet longer than DAYS, a page with no date counting as untouched.
//! With `--all`, a page that is no live work is listed when its effective activity is older than DAYS.

use std::collections::BTreeSet;

use pinax_config::registry::WORK_KINDS;
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_links::graph::{Node, descendants};
use pinax_pages::page::Page;
use pinax_pages::schema::{Kind, Status};

use crate::clock::{Activity, Dated, Evidence};

/// The statuses that imply motion (brain's `LIVE_STATUSES`).
const LIVE: [Status; 2] = [Status::Active, Status::Blocked];

/// A page that can go quiet: a kind that carries work, in a status that implies motion (brain's `is_live_work`).
fn is_live_work(page: &Page) -> bool {
    page.text("kind").is_some_and(|k| WORK_KINDS.contains(&k))
        && page.text("status").is_some_and(|s| LIVE.iter().any(|l| l.name() == s))
}

fn is_kind(page: &Page, kind: Kind) -> bool {
    page.text("kind") == Some(kind.name())
}

/// `node`'s activity, or for an area the newest of its own and every descendant's among `pages`.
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

/// The live work among `pages` whose `parent` names `goal`.
fn live_children<'a>(goal: &'a Node, pages: &'a [Node]) -> Vec<&'a Node> {
    pages
        .iter()
        .filter(|c| c.0 != goal.0 && is_live_work(&c.1))
        // A child is a descendant of the goal among itself alone: its own `parent` names the goal.
        .filter(|c| !descendants(goal, std::slice::from_ref(*c)).is_empty())
        .collect()
}

/// The pages of `pages` quiet for more than `days` by `activity` on `today` (`q --stale`): live work, and with `all`
/// every other page too.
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
