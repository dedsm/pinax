use std::io::{self, BufRead, Write};

use pinax_fs::home::DiskHome;
use pinax_lifecycle::agents::{Act, Plan, Said, is_yes};

use super::hooks::program;
use super::{Context, Ran, Stop};
use crate::args::SetupArgs;

pub fn run(args: &SetupArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let home =
        cx.home.ok_or_else(|| Stop::Failed("no home directory, so no place for an agent's folder".to_owned()))?;
    let home = DiskHome::new(home);
    let act = if args.remove { Act::Remove } else { Act::Write };
    let plan = Plan::new(act, &home, program(cx)?);
    let is_whole = say(&plan.stands(), out, err)?;
    if !plan.has_changes() {
        return Ok(u8::from(!is_whole));
    }
    if !args.yes {
        for line in plan.proposed() {
            writeln!(out, "{line}")?;
        }
        if !cx.stdin_tty {
            let flags = if args.remove { "--remove --yes" } else { "--yes" };
            let said = plan.refused();
            writeln!(
                err,
                "pinax: {said}: there is no terminal to ask on. `pinax setup {flags}` does it without asking"
            )?;
            return Ok(2);
        }
        write!(out, "{}", plan.question())?;
        out.flush()?;
        let mut answer = String::new();
        io::stdin().lock().read_line(&mut answer)?;
        if !is_yes(&answer) {
            writeln!(out, "{}", plan.refused())?;
            return Ok(u8::from(!is_whole));
        }
    }
    let is_done = say(&plan.carry_out(), out, err)?;
    Ok(u8::from(!(is_whole && is_done)))
}

fn say(said: &[Said], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<bool> {
    for one in said {
        match one {
            Said::Out(line) => writeln!(out, "{line}")?,
            Said::LeftOut(line) => writeln!(err, "pinax: {line}")?,
        }
    }
    Ok(!said.iter().any(|one| matches!(one, Said::LeftOut(_))))
}
