use std::ffi::OsString;
use std::io::{self, Write};

use clap::ArgGroup;
use pinax_attention::notify::{FAILED, NO_GIT, Schedule, claim, status_lines};
use pinax_attention::ports::Notifier;
use pinax_attention::session::Vitals;
use pinax_config::resolved::Resolved;
use pinax_encryption::ports::Checkout;
use pinax_fs::store::store_key;
use pinax_notifier::command::Sender;
use pinax_notifier::desktop::Desktop;

use super::{Context, Ran, health};

#[derive(Debug, clap::Args)]
#[command(group = ArgGroup::new("mode").required(true).multiple(false))]
pub struct NotifyArgs {
    /// Exit 0 and claim the slot when one is due, 3 when none is.
    #[arg(long, group = "mode")]
    pub claim: bool,
    /// The schedule, the last claimed slot and the next one.
    #[arg(long, group = "mode")]
    pub status: bool,
    /// Claim the slot when one is due, and show what the store needs as a notification of the desktop.
    #[arg(long, group = "mode")]
    pub show: bool,
    /// With --show: the command that shows the message in the desktop's place, given it as its last argument.
    #[arg(last = true, value_name = "COMMAND", requires = "show", conflicts_with_all = ["claim", "status"])]
    pub sender: Vec<OsString>,
}

pub fn schedule(cx: &Context<'_>) -> (Schedule, Option<String>) {
    match cx.config() {
        Ok(config) => (Schedule::of(&config), config.problems().next().map(ToString::to_string)),
        Err(unavailable) => (Schedule::of(&Resolved::defaults()), Some(unavailable.to_string())),
    }
}

pub fn ledger_key(cx: &Context<'_>) -> String {
    store_key(cx.store).display().to_string()
}

fn notifier(args: &NotifyArgs) -> Box<dyn Notifier> {
    match args.sender.split_first() {
        Some((program, rest)) => Box::new(Sender::new(program, rest)),
        None => Box::new(Desktop),
    }
}

fn shown(args: &NotifyArgs, message: &str, err: &mut dyn Write) -> io::Result<u8> {
    if message.is_empty() {
        return Ok(0);
    }
    match notifier(args).show(message) {
        Ok(()) => Ok(0),
        Err(why) => writeln!(err, "pinax notify: {why}").map(|()| 1),
    }
}

pub fn unclaimed(args: &NotifyArgs, err: &mut dyn Write) -> io::Result<u8> {
    shown(args, FAILED, err)
}

pub fn run(args: &NotifyArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let (schedule, why) = schedule(cx);
    let key = ledger_key(cx);
    let now = cx.clock.now();
    if args.show {
        let message = match claim(cx.ledger, &key, &schedule, now) {
            Ok(false) => return Ok(0),
            Ok(true) if matches!(cx.repo.checkout(), Checkout::NoGit(_)) => Ok(NO_GIT.to_owned()),
            Ok(true) => health::news(cx).map_or_else(
                |why| {
                    writeln!(err, "{}", health::broken(&why))?;
                    Ok(Vitals::failed().text)
                },
                |lines| Ok(lines.join("\n")),
            ),
            Err(why) => writeln!(err, "pinax notify: {why}").map(|()| FAILED.to_owned()),
        };
        return Ok(shown(args, &message?, err)?);
    }
    if args.claim {
        return match claim(cx.ledger, &key, &schedule, now) {
            Ok(due) => Ok(if due { 0 } else { 3 }),
            Err(e) => {
                writeln!(err, "pinax notify: {e}")?;
                Ok(1)
            }
        };
    }
    match cx.ledger.read() {
        Ok(ledger) => {
            let path = cx.ledger.path();
            for line in status_lines(cx.store, &schedule, why.as_deref(), ledger.stores.get(&key), &path, now) {
                writeln!(out, "{line}")?;
            }
            Ok(0)
        }
        Err(e) => {
            writeln!(err, "pinax notify: {e}")?;
            Ok(1)
        }
    }
}
