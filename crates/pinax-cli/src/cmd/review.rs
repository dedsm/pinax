//! `pinax review [--stale N] [--log N] [--json]` and `review --since N` (brain.py 9146–9308, `cmd_review` and
//! `_review_window`): the read-only briefing, the Attention context's review view computed from the same read `day`
//! and `health` compute (`state`; with no time budget on the clock, as a briefing is asked for), rendered by the Views
//! context as text or JSON; with `--since`, the weekly cut over the pages and log.md alone. A configuration that cannot
//! be read stops it (exit 1); an invalid one is warned of on stderr, and the defaults used.

use std::io::{self, Write};

use pinax_attention::hygiene::ConfigRead;
use pinax_attention::review::window;
use pinax_capture::log;
use pinax_views::review::{ReviewDoc, WindowDoc, text, window_text};

use super::state::{Ask, briefed, paged};
use super::{Context, json};
use crate::args::ReviewArgs;

/// Runs `review` with `args`: the briefing or the window on stdout, exit 0; a configuration that cannot be read on
/// stderr, exit 1.
pub fn run(args: &ReviewArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    if let Some(days) = args.since {
        let today = cx.clock.today();
        let pages = paged(cx, &cx.universe.files()).pages;
        let log = cx.files.read_text(&log::path()).ok();
        let cut = window(today, days, &pages, log.as_deref()).expect("--since is at most a century");
        if args.json {
            writeln!(out, "{}", json::dumps(&WindowDoc::new(&cut)))?;
        } else {
            out.write_all(window_text(&cut).as_bytes())?;
        }
        return Ok(0);
    }
    let read = briefed(cx, Ask { stale: args.stale, unbounded: true, review: Some(args.log), ..Ask::default() });
    match &read.config_read {
        ConfigRead::Unavailable(why) => {
            writeln!(err, "pinax: {why}")?;
            return Ok(1);
        }
        ConfigRead::Invalid { .. } => {
            for problem in &read.config.errors {
                writeln!(err, "warning: {problem} — that file is ignored (see `pinax config --check`)")?;
            }
        }
        ConfigRead::Ok => {}
    }
    let Some(view) = read.review else {
        // no store, or a locked one: the page reader's guard refuses both before a run
        return Ok(0);
    };
    if args.json {
        writeln!(out, "{}", json::dumps(&ReviewDoc::new(&view)))?;
    } else {
        out.write_all(text(&view).as_bytes())?;
    }
    Ok(0)
}
