//! `pinax day [--json] [--full] [--no-dstask]` (brain.py's `cmd_day`, 10097–10113): the workload briefing, as text or
//! as pinax.day/1. The briefing is the Attention context's, its document and its text the Views context's; what it is
//! computed from is read by `state`, as `health` reads it, within this machine's time budget. It never writes and
//! never fetches: the remote's state is the one the last fetch left.

use std::io::{self, Write};

use pinax_views::day::DayDoc;
use pinax_views::day_text::text;
use pinax_views::head::Made;

use super::state::{Ask, briefed};
use super::{Context, json};
use crate::args::DayArgs;

/// Runs `day` with `args`: the text, or the document with `--json`; exit 0.
pub fn run(args: &DayArgs, cx: &Context<'_>, out: &mut dyn Write) -> io::Result<u8> {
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
