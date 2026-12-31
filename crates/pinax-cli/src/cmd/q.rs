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
use pinax_pages::schema::{Attention, Kind, Status};

use super::{Context, Ran, json, unreadable};
use crate::args::one_of;

#[derive(Debug, clap::Args)]
pub struct QueryArgs {
    #[arg(long, value_parser = one_of::<Status>(Status::NAMES))]
    pub status: Option<Status>,
    #[arg(long, value_parser = one_of::<Kind>(Kind::NAMES))]
    pub kind: Option<Kind>,
    /// An item of `tags` (a part of `tags` written as text).
    #[arg(long)]
    pub tag: Option<String>,
    /// Due before today and not done.
    #[arg(long)]
    pub overdue: bool,
    /// Due before DATE and not done (compared as text: `2027` is before `2027-01-01`).
    #[arg(long, value_name = "YYYY-MM-DD")]
    pub due_before: Option<String>,
    /// Dated today through DAYS from now (a due date or an unticked dated milestone), soonest first; overdue and done
    /// are left out.
    #[arg(long, value_name = "DAYS", value_parser = days, allow_negative_numbers = true)]
    pub due_within: Option<u64>,
    #[arg(long, value_parser = one_of::<Attention>(Attention::NAMES))]
    pub attention: Option<Attention>,
    /// Live work not verified within DAYS (default: ever).
    #[arg(long, value_name = "DAYS", num_args = 0..=1, default_missing_value = "0", allow_negative_numbers = true)]
    pub unverified: Option<i64>,
    /// Live work with no activity for more than DAYS (the activity clock: body, status and log, not stamps; add
    /// --all for every kind).
    #[arg(long, value_name = "DAYS", value_parser = days, allow_negative_numbers = true)]
    pub stale: Option<u64>,
    /// With --stale, don't restrict to live work.
    #[arg(long)]
    pub all: bool,
    /// Only pages whose parent chain reaches PAGE (an area's goals, their projects, and those projects' children).
    #[arg(long, value_name = "PAGE")]
    pub under: Option<String>,
    /// The rows as JSON: a list, one object a page (its reference, its slug and the frontmatter fields a list shows).
    #[arg(long)]
    pub json: bool,
}

impl QueryArgs {
    pub fn never_asks(&self) -> bool {
        self.json
    }
}

fn days(text: &str) -> Result<u64, String> {
    let n: i64 = text.parse().map_err(|_| format!("expected a whole number of days, got '{text}'"))?;
    u64::try_from(n).map_err(|_| format!("must be 0 or more, got {n}"))
}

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

pub(super) fn every_page(cx: &Context<'_>) -> Result<(Catalog, Vec<Listed>), Refusal> {
    let catalog =
        Catalog::read(&cx.universe.files(), cx.files).map_err(|Unreadable { path, error }| unreadable(&path, error))?;
    let pages = catalog
        .pages()
        .iter()
        .filter_map(|entry| {
            let page = entry.page.clone()?;
            let body = entry.body();
            Some(Listed { path: entry.path.clone(), page, milestones: scan(&texts(body)) })
        })
        .collect();
    Ok((catalog, pages))
}

fn listed(args: &QueryArgs, cx: &Context<'_>) -> Result<(Filter, Vec<Listed>), Refusal> {
    let under = args.under.as_deref().filter(|u| !u.is_empty()).map(|named| cx.page(named)).transpose()?;
    let (_, pages) = every_page(cx)?;
    let under = under.map(|root| {
        let nodes: Vec<Node> = pages.iter().map(|l| (l.path.clone(), l.page.clone())).collect();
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

#[cfg(test)]
mod tests {
    use clap::Parser;

    use crate::args::{Cli, Command};

    #[test]
    fn unverified_takes_an_optional_count_of_days() {
        let unverified = |argv: &[&str]| match Cli::try_parse_from(argv).map(|c| c.command) {
            Ok(Command::Q(args)) => Ok(args.unverified),
            Ok(other) => panic!("not q: {other:?}"),
            Err(e) => Err(e.kind()),
        };
        assert_eq!(unverified(&["pinax", "q"]), Ok(None));
        assert_eq!(unverified(&["pinax", "q", "--unverified"]), Ok(Some(0)));
        assert_eq!(unverified(&["pinax", "q", "--unverified", "--json"]), Ok(Some(0)));
        assert_eq!(unverified(&["pinax", "q", "--unverified", "7"]), Ok(Some(7)));
        assert_eq!(unverified(&["pinax", "q", "--unverified", "-1"]), Ok(Some(-1)));
    }
}
