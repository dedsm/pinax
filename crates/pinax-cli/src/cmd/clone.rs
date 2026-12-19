//! `pinax clone URL [DIR] [--key-file F]` (brain.py's `cmd_clone`, 12899–12917): the store at URL brought to this
//! machine. Lifecycle's `clone` makes the clone (git clone into a place nothing holds), then the Commits context's
//! hooks are installed, then, with `--key-file`, the Encryption context's unlock runs as `pinax encrypt --unlock
//! --key-file` runs it (under the unlock lock); without it the clone stays locked and the next step is printed.

use std::io::Write;

use pinax_lifecycle::clone::{clone, cloned};

use super::encrypt::unlocked;
use super::{Context, Ran, install_hooks};
use crate::args::CloneArgs;

/// Runs `clone` with `args`: the clone made, its hooks installed and, with a key file, unlocked, exit 0; or the
/// refusal, exit 1. The first step that refuses stops it.
pub fn run(args: &CloneArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    clone(cx.store, &args.url, cx.cwd, cx.git)?;
    install_hooks(cx)?;
    match &args.key_file {
        None => writeln!(out, "{}", cloned(cx.store, cx.bare_store))?,
        Some(file) => unlocked(Some(file), cx, out, err)?,
    }
    Ok(0)
}
