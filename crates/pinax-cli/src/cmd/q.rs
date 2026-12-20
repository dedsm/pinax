//! `pinax q` (brain.py's `cmd_query`, 3818–3904).

use std::io::Write;

use pinax_activity::clock::{Dating, Sources, read, warning};
use pinax_activity::effective::stale;
use pinax_kernel::refusal::Refusal;
use pinax_links::blanking::texts;
use pinax_links::generated::{Catalog, Unreadable};
use pinax_links::graph::{Node, descendants};
use pinax_pages::frontmatter::parse;
use pinax_pages::milestones::scan;
use pinax_pages::query::{Filter, Listed, json as page_json, query, text};

use super::{Context, Ran, json, unreadable};
use crate::args::QueryArgs;

pub fn run(args: &QueryArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let (filter, mut pages) = listed(args, cx)?;
    if let Some(days) = args.stale {
        let nodes: Vec<Node> = pages.iter().map(|l| (l.path.clone(), l.page.clone())).collect();
        let dating: Vec<Dating<'_>> = nodes.iter().map(|(path, page)| (path, Some(page))).collect();
        let today = cx.clock.today();
        let activity = read(&Sources { history: cx.git, cache: cx.git, clock: cx.clock, budget: None }, &dating);
        if let Some(warning) = warning(&activity) {
            writeln!(err, "{warning}")?;
        }
        let quiet = stale(&nodes, &activity, today, days, args.all);
        pages.retain(|l| quiet.contains(&l.path));
    }
    let rows = query(&filter, cx.clock.today(), &pages);
    if args.json {
        writeln!(out, "{}", json::dumps(&page_json(&rows)))?;
    } else {
        out.write_all(text(&rows).as_bytes())?;
    }
    Ok(0)
}

// The page `--under` names is resolved before any page is read, as brain does.
fn listed(args: &QueryArgs, cx: &Context<'_>) -> Result<(Filter, Vec<Listed>), Refusal> {
    // brain tests the text flags for truth: an empty one filters nothing (`--due-before` and `--tag` below too).
    let under = args.under.as_deref().filter(|u| !u.is_empty()).map(|named| cx.page(named)).transpose()?;
    let catalog =
        Catalog::read(&cx.universe.files(), cx.files).map_err(|Unreadable { path, error }| unreadable(&path, error))?;
    let pages: Vec<Listed> = catalog
        .pages()
        .iter()
        .filter_map(|entry| {
            let page = entry.page.clone()?;
            let body = entry.body();
            Some(Listed { path: entry.path.clone(), page, milestones: scan(&texts(body)) })
        })
        .collect();
    let under = under.map(|root| {
        let nodes: Vec<Node> = pages.iter().map(|l| (l.path.clone(), l.page.clone())).collect();
        // The walk reads the root's path alone: a page without frontmatter is a parent by its path and stem too.
        let root: Node = nodes
            .iter()
            .find(|n| n.0 == root)
            .cloned()
            .unwrap_or_else(|| (root, parse("---\n---\n").expect("empty frontmatter is frontmatter")));
        descendants(&root, &nodes).into_iter().map(|n| n.0.clone()).collect()
    });
    let filter = Filter {
        status: args.status,
        kind: args.kind,
        tag: args.tag.clone().filter(|t| !t.is_empty()),
        attention: args.attention,
        overdue: args.overdue,
        due_before: args.due_before.clone().filter(|d| !d.is_empty()),
        due_within: args.due_within,
        unverified: args.unverified,
        under,
    };
    Ok((filter, pages))
}
