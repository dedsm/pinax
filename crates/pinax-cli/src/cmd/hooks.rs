use std::io::Write;

use pinax_commits::hooks::{NOT_INSTALLED, install, problems};
use pinax_commits::ports::HooksDir;
use pinax_encryption::refusal::without_git;
use pinax_kernel::refusal::{Refusal, RefusalCode};

use super::{Context, Ran, Stop};

#[derive(Debug, clap::Args)]
pub struct HooksArgs {
    /// Write each hook's shim and pin this store's core.hooksPath to the hooks directory, then check them.
    #[arg(long)]
    pub install: bool,
    /// Say whether git runs the hooks, naming every problem; repair nothing.
    #[arg(long)]
    pub check: bool,
}

pub fn run(args: &HooksArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    installed(args, cx, out)?;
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

fn installed(args: &HooksArgs, cx: &Context<'_>, out: &mut dyn Write) -> Result<(), Stop> {
    cx.repository()?;
    if let Some(refusal) = without_git(cx.repo) {
        return Err(refusal.into());
    }
    if !args.install {
        return Ok(());
    }
    install_hooks(cx)?;
    writeln!(out, "{}", pinax_commits::hooks::installed(&HooksDir::location(cx.git)))?;
    Ok(())
}

pub fn install_hooks(cx: &Context<'_>) -> Result<(), Refusal> {
    install(cx.git, program(cx)?)
}

pub fn program<'a>(cx: &Context<'a>) -> Result<&'a str, Refusal> {
    let exe = cx.exe.map_err(|why| {
        Refusal::new(
            RefusalCode::BadValue,
            format!("cannot tell where this binary is, for the hooks to run it ({why})"),
        )
    })?;
    exe.to_str().ok_or_else(|| {
        Refusal::new(
            RefusalCode::BadValue,
            format!("{}: the hooks cannot name a path that is not UTF-8", exe.display()),
        )
    })
}
