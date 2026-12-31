use std::io::Write;

use clap::Subcommand;
use pinax_encryption::refusal::CommandClass;
use pinax_gate::ports::StagedTree as _;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_links::blanking::texts;
use pinax_links::graph::Node;
use pinax_meetings::sensitive::set as sensitive_set;
use pinax_pages::frontmatter::parse;
use pinax_pages::milestone_edits::{Texts, Tick, add, milestones, tick};
use pinax_pages::milestones::Milestone;
use pinax_pages::new::Store;
use pinax_pages::page::Page;
use pinax_pages::plan::Plan;
use pinax_pages::resolve::store_pages;
use pinax_pages::set::EditError;
use pinax_views::links::Named;
use pinax_views::milestones::{MilestoneList, OpenMilestones, text};

use super::edit::{apply_plan, edit};
use super::meet::head;
use super::q::every_page;
use super::{Context, Ran, json, unreadable};

#[derive(Debug, clap::Args)]
pub struct MilestoneArgs {
    #[command(subcommand)]
    pub command: MilestoneCommand,
}

impl MilestoneArgs {
    pub fn never_asks(&self) -> bool {
        matches!(&self.command, MilestoneCommand::List(args) if args.json)
    }

    pub fn class(&self) -> CommandClass {
        match &self.command {
            MilestoneCommand::List(args) if args.json => CommandClass::ContractRead,
            MilestoneCommand::List(_) => CommandClass::PageReader,
            _ => CommandClass::Writer,
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum MilestoneCommand {
    /// Add one to a goal, an initiative, a project or an area, in the order of the dates; its code is printed.
    Add(AddMilestoneArgs),
    /// Tick one that is reached.
    Done(MilestoneCodeArgs),
    /// Untick one that is not reached after all.
    Reopen(MilestoneCodeArgs),
    /// A page's milestones, in the page's order, each with its code; with no page, each that is not reached of every page
    /// that is not over, by date.
    List(MilestonesArgs),
}

#[derive(Debug, clap::Args)]
pub struct AddMilestoneArgs {
    /// The page: a slug, or a path from the store's root.
    pub page: String,
    /// The day it is due.
    #[arg(value_name = "YYYY-MM-DD")]
    pub date: String,
    /// What is reached then, on one line.
    #[arg(allow_hyphen_values = true)]
    pub text: String,
}

#[derive(Debug, clap::Args)]
pub struct MilestoneCodeArgs {
    /// The page: a slug, or a path from the store's root.
    pub page: String,
    /// The milestone: the code at the end of its line, with its ^ or without.
    pub code: String,
}

#[derive(Debug, clap::Args)]
pub struct MilestonesArgs {
    /// The page: a slug, or a path from the store's root. Every page that is not over when not given.
    pub page: Option<String>,
    /// The document (pinax.milestones/2).
    #[arg(long)]
    pub json: bool,
}

pub fn run(args: &MilestoneArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    match &args.command {
        MilestoneCommand::Add(AddMilestoneArgs { page, date, text }) => {
            let plan = |path: &RelPath, store: &Store<'_>, texts: &Texts<'_>| {
                add(path, date, text, store, texts, cx.clock.today())
            };
            edited(page, plan, cx, out)
        }
        MilestoneCommand::Done(args) => ticked(args, Tick::Reached, cx, out),
        MilestoneCommand::Reopen(args) => ticked(args, Tick::Reopened, cx, out),
        MilestoneCommand::List(args) => list(args, cx, out),
    }
}

fn ticked(args: &MilestoneCodeArgs, to: Tick, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let plan = |path: &RelPath, store: &Store<'_>, texts: &Texts<'_>| {
        tick(path, &args.code, to, store, texts, cx.clock.today())
    };
    edited(&args.page, plan, cx, out)
}

fn edited(
    named: &str,
    plan: impl FnOnce(&RelPath, &Store<'_>, &Texts<'_>) -> Result<Plan, EditError>,
    cx: &Context<'_>,
    out: &mut dyn Write,
) -> Ran {
    let planned = edit(cx, named, |path, store, _| {
        let committed = || cx.git.at_head(path).map_err(|why| Refusal::new(RefusalCode::BadValue, why.to_string()));
        plan(path, store, &Texts { of: &texts, committed: &committed })
    });
    apply_plan(planned, cx, out)
}

fn list(args: &MilestonesArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let named = args.page.as_deref();
    if !args.json {
        let text = match named {
            Some(named) => text(&held(named, cx)?.2),
            None => open(cx)?.text(),
        };
        write!(out, "{text}")?;
        return Ok(0);
    }
    let (made, head) = head(cx);
    let view = if head.readable() { Some(view(named, cx)?) } else { None };
    writeln!(out, "{}", json::dumps(&MilestoneList::document(view.as_ref(), made, head)))?;
    Ok(0)
}

fn held(named: &str, cx: &Context<'_>) -> Result<(RelPath, Option<Page>, Vec<Milestone>), Refusal> {
    let path = cx.page(named)?;
    let text = cx.files.read_text(&path).map_err(|error| unreadable(&path, error))?;
    let page = parse(&text);
    let milestones = page.as_ref().map(|page| milestones(page, &texts(&text))).unwrap_or_default();
    Ok((path, page, milestones))
}

fn open(cx: &Context<'_>) -> Result<OpenMilestones, Refusal> {
    let (catalog, pages) = every_page(cx)?;
    let nodes: Vec<Node> = pages.iter().map(|listed| (listed.path.clone(), listed.page.clone())).collect();
    let sensitive = sensitive_set(&nodes);
    Ok(OpenMilestones::new(&pages, &catalog, &|path| sensitive.contains_key(path)))
}

fn view(named: Option<&str>, cx: &Context<'_>) -> Result<MilestoneList, Refusal> {
    let Some(named) = named else {
        return Ok(MilestoneList::Open(open(cx)?));
    };
    let (path, page, milestones) = held(named, cx)?;
    let sensitive = sensitive_set(&store_pages(&cx.universe.files(), cx.files));
    Ok(MilestoneList::OfAPage(Named::new(&path, page.as_ref(), sensitive.contains_key(&path)), milestones))
}
