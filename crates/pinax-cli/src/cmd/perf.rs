//! `pinax perf <review> [--write] [--json]`, `pinax perf --list [--json]` and `pinax perf --new [<person>]` (brain.py's
//! `cmd_perf`): a review page's evidence region gathered, kept or printed, every subject's reviews listed, or the page
//! a declared cycle calls for created. What a review gathers, and where its region goes, is the Meetings context's, the
//! renderings the Views context's; here the flags are judged in brain's order, the store, the log and dstask read, the
//! page written and its path printed.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

use pinax_config::resolved::Resolved;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_links::blanking::texts;
use pinax_meetings::cycles::cycles;
use pinax_meetings::perf::{
    LogLine, World, collect, cycle_for, finished, is_review, person_named, requested, subjects, written,
};
use pinax_meetings::sensitive::set;
use pinax_pages::milestones::scan;
use pinax_pages::new::{NewError, Store, new};
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_promises::read::{Settings, read_resolved};
use pinax_views::perf::{PerfView, ReviewsList};

use super::edit::Links;
use super::meet::head;
use super::{Context, Ran, apply, json, pages_set, unreadable};
use crate::args::PerfArgs;

/// A refusal of the flags given, saying `why`.
fn usage(why: &str) -> Refusal {
    Refusal::new(RefusalCode::BadValue, why)
}

/// Runs `perf` with `args`.
pub fn run(args: &PerfArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    if args.list {
        if args.page.is_some() || args.new || args.write {
            return Err(usage("--list reads every subject's reviews: pinax perf --list [--json]").into());
        }
        cx.meetings()?;
        return list(args, cx, out);
    }
    cx.meetings()?;
    if args.new {
        if args.write || args.json {
            return Err(usage("--new creates a page: it takes no --write or --json").into());
        }
        return create(args, cx, out);
    }
    let Some(named) = args.page.as_deref() else {
        return Err(usage("pinax perf <review page> [--write] [--json] | --new [<person>]").into());
    };
    gather(named, args, cx, out)
}

/// The configuration in force, the defaults when it cannot be read (`check` reports that).
fn config(cx: &Context<'_>) -> Resolved {
    cx.config().unwrap_or_else(|_| Resolved::defaults())
}

/// `perf <review>`: the region printed, kept in the page (`--write`), or what it is made of (`--json`).
fn gather(named: &str, args: &PerfArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let listed = cx.universe.files();
    let pages = store_pages(&listed, cx.files);
    let index = RefIndex::of(&pages);
    let path = cx.page(named)?;
    let review = pages
        .iter()
        .find(|(p, _)| *p == path)
        .filter(|(_, p)| is_review(p))
        .ok_or_else(|| usage(&format!("{named} is not a perf-review page (tag perf-review)")))?;
    if args.write && finished(&review.1) {
        let status = review.1.text("status").unwrap_or_default();
        return Err(usage(&format!("{} is {status}: a finished review is frozen", review.0)).into());
    }
    let Some(due) = pinax_meetings::cycles::due_of(&review.1) else {
        let slug = pinax_pages::page::stem(review.0.as_str());
        return Err(usage(&format!("{} has no due date — pinax set {slug} due YYYY-MM-DD", review.0)).into());
    };
    let config = config(cx);
    let log: Vec<LogLine> = pinax_capture::log::all_entries(&listed, cx.files)
        .into_iter()
        .map(|e| LogLine { date: e.date, text: e.text })
        .collect();
    let milestones: BTreeMap<RelPath, (usize, usize)> = pages
        .iter()
        .map(|(path, page)| {
            let found = scan(&texts(page.body()));
            (path.clone(), (found.iter().filter(|m| m.ticked).count(), found.len()))
        })
        .collect();
    let settings = Settings::of(&config);
    let open = cx.task_read();
    let resolved = read_resolved(settings, false, cx.tasks);
    let world = World {
        pages: &pages,
        index: &index,
        config: &config,
        log: &log,
        milestones: &milestones,
        open: &open,
        resolved: &resolved,
        today: cx.clock.today(),
    };
    let view = PerfView { collected: collect(review, due, &world) };
    if args.json {
        writeln!(out, "{}", json::dumps(&view.document()))?;
    } else if args.write {
        let text = written(&review.1, &view.collected.region(), cx.clock.today());
        apply(cx, [(&review.0, text.as_str())])?;
        writeln!(out, "{}", review.0)?;
    } else {
        writeln!(out, "{}", view.text())?;
    }
    Ok(0)
}

/// `--list`: every subject's reviews, as text or as pinax.reviews/1 (a store the document cannot read gives its head
/// and nothing in it).
fn list(args: &PerfArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let (made, head) = head(cx);
    let readable = !args.json || head.readable();
    let pages = if readable { store_pages(&cx.universe.files(), cx.files) } else { Vec::new() };
    let index = RefIndex::of(&pages);
    let view = readable.then(|| ReviewsList { subjects: subjects(&pages, &index, &config(cx), cx.clock.today()) });
    if !args.json {
        out.write_all(view.as_ref().map(ReviewsList::text).unwrap_or_default().as_bytes())?;
        return Ok(0);
    }
    let sensitive: BTreeSet<RelPath> = set(&pages).into_keys().collect();
    let doc = ReviewsList::document(view.as_ref(), made, head, &|p| sensitive.contains(p));
    writeln!(out, "{}", json::dumps(&doc))?;
    Ok(0)
}

/// `--new [<person>]`: the review page the subject's declared cycle calls for.
fn create(args: &PerfArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let listed = cx.universe.files();
    let pages = store_pages(&listed, cx.files);
    let index = RefIndex::of(&pages);
    let config = config(cx);
    let person = person_named(args.page.as_deref(), &index)?;
    let found = cycles(&pages, &index, &config, cx.clock.today());
    let cycle = cycle_for(person, &found)?;
    let (request, shape) = requested(cycle, person, cx.clock.now())?;
    let extra = cx.extra_fields();
    let store = Store { files: cx.files, listed: &listed, extra: &extra };
    let plan = new(&request, Some(&shape), &store, &Links(&listed), cx.clock.today()).map_err(|e| match e {
        NewError::Refused(refusal) => refusal,
        NewError::Unreadable(u) => unreadable(&u.path, u.error),
    })?;
    apply(cx, pages_set(plan.set()))?;
    for line in plan.out() {
        writeln!(out, "{line}")?;
    }
    Ok(0)
}
