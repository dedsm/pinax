//! `pinax clone URL [DIR] [--key-file F]` (brain.py's `cmd_clone`, 12899–12917).

use std::io::Write;

use pinax_lifecycle::clone::{clone, cloned};

use super::encrypt::unlocked;
use super::{Context, Ran, install_hooks};
use crate::args::CloneArgs;

pub fn run(args: &CloneArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    clone(cx.store, &args.url, cx.cwd, cx.git)?;
    install_hooks(cx)?;
    match &args.key_file {
        None => writeln!(out, "{}", cloned(cx.store, cx.bare_store))?,
        Some(file) => unlocked(Some(file), cx, out, err)?,
    }
    Ok(0)
}
