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

#[derive(Debug, clap::Args)]
pub struct SetArgs {
    /// The page: a slug, or a path from the store's root.
    pub page: String,
    /// A settable field of the registry.
    pub field: String,
    /// Its value (it may start with a dash); `today` for a date field.
    #[arg(allow_hyphen_values = true)]
    pub value: String,
}

#[derive(Debug, clap::Args)]
pub struct UnsetArgs {
    /// The page: a slug, or a path from the store's root.
    pub page: String,
    /// The field to remove: any but a required one.
    pub field: String,
}

#[derive(Debug, clap::Args)]
pub struct PageArgs {
    /// The page: a slug, or a path from the store's root.
    pub page: String,
}

#[derive(Debug, clap::Args)]
pub struct TagArgs {
    /// The page: a slug, or a path from the store's root.
    pub page: String,
    /// The changes: +tag to add, -tag to remove.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub changes: Vec<String>,
}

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

pub(super) fn edit(
    cx: &Context<'_>,
    named: &str,
    writer: impl FnOnce(&RelPath, &Store<'_>, &[RelPath]) -> Result<Plan, EditError>,
) -> Result<Plan, EditError> {
    let path = cx.page(named)?;
    let extra = cx.extra_fields();
    let listed = cx.universe.files();
    writer(&path, &Store { files: cx.files, listed: &listed, extra: &extra }, &listed)
}

pub(super) fn apply_plan(planned: Result<Plan, EditError>, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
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
