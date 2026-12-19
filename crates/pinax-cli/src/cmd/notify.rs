//! `pinax notify --claim|--status` (brain.py 9832–9902): the store's schedule from the configuration in force (the
//! layered one `config` shows and `health --notify` reads, so the claim, the status and the repeat policy never
//! disagree; a configuration that cannot be read gives the built-in schedule, and the claim is made either way),
//! against this machine's notify ledger. Exit 0 when a slot is due and claimed, 3 when none is (or notifications are
//! disabled), 1 on an error, which names the ledger.

use std::io::Write;

use pinax_attention::notify::{Schedule, claim, status_lines};
use pinax_config::resolved::Resolved;
use pinax_fs::store::store_key;

use super::{Context, Ran};
use crate::args::NotifyArgs;

/// The store's schedule, and the configuration's first problem (or why it cannot be read), if any.
pub fn schedule(cx: &Context<'_>) -> (Schedule, Option<String>) {
    match cx.config() {
        Ok(config) => (Schedule::of(&config), config.problems().next().map(ToString::to_string)),
        Err(unavailable) => (Schedule::of(&Resolved::defaults()), Some(unavailable.to_string())),
    }
}

/// The store's key in the ledger: its real path.
pub fn ledger_key(cx: &Context<'_>) -> String {
    store_key(cx.store).display().to_string()
}

/// Runs `notify` with `args`: what it prints, and its exit status.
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
