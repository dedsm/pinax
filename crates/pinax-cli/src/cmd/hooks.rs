//! `pinax hooks [--install|--check]` (brain.py's `cmd_hooks`, 12541–12557). The shims, the check and the install
//! are the Commits context's (`pinax_commits::hooks`), over the store's hooks directory through the git adapter; here
//! a directory that is no repository is refused, the shims are given this binary's path, and the verdict is said.

use std::io::{self, Write};

use pinax_commits::hooks::{NOT_INSTALLED, install, names, problems};
use pinax_commits::ports::HooksDir;
use pinax_encryption::ports::Checkout;
use pinax_kernel::refusal::{Refusal, RefusalCode};

use super::Context;
use crate::args::HooksArgs;

/// Runs `hooks` with `args`. `--install`: `installed <hooks> in <directory>` on stdout, then the check. The check:
/// `hooks: installed` (unless installing), exit 0; or every problem on stderr, exit 1.
pub fn run(args: &HooksArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    if let Err(refused) = installed(args, cx, out) {
        writeln!(err, "pinax: {refused}")?;
        return Ok(refused.exit_status());
    }
    let problems = problems(cx.git);
    if !problems.is_empty() {
        writeln!(err, "{NOT_INSTALLED}")?;
        for problem in &problems {
            writeln!(err, "  {problem}")?;
        }
        return Ok(1);
    }
    if !args.install {
        writeln!(out, "hooks: installed")?;
    }
    Ok(0)
}

/// The store a repository, and with `--install` its shims written and said: the refusal that stops it otherwise.
fn installed(args: &HooksArgs, cx: &Context<'_>, out: &mut dyn Write) -> Result<(), Refusal> {
    if cx.repo.checkout() == Checkout::NotARepository {
        return Err(Refusal::new(
            RefusalCode::NotARepository,
            format!("{} is not a git repository", cx.store.display()),
        ));
    }
    if !args.install {
        return Ok(());
    }
    install_hooks(cx)?;
    let said = writeln!(out, "installed {} in {}", names(), HooksDir::location(cx.git).display());
    said.map_err(|e| Refusal::new(RefusalCode::BadValue, format!("writing the output: {e}")))?;
    Ok(())
}

/// Writes the hooks' shims, which run this binary, and pins core.hooksPath (brain's `_install_hooks`): what
/// `hooks --install` does, and an unlock does first, silently.
pub fn install_hooks(cx: &Context<'_>) -> Result<(), Refusal> {
    let exe = cx.exe.map_err(|why| {
        Refusal::new(
            RefusalCode::BadValue,
            format!("cannot tell where this binary is, for the hooks to run it ({why})"),
        )
    })?;
    let program = exe.to_str().ok_or_else(|| {
        Refusal::new(
            RefusalCode::BadValue,
            format!("{}: the hooks cannot name a path that is not UTF-8", exe.display()),
        )
    })?;
    install(cx.git, program)
}
