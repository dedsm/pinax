//! `pinax health [--stale N] [--no-fetch] [--json] [--class store|workload] [--hook|--notify]` (brain.py 9654–9711,
//! `cmd_health`): the store's vitals and the workload's tokens, from the briefing `day` computes, after a fetch from
//! the remote bounded by PINAX_FETCH_TIMEOUT unless `--no-fetch`. Silent and exit 0 when there is nothing to say, exit
//! 1 when a token is raised; a machine with no store is never nagged. The activity clock is read within this
//! machine's time budget, except under `--notify`, which reads it with none (brain.py 9670), and sends what the
//! store's `notify.repeat` lets it, remembering it in the notify ledger (brain.py 9690–9696).

use std::io::{self, Write};

use pinax_attention::health::{hook_text, of_class, pointer, status, store_lines};
use pinax_attention::notify::{Repeat, notification};
use pinax_fs::store::store_key;
use pinax_views::head::Made;
use pinax_views::health::HealthDoc;

use super::notify::{ledger_key, schedule};
use super::state::{Ask, briefed};
use super::{Context, json};
use crate::args::HealthArgs;

/// Runs `health` with `args`: what it prints, and its exit status.
pub fn run(args: &HealthArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let fetch = (!args.no_fetch).then_some(cx.fetch_timeout);
    let read = briefed(cx, Ask { no_dstask: false, fetch, stale: args.stale, unbounded: args.notify, review: None });
    let now = cx.clock.now();
    let made = Made::at(now, cx.clock.utc_offset(now));
    if read.store.is_none() {
        // no store on this machine: never nag, never fail
        if args.json {
            writeln!(out, "{}", json::dumps(&HealthDoc::new(made, &[], &read.briefing.sources, String::new())))?;
        }
        return Ok(0);
    }
    let class = args.class;
    let tokens = of_class(&read.briefing.tokens, class);
    let pointer = if class.is_none() && !read.locked { pointer(cx.store, read.personal.as_deref()) } else { None };
    let hook = hook_text(&tokens, pointer.as_deref());
    let text = if args.json {
        json::dumps(&HealthDoc::new(made, &tokens, &read.briefing.sources, hook))
    } else if args.notify {
        // a locked store's configuration is ciphertext, so its repeat policy is unknown: "store locked" is sent once
        // per change
        let repeat = if read.locked { Repeat::Change } else { schedule(cx).0.repeat };
        return match notification(cx.ledger, &ledger_key(cx), &tokens, repeat) {
            Ok(lines) if lines.is_empty() => Ok(0),
            Ok(lines) => {
                writeln!(out, "{}", lines.join("\n"))?;
                Ok(1)
            }
            Err(e) => {
                writeln!(err, "pinax health: internal error: {e}")?;
                Ok(2)
            }
        };
    } else if args.hook {
        let mut lines = store_lines(cx.default_store, &store_key(cx.store));
        lines.extend((!hook.is_empty()).then_some(hook));
        lines.join("\n")
    } else {
        hook_text(&tokens, None)
    };
    if !text.is_empty() {
        writeln!(out, "{text}")?;
    }
    Ok(status(&tokens))
}
