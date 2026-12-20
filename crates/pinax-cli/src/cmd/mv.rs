//! `pinax mv PAGE DEST [--event] [--parent P]` and `pinax mv PAGE --neutral` (brain.py's `cmd_mv`): the move is the
//! Links context's to compute (`pinax_links::relocate`), a raw/ note's adoption the Pages context's
//! (`pinax_pages::event`), a sensitive page's neutral id the Meetings context's (`pinax_meetings::relocate`); here the
//! page is resolved, the store's configuration gives the fields it declares, the files are written and the old paths
//! removed, the notes and the move said, index.md rebuilt as `reindex` rebuilds it, and the hooks' lines said last:
//! N2's commit order (Meetings', while meetings are switched on), then the dstask retag lines a renamed person or
//! series needs (Promises' `retag`).

use std::io::Write;

use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_links::hooks::{Moving, RelocationHook, Said};
use pinax_links::relocate::{RelocateError, Request, relocate};
use pinax_meetings::relocate::{Guard, neutral as rename_neutral};
use pinax_pages::frontmatter::parse;
use pinax_pages::page::{Page, stem};
use pinax_pages::plan::Store;
use pinax_pages::resolve::store_pages;
use pinax_promises::retag::hints;
use pinax_workspaces::claims::claims_one;

use super::{Context, Ran, Stop, apply, reindex, unreadable};
use crate::args::MvArgs;

/// The refusal of a move `RelocateError` says.
fn refusal(e: RelocateError) -> Refusal {
    match e {
        RelocateError::Refused(refusal) => refusal,
        RelocateError::Unreadable(u) => unreadable(&u.path, u.error),
    }
}

/// Runs `mv` with `args`: the notes on stderr, the move then reindex's lines on stdout, exit 0; a refusal on stderr,
/// exit 1, with nothing written.
pub fn run(args: &MvArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    if args.neutral {
        return neutral(args, cx, out, err);
    }
    let from = cx.page(&args.page)?;
    let listed = cx.universe.files();
    // The contexts' hooks: Meetings' (while switched on) over the pages as they are before the move, then Promises'.
    let pages = if cx.meetings().is_ok() { store_pages(&listed, cx.files) } else { Vec::new() };
    let guard = Guard { pages: &pages, claims: &claims_one };
    let retag = Retag(cx);
    let hooks: [&dyn RelocationHook; 2] = [&guard, &retag];
    let extra = cx.extra_fields();
    let request = Request { from, dest: args.dest.as_deref(), event: args.event, parent: args.parent.as_deref() };
    let relocation =
        relocate(&request, &Store { files: cx.files, listed: &listed, extra: &extra }, &hooks, cx.clock.today())
            .map_err(refusal)?;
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

/// `mv PAGE --neutral`: the flags checked in brain's order, then the rename Meetings computes written, its old paths
/// and the series' emptied folder removed, what it renamed said, index.md rebuilt, N2's commit order, and the retag
/// lines of the page's old stem.
fn neutral(args: &MvArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let bad = |why: &str| Refusal::new(RefusalCode::BadValue, why);
    let from = cx.page(&args.page)?;
    if args.dest.is_some() {
        return Err(bad("--neutral picks the new name itself: give either a destination or --neutral").into());
    }
    if args.event || args.parent.as_deref().is_some_and(|p| !p.is_empty()) {
        return Err(bad("--event/--parent do not combine with --neutral").into());
    }
    cx.meetings()?;
    let listed = cx.universe.files();
    let extra = cx.extra_fields();
    let store = Store { files: cx.files, listed: &listed, extra: &extra };
    let pages = store_pages(&listed, cx.files);
    let done = rename_neutral(&from, &store, &pages, cx.clock.now(), cx.clock.today(), &claims_one).map_err(refusal)?;
    apply(cx, done.renaming.writes.iter().map(|(path, text)| (path, text.as_str())))?;
    for old in &done.renaming.removes {
        cx.writer.remove(old).map_err(|why| Stop::unwritten(old, "removed", &why))?;
    }
    if let Some(folder) = &done.folder {
        cx.writer.remove_empty_dir(folder).map_err(|why| Stop::unwritten(folder, "removed", &why))?;
    }
    for line in &done.said {
        writeln!(out, "{line}")?;
    }
    reindex::write(&reindex::computed(cx)?, cx, out, err)?;
    for line in &done.plan {
        writeln!(out, "{line}")?;
    }
    let moved = done.renaming.writes.first().and_then(|(_, text)| parse(text));
    if let (Some((old, new)), Some(page)) = (&done.stems, &moved) {
        let said = retag(cx, page, old, new);
        for line in &said.err {
            writeln!(err, "{line}")?;
        }
        for line in &said.out {
            writeln!(out, "{line}")?;
        }
    }
    Ok(0)
}

/// The dstask retag lines `page`, renamed from the stem `old` to `new`, needs.
fn retag(cx: &Context<'_>, page: &Page, old: &str, new: &str) -> Said {
    let said = hints(page, old, new, || cx.task_read());
    Said { out: said.out, err: said.err }
}

/// Promises' part of a move: the dstask retag lines a renamed person or series with no `dstask_tag` needs.
struct Retag<'a, 'b>(&'a Context<'b>);

impl RelocationHook for Retag<'_, '_> {
    fn moving(&self, moving: &Moving<'_>) -> Result<Said, Refusal> {
        let Some(page) = moving.page else { return Ok(Said::default()) };
        Ok(retag(self.0, page, stem(moving.from.as_str()), stem(moving.to.as_str())))
    }
}
