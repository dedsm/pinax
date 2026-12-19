//! `pinax mv PAGE DEST [--event] [--parent P]` (brain.py's `cmd_mv`): the move is the Links context's to compute
//! (`pinax_links::relocate`), a raw/ note's adoption the Pages context's (`pinax_pages::event`); here the page is
//! resolved, the store's configuration gives the fields it declares, the files are written and the old path removed,
//! the notes and the move said, index.md rebuilt as `reindex` rebuilds it, and the hooks' lines said last: the dstask
//! retag lines a renamed person or series needs (Promises' `retag`).

use std::io::Write;

use pinax_kernel::refusal::Refusal;
use pinax_links::hooks::{Moving, RelocationHook, Said};
use pinax_links::relocate::{RelocateError, Request, relocate};
use pinax_pages::page::stem;
use pinax_pages::plan::Store;
use pinax_promises::retag::hints;

use super::{Context, Ran, Stop, apply, reindex, unreadable};
use crate::args::MvArgs;

/// Runs `mv` with `args`: the notes on stderr, the move then reindex's lines on stdout, exit 0; a refusal on stderr,
/// exit 1, with nothing written.
pub fn run(args: &MvArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    // The contexts' hooks: Promises' retag hints; Meetings' neutral names join with their story.
    let retag = Retag(cx);
    let hooks: [&dyn RelocationHook; 1] = [&retag];
    let relocation = cx
        .page(&args.page)
        .map_err(RelocateError::Refused)
        .and_then(|from| {
            let extra = cx.extra_fields();
            let listed = cx.universe.files();
            let request =
                Request { from, dest: args.dest.as_deref(), event: args.event, parent: args.parent.as_deref() };
            relocate(&request, &Store { files: cx.files, listed: &listed, extra: &extra }, &hooks, cx.clock.today())
        })
        .map_err(|e| match e {
            RelocateError::Refused(refusal) => refusal,
            RelocateError::Unreadable(u) => unreadable(&u.path, u.error),
        })?;
    apply(cx, relocation.writes.iter().map(|(path, text)| (path, text.as_str())))?;
    cx.writer.remove(&relocation.from).map_err(|why| Stop::unwritten(&relocation.from, "removed", &why))?;
    for note in &relocation.notes {
        writeln!(err, "{note}")?;
    }
    writeln!(out, "{}", relocation.said)?;
    reindex::write(&reindex::computed(cx)?, cx, out, err)?;
    for line in &relocation.after.err {
        writeln!(err, "{line}")?;
    }
    for line in &relocation.after.out {
        writeln!(out, "{line}")?;
    }
    Ok(0)
}

/// Promises' part of a move: the dstask retag lines a renamed person or series with no `dstask_tag` needs.
struct Retag<'a, 'b>(&'a Context<'b>);

impl RelocationHook for Retag<'_, '_> {
    fn moving(&self, moving: &Moving<'_>) -> Result<Said, Refusal> {
        let Some(page) = moving.page else { return Ok(Said::default()) };
        let said = hints(page, stem(moving.from.as_str()), stem(moving.to.as_str()), || self.0.task_read());
        Ok(Said { out: said.out, err: said.err })
    }
}
