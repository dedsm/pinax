//! `pinax activity [--warm] [--json]` (brain.py's `_warm` and `cmd_activity`, 11985–12016).

use std::io::Write;

use pinax_activity::clock::{Dating, Sources, State, json as activity_json, read, text};
use pinax_kernel::relpath::RelPath;
use pinax_pages::discover;
use pinax_pages::frontmatter::parse;
use pinax_pages::page::Page;

use super::{Context, Ran, json};
use crate::args::ActivityArgs;

pub fn run(args: &ActivityArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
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
