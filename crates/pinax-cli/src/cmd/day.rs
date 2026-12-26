use std::io::Write;

use pinax_attention::briefing::Reason;
use pinax_attention::token::Token;
use pinax_config::resolved::Resolved;
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::Page;
use pinax_pages::query::Listed;
use pinax_tasks::task::Task;
use pinax_views::day::{DayDoc, ItemJson};
use pinax_views::day_text::text;
use pinax_views::head::Made;

use super::state::{Ask, briefed};
use super::{Context, Ran, json};

#[derive(Debug, clap::Args)]
pub struct DayArgs {
    /// The pinax.day/3 document.
    #[arg(long)]
    pub json: bool,
    /// Every section, not just the pick list.
    #[arg(long)]
    pub full: bool,
    /// Do not read the tasks.
    #[arg(long)]
    pub no_tasks: bool,
}

pub struct Read {
    pub doc: DayDoc,
    pub window: i64,
    pub tokens: Vec<Token>,
    pub pages: Vec<(RelPath, Page)>,
    pub listed: Vec<Listed>,
    pub tasks: Vec<Task>,
    pub today: Date,
    pub meetings_on: bool,
    pub resolved: Resolved,
    pub unpicked: Vec<(Reason, ItemJson)>,
    pub locked: bool,
}

pub fn read(cx: &Context<'_>, no_tasks: bool) -> Read {
    let read = briefed(cx, Ask { no_tasks, ..Ask::default() });
    let now = cx.clock.now();
    let doc = DayDoc::new(Made::at(now, cx.clock.utc_offset(now)), read.store, read.config, &read.briefing);
    Read {
        doc,
        window: read.window,
        tokens: read.briefing.tokens,
        pages: read.pages,
        listed: read.listed,
        tasks: read.tasks,
        today: read.today,
        meetings_on: read.meetings_on,
        resolved: read.resolved,
        unpicked: read.briefing.unpicked.iter().map(|u| (u.reason, ItemJson::of(&u.item))).collect(),
        locked: read.locked,
    }
}

pub fn run(args: &DayArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let Read { doc, window, .. } = read(cx, args.no_tasks);
    if args.json {
        writeln!(out, "{}", json::dumps(&doc))?;
    } else {
        out.write_all(text(&doc, args.full, window).as_bytes())?;
    }
    Ok(0)
}
