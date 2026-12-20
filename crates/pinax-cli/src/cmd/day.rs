//! `pinax day [--json] [--full] [--no-dstask]` (brain.py's `cmd_day`, 10097–10113): never writes, never fetches.

use std::io::Write;

use pinax_views::day::DayDoc;
use pinax_views::day_text::text;
use pinax_views::head::Made;

use super::state::{Ask, briefed};
use super::{Context, Ran, json};
use crate::args::DayArgs;

pub fn run(args: &DayArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let read = briefed(cx, Ask { no_dstask: args.no_dstask, ..Ask::default() });
    let now = cx.clock.now();
    let doc = DayDoc::new(Made::at(now, cx.clock.utc_offset(now)), read.store, read.config, &read.briefing);
    if args.json {
        writeln!(out, "{}", json::dumps(&doc))?;
    } else {
        out.write_all(text(&doc, args.full, read.window).as_bytes())?;
    }
    Ok(0)
}
