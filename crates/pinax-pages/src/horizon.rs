//! Horizon nesting (brain.py 6800–6843, `_horizon_errors`): the rule that a parent goal reaches further than each
//! live goal under it, how far a goal reaches being `schema::Horizon::of` (`quarter` when its `horizon` is unset or not
//! one). A goal is live unless done or archived; its parent resolves as a link does (`resolve::RefIndex`).

use pinax_kernel::finding::Finding;
use pinax_kernel::relpath::RelPath;

use crate::page::{Page, reference, stem};
use crate::resolve::RefIndex;
use crate::rules;
use crate::schema::{Horizon, Kind, Status};

/// Whether `page` is of `kind`.
fn is(page: &Page, kind: Kind) -> bool {
    page.text("kind") == Some(kind.name())
}

/// An error for every live goal among `pages` (the store's pages with frontmatter) whose parent is a goal that does
/// not reach further than it, in the pages' order, with its remedy: the parent's next longer horizon than the
/// child's, or re-parenting when there is none.
pub fn findings(pages: &[(RelPath, Page)]) -> Vec<Finding> {
    let index = RefIndex::of(pages);
    let mut found = Vec::new();
    for (path, child) in pages {
        let done = [Status::Done, Status::Archived].iter().any(|s| child.text("status") == Some(s.name()));
        if !is(child, Kind::Goal) || done {
            continue;
        }
        let Some((parent_path, parent)) = index.parent_of(child).filter(|(_, p)| is(p, Kind::Goal)) else { continue };
        let (hc, hp) = (Horizon::of(child), Horizon::of(parent));
        if hp > hc {
            continue;
        }
        let remedy = match Horizon::ALL.iter().find(|h| **h > hc) {
            Some(longer) => {
                format!("`pinax set {} horizon {}` or re-parent the child", stem(parent_path.as_str()), longer.name())
            }
            None => "re-parent the child".to_owned(),
        };
        let why = format!(
            "horizon nesting — goal [[{}]] ({}) sits under goal [[{}]] ({}), and a parent goal must reach further \
             than its child: {remedy}",
            reference(path.as_str()),
            hc.name(),
            reference(parent_path.as_str()),
            hp.name()
        );
        found.push(Finding::error(rules::HORIZON_NESTING, path, why));
    }
    found
}

/// The nesting errors saving the goal `page` at `path` would add to the store whose pages with frontmatter are
/// `on_disk` (brain's `_horizon_findings`): the page takes the place of its copy there, or joins them, and what is
/// already wrong does not block it.
pub fn added(on_disk: &[(RelPath, Page)], path: &RelPath, page: &Page) -> Vec<Finding> {
    let before = findings(on_disk);
    let after: Vec<(RelPath, Page)> =
        on_disk.iter().filter(|(p, _)| p != path).cloned().chain([(path.clone(), page.clone())]).collect();
    findings(&after).into_iter().filter(|f| !before.contains(f)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontmatter::parse;

    fn goal(path: &str, horizon: &str, parent: &str) -> (RelPath, Page) {
        let text =
            format!("---\ntitle: G\nkind: goal\nstatus: active\nhorizon: {horizon}\nparent: \"[[{parent}]]\"\n---\n");
        (RelPath::new(path).expect("a path"), parse(&text).expect("a page"))
    }

    #[test]
    fn an_unknown_horizon_reads_as_a_quarter() {
        let (_, page) = goal("goals/g.md", "decade", "");
        assert_eq!(Horizon::of(&page), Horizon::Quarter);
    }

    #[test]
    fn a_child_under_a_parent_that_reaches_no_further_is_an_error() {
        let pages = [
            goal("goals/top.md", "year", ""),
            goal("goals/mid.md", "year", "top"),
            goal("goals/low.md", "half", "mid"),
        ];
        let said: Vec<String> = findings(&pages).iter().map(ToString::to_string).collect();
        assert_eq!(
            said,
            ["goals/mid.md: horizon nesting — goal [[mid]] (year) sits under goal [[top]] (year), and a parent goal \
              must reach further than its child: re-parent the child"]
        );
    }
}
