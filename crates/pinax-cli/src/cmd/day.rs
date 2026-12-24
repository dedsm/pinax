use std::io::Write;

use pinax_views::day::DayDoc;
use pinax_views::day_text::text;
use pinax_views::head::Made;

use super::state::{Ask, briefed};
use super::{Context, Ran, json};
use crate::args::DayArgs;

pub struct Read {
    pub doc: DayDoc,
    pub window: i64,
    pub locked: bool,
}

pub fn read(cx: &Context<'_>, no_dstask: bool) -> Read {
    let read = briefed(cx, Ask { no_dstask, ..Ask::default() });
    let now = cx.clock.now();
    let doc = DayDoc::new(Made::at(now, cx.clock.utc_offset(now)), read.store, read.config, &read.briefing);
    Read { doc, window: read.window, locked: read.locked }
}

pub fn run(args: &DayArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let Read { doc, window, .. } = read(cx, args.no_dstask);
    if args.json {
        writeln!(out, "{}", json::dumps(&doc))?;
    } else {
        out.write_all(text(&doc, args.full, window).as_bytes())?;
    }
    Ok(0)
}
