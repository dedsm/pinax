use std::io::Write;

use clap::Subcommand;
use pinax_capture::capture::target;
use pinax_capture::report::{Kind, Report, Told, asked_for, found, newest_first, path};
use pinax_commits::apart::{Becoming, Kept, OnFile, OnPage, Sides, Whole, commit_apart, commit_whole};
use pinax_commits::commit::Store;
use pinax_config::reports::{set, wanted};
use pinax_config::resolved::Resolved;
use pinax_config::validate::STORE_FILE;
use pinax_encryption::refusal::CommandClass;
use pinax_gate::ports::StagedTree;
use pinax_kernel::message;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::store::{ReadError, Revision};
use pinax_views::reports::{ReportsDoc, text};

use super::apart::{committed, goes_out};
use super::check::judged;
use super::commit::is_no_newer_store;
use super::meet::head;
use super::{Context, Ran, json};

#[derive(Debug, clap::Args)]
#[command(args_conflicts_with_subcommands = true)]
pub struct ReportArgs {
    #[command(subcommand)]
    pub command: Option<ReportCommand>,
    /// Have agents write down what goes wrong with Pinax in this store (reports.wanted in pinax.toml).
    #[arg(long, conflicts_with_all = ["off", "json"])]
    pub on: bool,
    /// Have them write nothing; the reports there are stay.
    #[arg(long, conflicts_with = "json")]
    pub off: bool,
    /// The document (pinax.reports/1).
    #[arg(long)]
    pub json: bool,
}

impl ReportArgs {
    pub fn never_asks(&self) -> bool {
        self.json
    }

    pub fn class(&self) -> CommandClass {
        match self {
            ReportArgs { json: true, .. } => CommandClass::ContractRead,
            ReportArgs { command: None, on: false, off: false, .. } => CommandClass::PageReader,
            _ => CommandClass::Writer,
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum ReportCommand {
    /// A feature failed: it broke, or did not do what it says.
    Fault(ToldArgs),
    /// A feature lacks something that was needed.
    Wish(ToldArgs),
    /// A feature was gone around: the work was done another way.
    Around(ToldArgs),
    /// Take one away that is done with.
    Done(ReportIdArgs),
}

#[derive(Debug, clap::Args)]
pub struct ToldArgs {
    /// What was wanted and what happened, on one line, with nothing of what the store holds.
    #[arg(allow_hyphen_values = true)]
    pub text: String,
    /// The feature it is about, as `pinax mv`.
    #[arg(long, value_name = "FEATURE", allow_hyphen_values = true)]
    pub used: Option<String>,
    /// What was done instead.
    #[arg(long, value_name = "WHAT", allow_hyphen_values = true)]
    pub instead: Option<String>,
    /// The page the work was about: a slug, or a path from the store's root.
    #[arg(long)]
    pub page: Option<String>,
}

#[derive(Debug, clap::Args)]
pub struct ReportIdArgs {
    /// The report: the four letters or digits its line starts with.
    pub id: String,
}

pub fn run(args: &ReportArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    match &args.command {
        Some(ReportCommand::Fault(told)) => reported(Kind::Fault, told, cx, out, err),
        Some(ReportCommand::Wish(told)) => reported(Kind::Wish, told, cx, out, err),
        Some(ReportCommand::Around(told)) => reported(Kind::Around, told, cx, out, err),
        Some(ReportCommand::Done(ReportIdArgs { id })) => {
            let gone = Becoming { path: found(id, &cx.universe.files())?, text: None };
            kept(gone, &format!("done {id}"), cx, out, err)
        }
        None if args.on || args.off => turned(args.on, cx, out, err),
        None => listed(args.json, cx, out),
    }
}

fn config(cx: &Context<'_>) -> Result<Resolved, Refusal> {
    let refused = |why: String| Refusal::new(RefusalCode::BadValue, why);
    let config = cx.config().map_err(|why| refused(why.to_string()))?;
    config.errors().first().map_or(Ok(()), |why| Err(refused(why.to_string())))?;
    Ok(config)
}

fn reported(kind: Kind, told: &ToldArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    asked_for(wanted(&config(cx)?))?;
    let now = cx.clock.now();
    let given = Told { text: &told.text, used: told.used.as_deref(), instead: told.instead.as_deref() };
    let report = Report::new(now, cx.clock.utc_offset(now), kind, given)?;
    let listed = cx.universe.files();
    let page = told.page.as_deref().map(|named| cx.page(named)).transpose()?;
    let report = report.about(page.as_ref().map(|page| target(page, &listed)))?;
    let id = report.next_id(&listed);
    let file = Becoming { path: path(&id), text: Some(report.written()) };
    kept(file, &format!("reported {id}: {}", report.text), cx, out, err)
}

fn kept(file: Becoming, said: &str, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    says(said, Some(keep(file, cx)?), cx, out, err)
}

pub fn keep(file: Becoming, cx: &Context<'_>) -> Result<Kept, Refusal> {
    cx.repository()?;
    is_no_newer_store(cx)?;
    committed(vec![file], &message::of_a_report(), cx).map_err(Refusal::from)
}

fn says(said: &str, kept: Option<Kept>, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    writeln!(out, "{said}")?;
    if let Some(Kept::Committed { past_the_index, push: _ }) = kept {
        goes_out(past_the_index, cx, out, err)?;
    }
    Ok(0)
}

// D-110
pub fn turned(is_on: bool, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let kept = turn(is_on, cx)?;
    let already = if kept.is_none() { " already" } else { "" };
    says(&format!("reports are {}{already}", if is_on { "on" } else { "off" }), kept, cx, out, err)
}

pub fn turn(is_on: bool, cx: &Context<'_>) -> Result<Option<Kept>, Refusal> {
    cx.repository()?;
    is_no_newer_store(cx)?;
    config(cx)?;
    written(is_on, cx)
}

fn written(is_on: bool, cx: &Context<'_>) -> Result<Option<Kept>, Refusal> {
    let file = STORE_FILE;
    let refused = |why| Refusal::new(RefusalCode::BadValue, why);
    let set = |text: &str| set(text, is_on).map_err(refused);
    let judge = |tree: &dyn StagedTree| judged(tree, cx);
    let store = Store { files: cx.whole_files(), writer: cx.writer, generated: &[], judge: &judge };
    let is_nowhere = matches!(store.files.read_raw(&file), Err(ReadError::Missing))
        && cx.revisions.at_head(&file) == Ok(Revision::Missing);
    if is_nowhere {
        let first = set("")?.unwrap_or_default();
        let whole = OnFile { path: &file, named: file.as_str(), whole: Whole::Added(&first) };
        return commit_whole(&[whole], None, &store, cx.git).map(Some);
    }
    let page = OnPage { path: &file, title: file.as_str() };
    let edit = |was: Sides<&str>| Ok::<_, Refusal>(Sides { committed: set(was.committed)?, file: set(was.file)? });
    commit_apart(page, None, edit, &store, cx.git)
}

fn listed(is_json: bool, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let read = || newest_first(&cx.universe.files(), cx.files);
    if !is_json {
        write!(out, "{}", text(&read()?))?;
        return Ok(0);
    }
    let (made, head) = head(cx);
    let (wanted, reports) =
        if head.readable() { (cx.config().ok().as_ref().and_then(wanted), read()?) } else { (None, Vec::new()) };
    writeln!(out, "{}", json::dumps(&ReportsDoc::new(wanted, reports, made, head)))?;
    Ok(0)
}
