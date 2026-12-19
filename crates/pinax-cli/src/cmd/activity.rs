//! `pinax activity [--json]` (brain.py's `cmd_activity`, 11990–12016): the activity clock by hand, each page's
//! activity date and its evidence. The clock and both renderings are the Activity context's (`clock`); its history is
//! read through the git adapter. Every page is dated, with frontmatter or without; a page that cannot be read is
//! passed over, as brain passes it over.

use std::io::{self, Write};

use pinax_activity::clock::{Dating, json as activity_json, read, text};
use pinax_kernel::relpath::RelPath;
use pinax_pages::discover;
use pinax_pages::frontmatter::parse;
use pinax_pages::page::Page;

use super::{Context, json};
use crate::args::ActivityArgs;

/// Runs `activity` with `args`: the dates on stdout, the degraded clock's note on stderr; exit 0.
pub fn run(args: &ActivityArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let pages: Vec<(RelPath, Option<Page>)> = discover::pages(&cx.universe.files())
        .into_iter()
        .filter_map(|path| cx.files.read_text(&path).ok().map(|t| (path, parse(&t))))
        .collect();
    let dating: Vec<Dating<'_>> = pages.iter().map(|(path, page)| (path, page.as_ref())).collect();
    let activity = read(cx.git, &dating, cx.clock.today());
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
