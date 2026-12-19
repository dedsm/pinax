//! `pinax clone URL [DIR] [--key-file F]` (brain.py's `cmd_clone`, 12899–12917): the store at URL brought to this
//! machine. Lifecycle's `clone` makes the clone (git clone into a place nothing holds), then the Commits context's
//! hooks are installed, then, with `--key-file`, the Encryption context's unlock runs as `pinax encrypt --unlock
//! --key-file` runs it (under the unlock lock); without it the clone stays locked and the next step is printed.

use std::io::{self, Write};

use pinax_kernel::refusal::Refusal;
use pinax_lifecycle::clone::{clone, cloned};

use super::encrypt::{UNLOCKED, key_file, unlock};
use super::{Context, install_hooks};
use crate::args::CloneArgs;

/// Runs `clone` with `args`: the clone made, its hooks installed and, with a key file, unlocked, exit 0; or the
/// refusal on `err`, exit 1.
pub fn run(args: &CloneArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    match steps(args, cx, out, err) {
        Ok(written) => written.map(|()| 0),
        Err(refused) => {
            writeln!(err, "pinax: {refused}")?;
            Ok(refused.exit_status())
        }
    }
}

/// The clone, the hooks, then the unlock or the next step; the first step that refuses stops it.
fn steps(
    args: &CloneArgs,
    cx: &Context<'_>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<io::Result<()>, Refusal> {
    clone(cx.store, &args.url, cx.cwd, cx.git)?;
    install_hooks(cx)?;
    let Some(file) = &args.key_file else {
        return Ok(writeln!(out, "{}", cloned(cx.store, cx.bare_store)));
    };
    // After another command's unlock, never during it.
    let _held = cx.unlock().take_turn(err)?;
    unlock(Some(&key_file(file, cx)), cx, out, err)?;
    Ok(writeln!(out, "{UNLOCKED}"))
}
