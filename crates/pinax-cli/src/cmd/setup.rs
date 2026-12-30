use std::io::{self, BufRead, Write};

use pinax_fs::home::DiskHome;
use pinax_lifecycle::agents;
use pinax_lifecycle::ports::{PersonHome, Timer};
use pinax_lifecycle::reminders::{self, Service};
use pinax_lifecycle::setup::{Act, NOTHING_THERE, Part, Said, is_yes};
use pinax_timer::launchd::Launchd;
use pinax_timer::systemd::Systemd;

use super::hooks::program;
use super::{Context, Ran, Stop};

#[derive(Debug, clap::Args)]
pub struct SetupArgs {
    /// Take away what `pinax setup` wrote, and nothing else.
    #[arg(long)]
    pub remove: bool,
    /// Do it without asking.
    #[arg(long)]
    pub yes: bool,
}

pub fn run(args: &SetupArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let home =
        cx.home.ok_or_else(|| Stop::Failed("no home directory, so no place for an agent's folder".to_owned()))?;
    let home = DiskHome::new(home);
    let act = if args.remove { Act::Remove } else { Act::Write };
    let pinax = program(cx)?;
    let timer = timer(cx, &home, pinax);
    let agents = agents::Plan::new(act, &home, pinax);
    let reminders = reminders::Plan::new(act, cx.timers.0, &home, timer.as_ref(), pinax, &timed(cx));
    let parts: [&dyn Part; 2] = [&agents, &reminders];
    let mut is_whole = true;
    for part in parts {
        is_whole &= say(&part.stands(), out, err)?;
    }
    let changing: Vec<_> = parts.into_iter().filter(|part| !part.proposed().is_empty()).collect();
    if args.remove && changing.is_empty() && !parts.iter().any(|part| part.is_kept()) {
        writeln!(out, "{NOTHING_THERE}")?;
    }
    if !(changing.is_empty() || args.yes || cx.stdin_tty) {
        for part in changing {
            propose(part, out)?;
        }
        let flags = if args.remove { "--remove --yes" } else { "--yes" };
        let said = act.refused();
        writeln!(err, "pinax: {said}: there is no terminal to ask on. `pinax setup {flags}` does it without asking")?;
        return Ok(2);
    }
    for part in changing {
        if args.yes || is_agreed(part, act, out)? {
            is_whole &= say(&part.carry_out(), out, err)?;
        } else {
            writeln!(out, "{}", part.refused())?;
        }
    }
    Ok(u8::from(!is_whole))
}

pub(super) fn timer(cx: &Context<'_>, home: &DiskHome, pinax: &str) -> Box<dyn Timer> {
    let (service, tool) = cx.timers;
    match service {
        Service::Systemd => Box::new(Systemd::new(tool.clone(), reminders::name())),
        Service::Launchd => {
            let agent = service.files(pinax).first().map(|(path, _)| home.shown(path)).unwrap_or_default();
            Box::new(Launchd::new(tool.clone(), reminders::name(), agent))
        }
    }
}

pub(super) fn propose(part: &dyn Part, out: &mut dyn Write) -> io::Result<()> {
    part.proposed().iter().try_for_each(|line| writeln!(out, "{line}"))
}

fn is_agreed(part: &dyn Part, act: Act, out: &mut dyn Write) -> io::Result<bool> {
    propose(part, out)?;
    says_yes(part.question().asks(act), out)
}

pub(super) fn says_yes(question: &str, out: &mut dyn Write) -> io::Result<bool> {
    write!(out, "{question} [y/N] ")?;
    out.flush()?;
    let mut answer = String::new();
    io::stdin().lock().read_line(&mut answer)?;
    Ok(is_yes(&answer))
}

pub(super) fn say(said: &[Said], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<bool> {
    for one in said {
        match one {
            Said::Out(line) => writeln!(out, "{line}")?,
            Said::LeftOut(line) => writeln!(err, "pinax: {line}")?,
        }
    }
    Ok(!said.iter().any(|one| matches!(one, Said::LeftOut(_))))
}

pub(super) fn timed(cx: &Context<'_>) -> String {
    let store = cx.store_with_no_variable.unwrap_or(cx.store);
    match cx.home.and_then(|home| store.strip_prefix(home).ok()) {
        Some(under) => format!("~/{}", under.display()),
        None => store.display().to_string(),
    }
}
