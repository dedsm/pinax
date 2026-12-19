//! The reference graph (brain.py 2326–2373 and 6834–6858: `_ancestors`, `_parent_cycles`, `_cycle_errors`,
//! `_parent_match` and `_descendants`): the store's pages with frontmatter joined by their `parent`, which resolves as
//! a link does (the Pages context's `RefIndex`): a path form by its path, a bare name by the one page with that stem,
//! no page when none or several answer. Each walk is cycle-safe; every loop is one error.

use std::collections::{BTreeMap, BTreeSet};

use pinax_kernel::finding::{Finding, Rule};
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::{Page, Value, reference, stem};
use pinax_pages::resolve::{RefIndex, ref_target};

/// A loop in the `parent` graph.
pub const PARENT_CYCLE: Rule = Rule::new("links.parent-cycle");

/// A page of the graph: its path and its frontmatter.
pub type Node = (RelPath, Page);

/// The pages above `page` through `parent`, nearest first: the walk stops where it would come back to a page, and
/// where a `parent` names no page.
pub fn ancestors<'a>(page: &'a Node, index: &RefIndex<'a>) -> Vec<&'a Node> {
    let mut chain = Vec::new();
    let mut seen = BTreeSet::from([&page.0]);
    let mut cur = page;
    while let Some(up) = index.parent_of(&cur.1) {
        if !seen.insert(&up.0) {
            break;
        }
        chain.push(up);
        cur = up;
    }
    chain
}

/// The name `page`'s `parent` gives, its target's last part (`[[areas/x]]` → `x`), when it has one: what a goal's line
/// shows of its parent.
pub fn parent_name(page: &Page) -> Option<String> {
    let value = page.get("parent").filter(|v| !v.is_falsy())?.to_python_str();
    Some(ref_target(&value).rsplit('/').next().unwrap_or_default().to_owned())
}

/// Whether `child`'s `parent` names the page at `path`: a path form by that path, a bare name by its stem (even one
/// other pages share: a path form is what tells them apart).
fn parent_is(child: &Page, path: &RelPath) -> bool {
    let value = child.get("parent").map(Value::to_python_str).unwrap_or_default();
    let target = ref_target(&value);
    if target.contains('/') {
        let p = path.as_str();
        return target.strip_suffix(".md").unwrap_or(target) == p.strip_suffix(".md").unwrap_or(p);
    }
    target == stem(path.as_str())
}

/// Every page among `pages` whose `parent` chain reaches `root`, walked breadth first, each once, in the pages' order
/// within a level.
pub fn descendants<'a>(root: &'a Node, pages: &'a [Node]) -> Vec<&'a Node> {
    let mut seen = BTreeSet::from([&root.0]);
    let mut found = Vec::new();
    let mut frontier = vec![root];
    while !frontier.is_empty() {
        let next: Vec<&Node> =
            pages.iter().filter(|p| !seen.contains(&p.0) && frontier.iter().any(|f| parent_is(&p.1, &f.0))).collect();
        seen.extend(next.iter().map(|p| &p.0));
        found.extend(next.iter().copied());
        frontier = next;
    }
    found
}

/// Every loop in the `parent` graph of `pages`, each once, as its pages from the one with the smallest path, sorted
/// by that path.
pub fn parent_cycles(pages: &[Node]) -> Vec<Vec<&Node>> {
    let index = RefIndex::of(pages);
    let mut found: Vec<Vec<&Node>> = Vec::new();
    let mut reported: BTreeSet<BTreeSet<&RelPath>> = BTreeSet::new();
    for page in pages {
        let mut at: BTreeMap<&RelPath, usize> = BTreeMap::new();
        let mut walk: Vec<&Node> = Vec::new();
        let mut cur = Some(page);
        while let Some(node) = cur.filter(|n| !at.contains_key(&n.0)) {
            at.insert(&node.0, walk.len());
            walk.push(node);
            cur = index.parent_of(&node.1);
        }
        let Some(back) = cur else { continue };
        let members = walk.split_off(at[&back.0]);
        if !reported.insert(members.iter().map(|n| &n.0).collect()) {
            continue;
        }
        let first = (0..members.len()).min_by_key(|&i| members[i].0.as_str()).unwrap_or(0);
        found.push(members[first..].iter().chain(&members[..first]).copied().collect());
    }
    found.sort_by(|a, b| a[0].0.as_str().cmp(b[0].0.as_str()));
    found
}

/// An error for every loop in the `parent` graph of `pages`, from its first page, naming the loop round to it again.
pub fn cycle_findings(pages: &[Node]) -> Vec<Finding> {
    parent_cycles(pages)
        .into_iter()
        .map(|cycle| {
            let names: Vec<&str> = cycle.iter().chain(cycle.first()).map(|n| reference(n.0.as_str())).collect();
            let why = format!("parent cycle: {} — break it with `pinax unset <page> parent`", names.join(" → "));
            Finding::error(PARENT_CYCLE, &cycle[0].0, why)
        })
        .collect()
}

/// The errors of `cycle_findings` for the loops through the page at `path`: what a writer saving that page asks.
pub fn cycles_through(pages: &[Node], path: &RelPath) -> Vec<Finding> {
    let through: Vec<bool> = parent_cycles(pages).iter().map(|c| c.iter().any(|n| &n.0 == path)).collect();
    cycle_findings(pages).into_iter().zip(through).filter_map(|(f, through)| through.then_some(f)).collect()
}

#[cfg(test)]
mod tests {
    use pinax_pages::frontmatter::parse;

    use super::*;

    fn node(path: &str, parent: &str) -> Node {
        let parent = if parent.is_empty() { String::new() } else { format!("parent: {parent}\n") };
        let text = format!("---\ntitle: T\nkind: area\nstatus: active\n{parent}---\n");
        (RelPath::new(path).expect("a path"), parse(&text).expect("a page"))
    }

    fn paths(nodes: &[&Node]) -> Vec<String> {
        nodes.iter().map(|n| n.0.to_string()).collect()
    }

    /// brain's test_fast_fields, Ancestors.test_the_walk_up.
    #[test]
    fn the_walk_up() {
        let pages = [
            node("areas/example-area.md", ""),
            node("goals/example-goal.md", "\"[[example-area]]\""),
            node("projects/project-x.md", "\"[[example-goal]]\""),
            node("areas/a.md", ""),
            node("projects/p-bare.md", "areas/a"),
            node("projects/p-link.md", "\"[[areas/a]]\""),
            node("areas/c1.md", "\"[[c2]]\""),
            node("areas/c2.md", "\"[[c1]]\""),
            node("projects/p-cycle.md", "\"[[c1]]\""),
            node("areas/me.md", "\"[[me]]\""),
            node("areas/dup.md", ""),
            node("projects/dup.md", ""),
            node("projects/bare.md", "\"[[dup]]\""),
            node("projects/pathed.md", "\"[[areas/dup]]\""),
            node("projects/p-missing.md", "\"[[nowhere]]\""),
        ];
        let index = RefIndex::of(&pages);
        let up = |path: &str| {
            let page = pages.iter().find(|p| p.0.as_str() == path).expect("a page");
            paths(&ancestors(page, &index))
        };
        assert_eq!(up("projects/project-x.md"), ["goals/example-goal.md", "areas/example-area.md"], "nearest first");
        assert_eq!(up("projects/p-bare.md"), ["areas/a.md"], "a bare path parent resolves");
        assert_eq!(up("projects/p-link.md"), ["areas/a.md"], "a path link parent resolves");
        assert_eq!(up("areas/c1.md"), ["areas/c2.md"], "a cycle terminates");
        assert_eq!(up("projects/p-cycle.md"), ["areas/c1.md", "areas/c2.md"], "a cycle above a page terminates");
        assert_eq!(up("areas/me.md"), Vec::<String>::new(), "a self parent has no ancestors");
        assert_eq!(up("projects/bare.md"), Vec::<String>::new(), "a duplicate stem stops the walk");
        assert_eq!(up("projects/pathed.md"), ["areas/dup.md"], "unless a path is given");
        assert_eq!(up("projects/p-missing.md"), Vec::<String>::new(), "a missing parent ends the walk");
    }

    #[test]
    fn the_walk_down_is_breadth_first_and_a_path_form_tells_stems_apart() {
        let pages = [
            node("areas/a.md", ""),
            node("goals/a.md", ""),
            node("goals/g.md", "\"[[areas/a]]\""),
            node("projects/deep.md", "\"[[g]]\""),
            node("projects/near.md", "\"[[a]]\""),
            node("projects/other.md", "\"[[goals/a]]\""),
            node("areas/loop.md", "\"[[deep]]\""),
            node("projects/deep2.md", "\"[[loop]]\""),
        ];
        let down = paths(&descendants(&pages[0], &pages));
        assert_eq!(down, ["goals/g.md", "projects/near.md", "projects/deep.md", "areas/loop.md", "projects/deep2.md"]);
        let cyclic = [node("areas/x.md", "\"[[y]]\""), node("areas/y.md", "\"[[x]]\"")];
        assert_eq!(paths(&descendants(&cyclic[0], &cyclic)), ["areas/y.md"], "the root is never its own descendant");
    }

    /// brain's test_fast_fields, Ancestors.test_cycles_are_found_once_each_and_check_reports_them.
    #[test]
    fn cycles_are_found_once_each() {
        let pages = [
            node("areas/c1.md", "\"[[c2]]\""),
            node("areas/c2.md", "\"[[c3]]\""),
            node("areas/c3.md", "\"[[c1]]\""),
            node("areas/s.md", "\"[[s]]\""),
            node("projects/p.md", "\"[[c2]]\""),
        ];
        let said: Vec<String> = cycle_findings(&pages).iter().map(ToString::to_string).collect();
        assert_eq!(
            said,
            [
                "areas/c1.md: parent cycle: c1 → c2 → c3 → c1 — break it with `pinax unset <page> parent`",
                "areas/s.md: parent cycle: s → s — break it with `pinax unset <page> parent`",
            ]
        );
        let found = parent_cycles(&pages[3..]);
        assert_eq!(found.len(), 1);
        assert_eq!(paths(&found[0]), ["areas/s.md"]);
    }
}
