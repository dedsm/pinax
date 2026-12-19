//! `pinax mv PAGE DEST [--event] [--parent P]` (brain.py's `cmd_mv`): the move is the Links context's to compute
//! (`pinax_links::relocate`), a raw/ note's adoption the Pages context's (`pinax_pages::event`); here the page is
//! resolved, the store's configuration gives the fields it declares, the files are written and the old path removed,
//! the notes and the move said, and index.md rebuilt as `reindex` rebuilds it.

use std::io::{self, Write};

use pinax_kernel::refusal::Refusal;
use pinax_links::hooks::RelocationHook;
use pinax_links::relocate::{RelocateError, Request, relocate};
use pinax_pages::plan::Store;

use super::{Context, reindex, unreadable};
use crate::args::MvArgs;

/// Runs `mv` with `args`: the notes on stderr, the move then reindex's lines on stdout, exit 0; a refusal on stderr,
/// exit 1, with nothing written.
pub fn run(args: &MvArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    // The contexts' hooks (Meetings' neutral names, Tasks' retag hints) join with their stories.
    let hooks: [&dyn RelocationHook; 0] = [];
    let planned = cx.page(&args.page).map_err(RelocateError::Refused).and_then(|from| {
        let extra = cx.extra_fields();
        let listed = cx.universe.files();
        let request = Request { from, dest: args.dest.as_deref(), event: args.event, parent: args.parent.as_deref() };
        relocate(&request, &Store { files: cx.files, listed: &listed, extra: &extra }, &hooks, cx.clock.today())
    });
    let relocation = match planned {
        Ok(relocation) => relocation,
        Err(e) => {
            let refusal: Refusal = match e {
                RelocateError::Refused(refusal) => refusal,
                RelocateError::Unreadable(u) => unreadable(&u.path, u.error),
            };
            writeln!(err, "pinax: {refusal}")?;
            return Ok(refusal.exit_status());
        }
    };
    for (path, text) in &relocation.writes {
        if let Err(why) = cx.writer.write(path, text.as_bytes()) {
            writeln!(err, "pinax: {path}: cannot be written ({why})")?;
            return Ok(1);
        }
    }
    if let Err(why) = cx.writer.remove(&relocation.from) {
        writeln!(err, "pinax: {}: cannot be removed ({why})", relocation.from)?;
        return Ok(1);
    }
    for note in &relocation.notes {
        writeln!(err, "{note}")?;
    }
    writeln!(out, "{}", relocation.said)?;
    let status = match reindex::computed(cx) {
        Ok(outcome) => reindex::write(&outcome, cx, out, err)?,
        Err(refusal) => {
            writeln!(err, "pinax: {refusal}")?;
            refusal.exit_status()
        }
    };
    if status != 0 {
        return Ok(status);
    }
    for line in &relocation.after.err {
        writeln!(err, "{line}")?;
    }
    for line in &relocation.after.out {
        writeln!(out, "{line}")?;
    }
    Ok(0)
}
