use std::io::Write;

use pinax_config::resolved::Resolved;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_links::hooks::RelocationHook;
use pinax_links::relocate::{RelocateError, Request, relocate};
use pinax_meetings::relocate::{Guard, neutral as rename_neutral};
use pinax_pages::frontmatter::parse;
use pinax_pages::page::{Page, stem};
use pinax_pages::plan::Store;
use pinax_pages::resolve::store_pages;
use pinax_tasks::retag::{Retag, Retagged, Retagging};
use pinax_workspaces::claims::claims_one;

use super::hook::after_a_change_of_tasks;
use super::tasks_kept::{TasksKept, keep_files, tasks_in};
use super::{Context, Ran, Stop, apply, reindex, unreadable};

#[derive(Debug, clap::Args)]
pub struct MvArgs {
    /// The page: a slug, or a path from the store's root.
    pub page: String,
    /// Where it goes: <bucket>/<slug> (e.g. archive/foo); .md optional.
    pub dest: Option<String>,
    /// Adopt a note you wrote for yourself, mis-filed in raw/, as an event page.
    #[arg(long)]
    pub event: bool,
    /// With --event: the page it serves.
    #[arg(long, value_name = "P")]
    pub parent: Option<String>,
    /// Give a readable sensitive page (a series, its meetings, a review or evidence about a person) its neutral ID.
    #[arg(long)]
    pub neutral: bool,
}

fn refusal(e: RelocateError) -> Refusal {
    match e {
        RelocateError::Refused(refusal) => refusal,
        RelocateError::Unreadable(u) => unreadable(&u.path, u.error),
    }
}

pub fn run(args: &MvArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    if args.neutral {
        return neutral(args, cx, out, err);
    }
    let from = cx.page(&args.page)?;
    let listed = cx.universe.files();
    let pages = if cx.meetings().is_ok() { store_pages(&listed, cx.files) } else { Vec::new() };
    let guard = Guard { pages: &pages, claims: &claims_one };
    let hooks: [&dyn RelocationHook; 1] = [&guard];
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
    let indexed = index(cx, out, err);
    for line in &relocation.after.err {
        writeln!(err, "{line}")?;
    }
    for line in &relocation.after.out {
        writeln!(out, "{line}")?;
    }
    let moved = relocation.writes.iter().find(|(path, _)| *path == relocation.to).and_then(|(_, text)| parse(text));
    if let Some(page) = moved {
        retag(cx, &page, (stem(relocation.from.as_str()), stem(relocation.to.as_str())), out, err)?;
    }
    indexed
}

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
    let indexed = index(cx, out, err);
    for line in &done.plan {
        writeln!(out, "{line}")?;
    }
    let moved = done.renaming.writes.first().and_then(|(_, text)| parse(text));
    if let Some(((old, new), page)) = done.stems.as_ref().zip(moved) {
        retag(cx, &page, (old, new), out, err)?;
    }
    indexed
}

fn index(cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    reindex::write(&reindex::computed(cx)?, cx, out, err)?;
    Ok(0)
}

fn retag(
    cx: &Context<'_>,
    page: &Page,
    (old, new): (&str, &str),
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> std::io::Result<()> {
    let Some(retag) = Retag::of(page, old, new) else { return Ok(()) };
    let config = cx.config().unwrap_or_else(|_| Resolved::defaults());
    out.flush()?;
    let (retagged, kept) = match retag.planned(cx.keeper(&config)) {
        Retagging::Nothing => return Ok(()),
        Retagging::Unread(why) => (Retagged { out: None, err: Some(why) }, None),
        Retagging::Files(files) => {
            let tasks = tasks_in(&files);
            match keep_files(files, cx) {
                Ok(kept) => (retag.said(tasks, Ok(())), kept),
                Err(why) => (retag.said(tasks, Err(why)), None),
            }
        }
    };
    if let Some(line) = &retagged.err {
        writeln!(err, "{line}")?;
    }
    if let Some(line) = &retagged.out {
        writeln!(out, "{line}")?;
    }
    if let Some(TasksKept { left, push: _ }) = kept {
        if let Some(left) = left {
            writeln!(err, "pinax: {left}")?;
        }
        after_a_change_of_tasks(cx, err);
    }
    Ok(())
}
