//! `pinax new KIND SLUG` (brain.py's `cmd_new`): the page is the Pages context's to plan (`pinax_pages::new`), its
//! shape the flag's (`pinax_pages::shapes`); here the store's configuration gives the fields it declares, the plan is
//! applied, and its path printed.

use std::io::{self, Write};

use pinax_config::resolved::{self, Resolved};
use pinax_config::validate::BuiltinFields;
use pinax_pages::fields;
use pinax_pages::new::{NewError, Store, new};

use super::{Context, unreadable};
use crate::args::NewArgs;

/// Runs `new` with `args`: the page's path on stdout, exit 0; a refusal on stderr, exit 1, with nothing written.
pub fn run(args: &NewArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let builtin: Vec<&str> = fields::names().collect();
    let extra = resolved::load(cx.files, cx.machine, cx.store, BuiltinFields(&builtin))
        .map(|config| Resolved::extra_fields(&config))
        .unwrap_or_default();
    let listed = cx.universe.files();
    let store = Store { files: cx.files, listed: &listed, extra: &extra };
    let plan = match new(&args.request(), args.shape().as_deref(), &store, cx.clock.today()) {
        Ok(plan) => plan,
        Err(e) => {
            let refusal = match e {
                NewError::Refused(refusal) => refusal,
                NewError::Unreadable(u) => unreadable(&u.path, u.error),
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
