//! `pinax set`, `unset`, `done` and `tag` (brain.py's `cmd_set`, `cmd_unset`, `cmd_done`, `cmd_tag`): each page's
//! write is the Pages context's to plan (`pinax_pages::set`, `done`, `tag`); here the page is resolved, the store's
//! configuration gives the fields it declares, the Links context answers what only it can say about a reference, and
//! the plan is applied and its lines printed.

use std::collections::BTreeSet;
use std::io::{self, Write};

use pinax_config::resolved::{self, Resolved};
use pinax_config::validate::BuiltinFields;
use pinax_kernel::finding::Finding;
use pinax_kernel::refusal::Refusal;
use pinax_kernel::relpath::RelPath;
use pinax_links::graph::cycles_through;
use pinax_links::lint::{UNRESOLVED_LINK, problem};
use pinax_pages::done::done as plan_done;
use pinax_pages::fields;
use pinax_pages::new::Store;
use pinax_pages::page::Page;
use pinax_pages::plan::Plan;
use pinax_pages::set::{EditError, Setting, StoreLinks, Unsetting, set as plan_set, unset as plan_unset};
use pinax_pages::tag::tag as plan_tag;

use super::{Context, unreadable};
use crate::args::{PageArgs, SetArgs, TagArgs, UnsetArgs};

/// The Links context's answers, over the store's files git sees.
struct Links<'a>(&'a [RelPath]);

impl StoreLinks for Links<'_> {
    fn unresolved(&self, path: &RelPath, target: &str) -> Option<Finding> {
        problem(self.0, target).map(|p| Finding::error(UNRESOLVED_LINK, path, p.to_string()))
    }

    fn cycles_through(&self, pages: &[(RelPath, Page)], path: &RelPath) -> Vec<Finding> {
        cycles_through(pages, path)
    }
}

/// Runs `set`.
pub fn set(args: &SetArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let planned =
        Setting::parse(&args.page, &args.field, &args.value).map_err(EditError::Refused).and_then(|setting| {
            edit(cx, &args.page, |path, store, listed| {
                plan_set(&setting, path, store, &Links(listed), cx.clock.today())
            })
        });
    apply(planned, cx, out, err)
}

/// Runs `unset`.
pub fn unset(args: &UnsetArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let planned = Unsetting::parse(&args.field).map_err(EditError::Refused).and_then(|unsetting| {
        edit(cx, &args.page, |path, store, _| plan_unset(&unsetting, path, store, cx.clock.today()))
    });
    apply(planned, cx, out, err)
}

/// Runs `done`.
pub fn done(args: &PageArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let planned = edit(cx, &args.page, |path, store, _| plan_done(path, store, cx.clock.today()));
    apply(planned, cx, out, err)
}

/// Runs `tag`.
pub fn tag(args: &TagArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let planned = edit(cx, &args.page, |path, store, _| plan_tag(path, &args.changes, store, cx.clock.today()));
    apply(planned, cx, out, err)
}

/// The plan `writer` makes for the page `named` names, in the store as the run sees it.
fn edit(
    cx: &Context<'_>,
    named: &str,
    writer: impl FnOnce(&RelPath, &Store<'_>, &[RelPath]) -> Result<Plan, EditError>,
) -> Result<Plan, EditError> {
    let path = cx.page(named)?;
    let builtin: Vec<&str> = fields::names().collect();
    let extra: BTreeSet<String> = resolved::load(cx.files, cx.machine, cx.store, BuiltinFields(&builtin))
        .map(|config| Resolved::extra_fields(&config))
        .unwrap_or_default();
    let listed = cx.universe.files();
    writer(&path, &Store { files: cx.files, listed: &listed, extra: &extra }, &listed)
}

/// Applies `planned` and prints its lines on `out`, exit 0; a refusal on `err`, exit 1, with nothing written.
fn apply(
    planned: Result<Plan, EditError>,
    cx: &Context<'_>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<u8> {
    let plan = match planned {
        Ok(plan) => plan,
        Err(e) => {
            let refusal: Refusal = match e {
                EditError::Refused(refusal) => refusal,
                EditError::Unreadable(u) => unreadable(&u.path, u.error),
            };
            writeln!(err, "pinax: {refusal}")?;
            return Ok(refusal.exit_status());
        }
    };
    for write in plan.set().writes() {
        if let Err(why) = cx.writer.write(&write.path, write.text.as_bytes()) {
            writeln!(err, "pinax: {}: cannot be written ({why})", write.path)?;
            return Ok(1);
        }
    }
    for line in plan.out() {
        writeln!(out, "{line}")?;
    }
    Ok(0)
}
