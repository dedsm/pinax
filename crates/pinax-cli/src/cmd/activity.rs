//! `pinax activity [--warm] [--json]` (brain.py's `_warm` and `cmd_activity`, 11985–12016): the activity clock by
//! hand, each page's activity date and its evidence; `--warm` builds its cache in full and says how many pages it
//! dated. The clock and both renderings are the Activity context's (`clock`); its history and its cache are read
//! through the git adapter, with no time budget. Every page is dated, with frontmatter or without; a page that cannot
//! be read is passed over, as brain passes it over.

use std::io::{self, Write};

use pinax_activity::clock::{Dating, Sources, State, json as activity_json, read, text};
use pinax_kernel::relpath::RelPath;
use pinax_pages::discover;
use pinax_pages::frontmatter::parse;
use pinax_pages::page::Page;

use super::{Context, json};
use crate::args::ActivityArgs;

/// Runs `activity` with `args`: the dates on stdout, the degraded clock's note on stderr; exit 0. With `--warm`, the
/// count of pages dated, exit 0, or the degraded clock's state on stderr, exit 1.
pub fn run(args: &ActivityArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let pages: Vec<(RelPath, Option<Page>)> = discover::pages(&cx.universe.files())
        .into_iter()
        .filter_map(|path| cx.files.read_text(&path).ok().map(|t| (path, parse(&t))))
        .collect();
    let dating: Vec<Dating<'_>> = pages.iter().map(|(path, page)| (path, page.as_ref())).collect();
    let activity = read(&Sources { history: cx.git, cache: cx.git, clock: cx.clock, budget: None }, &dating);
    if args.warm {
        if let State::Degraded(why) = &activity.state {
            writeln!(err, "pinax activity: clock degraded: {why}")?;
            return Ok(1);
        }
        writeln!(out, "activity: {} page(s) dated", activity.dates.len())?;
        return Ok(0);
    }
    if args.json {
        writeln!(out, "{}", json::dumps(&activity_json(&activity)))?;
        return Ok(0);
    }
    let (note, lines) = text(&activity);
    if let Some(note) = note {
        writeln!(err, "{note}")?;
    }
    out.write_all(lines.as_bytes())?;
    Ok(0)
}
