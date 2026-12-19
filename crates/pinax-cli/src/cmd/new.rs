//! `pinax new KIND SLUG` (brain.py's `cmd_new`): the page is the Pages context's to plan (`pinax_pages::new`), its
//! shape the flag's (`pinax_pages::shapes`); here the store's configuration gives the fields it declares, the plan is
//! applied, and its path printed.

use std::io::Write;

use pinax_pages::new::{NewError, Store, new};

use super::{Context, Ran, apply, pages_set, unreadable};
use crate::args::NewArgs;

/// Runs `new` with `args`: the page's path on stdout, exit 0; a refusal, exit 1, with nothing written.
pub fn run(args: &NewArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let extra = cx.extra_fields();
    let listed = cx.universe.files();
    let store = Store { files: cx.files, listed: &listed, extra: &extra };
    let plan = new(&args.request(), args.shape().as_deref(), &store, cx.clock.today()).map_err(|e| match e {
        NewError::Refused(refusal) => refusal,
        NewError::Unreadable(u) => unreadable(&u.path, u.error),
    })?;
    apply(cx, pages_set(plan.set()))?;
    for line in plan.out() {
        writeln!(out, "{line}")?;
    }
    Ok(0)
}
