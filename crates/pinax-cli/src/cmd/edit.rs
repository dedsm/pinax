//! `pinax set`, `unset`, `done` and `tag` (brain.py's `cmd_set`, `cmd_unset`, `cmd_done`, `cmd_tag`).

use std::io::Write;

use pinax_kernel::finding::Finding;
use pinax_kernel::relpath::RelPath;
use pinax_links::graph::cycles_through;
use pinax_links::lint::unresolved;
use pinax_pages::done::done as plan_done;
use pinax_pages::new::Store;
use pinax_pages::page::Page;
use pinax_pages::plan::Plan;
use pinax_pages::set::{EditError, Setting, StoreLinks, Unsetting, set as plan_set, unset as plan_unset};
use pinax_pages::tag::tag as plan_tag;

use super::{Context, Ran, apply, pages_set, unreadable};
use crate::args::{PageArgs, SetArgs, TagArgs, UnsetArgs};

pub(super) struct Links<'a>(pub(super) &'a [RelPath]);

impl StoreLinks for Links<'_> {
    fn unresolved(&self, path: &RelPath, target: &str) -> Option<Finding> {
        unresolved(self.0, path, target)
    }

    fn cycles_through(&self, pages: &[(RelPath, Page)], path: &RelPath) -> Vec<Finding> {
        cycles_through(pages, path)
    }
}

pub fn set(args: &SetArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let planned =
        Setting::parse(&args.page, &args.field, &args.value).map_err(EditError::Refused).and_then(|setting| {
            edit(cx, &args.page, |path, store, listed| {
                plan_set(&setting, path, store, &Links(listed), cx.clock.today())
            })
        });
    apply_plan(planned, cx, out)
}

pub fn unset(args: &UnsetArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let planned = Unsetting::parse(&args.field).map_err(EditError::Refused).and_then(|unsetting| {
        edit(cx, &args.page, |path, store, _| plan_unset(&unsetting, path, store, cx.clock.today()))
    });
    apply_plan(planned, cx, out)
}

pub fn done(args: &PageArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let planned = edit(cx, &args.page, |path, store, _| plan_done(path, store, cx.clock.today()));
    apply_plan(planned, cx, out)
}

pub fn tag(args: &TagArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let planned = edit(cx, &args.page, |path, store, _| plan_tag(path, &args.changes, store, cx.clock.today()));
    apply_plan(planned, cx, out)
}

fn edit(
    cx: &Context<'_>,
    named: &str,
    writer: impl FnOnce(&RelPath, &Store<'_>, &[RelPath]) -> Result<Plan, EditError>,
) -> Result<Plan, EditError> {
    let path = cx.page(named)?;
    let extra = cx.extra_fields();
    let listed = cx.universe.files();
    writer(&path, &Store { files: cx.files, listed: &listed, extra: &extra }, &listed)
}

fn apply_plan(planned: Result<Plan, EditError>, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let plan = planned.map_err(|e| match e {
        EditError::Refused(refusal) => refusal,
        EditError::Unreadable(u) => unreadable(&u.path, u.error),
    })?;
    apply(cx, pages_set(plan.set()))?;
    for line in plan.out() {
        writeln!(out, "{line}")?;
    }
    Ok(0)
}
