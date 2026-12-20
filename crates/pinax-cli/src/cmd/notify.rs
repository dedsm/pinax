//! `pinax notify --claim|--status` (brain.py 9832–9902): exit 0 when a slot is due and claimed, 3 when none is (or
//! notifications are disabled), 1 on an error, which names the ledger. The schedule comes from the layered
//! configuration `config` shows and `health --notify` reads, so they never disagree.

use std::io::Write;

use pinax_attention::notify::{Schedule, claim, status_lines};
use pinax_config::resolved::Resolved;
use pinax_fs::store::store_key;

use super::{Context, Ran};
use crate::args::NotifyArgs;

pub fn schedule(cx: &Context<'_>) -> (Schedule, Option<String>) {
    match cx.config() {
        Ok(config) => (Schedule::of(&config), config.problems().next().map(ToString::to_string)),
        Err(unavailable) => (Schedule::of(&Resolved::defaults()), Some(unavailable.to_string())),
    }
}

pub fn ledger_key(cx: &Context<'_>) -> String {
    store_key(cx.store).display().to_string()
}

pub fn run(args: &NotifyArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let (schedule, why) = schedule(cx);
    let key = ledger_key(cx);
    let now = cx.clock.now();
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
