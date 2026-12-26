use std::io::Write;

use clap::ArgGroup;
use clap::builder::{PossibleValuesParser, TypedValueParser};
use pinax_attention::health::{hook_text, of_class, pointer, status, store_lines};
use pinax_attention::notify::{Repeat, notification};
use pinax_attention::ports::LedgerError;
use pinax_attention::session::Vitals;
use pinax_attention::token::{Class, Token};
use pinax_fs::store::store_key;
use pinax_views::head::Made;
use pinax_views::health::HealthDoc;

use super::notify::{ledger_key, schedule};
use super::state::{Ask, Briefed, briefed};
use super::{Context, Ran, json};

#[derive(Debug, clap::Args)]
#[command(group = ArgGroup::new("out_mode").multiple(false))]
pub struct HealthArgs {
    /// Gone-quiet threshold for every page, overriding pinax.toml and the pages' own `quiet_days` (default: each
    /// page's own).
    #[arg(long, value_name = "DAYS")]
    pub stale: Option<i64>,
    /// Skip the remote ahead/behind check's fetch.
    #[arg(long)]
    pub no_fetch: bool,
    /// The pinax.health/2 document.
    #[arg(long)]
    pub json: bool,
    /// Only tokens of this class.
    #[arg(long, value_parser = token_class())]
    pub class: Option<Class>,
    /// The SessionStart text: store lines, one Workload line, the PERSONAL.md pointer.
    #[arg(long, group = "out_mode")]
    pub hook: bool,
    /// Every token, workload first, for a notification (with notify.repeat = change: only when a token or a count
    /// changed, new ones marked `new:`).
    #[arg(long, group = "out_mode")]
    pub notify: bool,
}

fn token_class() -> impl TypedValueParser<Value = Class> {
    PossibleValuesParser::new(Class::all().iter().map(|c| c.name()))
        .map(|name| Class::all().iter().copied().find(|c| c.name() == name).expect("a name the classes list"))
}

pub fn run(args: &HealthArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let fetch = (!args.no_fetch).then_some(cx.fetch_timeout);
    let read = briefed(
        cx,
        Ask { no_tasks: false, no_remote: false, fetch, stale: args.stale, unbounded: args.notify, review: None },
    );
    let now = cx.clock.now();
    let made = Made::at(now, cx.clock.utc_offset(now));
    if read.store.is_none() {
        if args.json {
            writeln!(out, "{}", json::dumps(&HealthDoc::new(made, &[], &read.briefing.sources, String::new())))?;
        }
        return Ok(0);
    }
    let class = args.class;
    let tokens = of_class(&read.briefing.tokens, class);
    let pointer = if class.is_none() { pointed(cx, &read) } else { None };
    let hook = hook_text(&tokens, pointer.as_deref());
    let text = if args.json {
        json::dumps(&HealthDoc::new(made, &tokens, &read.briefing.sources, hook))
    } else if args.notify {
        return match sent(cx, &read, &tokens) {
            Ok(lines) if lines.is_empty() => Ok(0),
            Ok(lines) => {
                writeln!(out, "{}", lines.join("\n"))?;
                Ok(1)
            }
            Err(e) => {
                writeln!(err, "{}", broken(&e))?;
                Ok(2)
            }
        };
    } else if args.hook {
        hooked(cx, hook)
    } else {
        hook_text(&tokens, None)
    };
    if !text.is_empty() {
        writeln!(out, "{text}")?;
    }
    Ok(status(&tokens))
}

pub fn vitals(cx: &Context<'_>) -> Vitals {
    let fetch = Some(cx.fetch_timeout);
    let read =
        briefed(cx, Ask { no_tasks: false, no_remote: false, fetch, stale: None, unbounded: false, review: None });
    if read.store.is_none() {
        return Vitals::default();
    }
    let tokens = &read.briefing.tokens;
    let text = hooked(cx, hook_text(tokens, pointed(cx, &read).as_deref()));
    Vitals { text, news: hook_text(tokens, None) }
}

fn sent(cx: &Context<'_>, read: &Briefed, tokens: &[Token]) -> Result<Vec<String>, LedgerError> {
    let repeat = if read.locked { Repeat::Change } else { schedule(cx).0.repeat };
    notification(cx.ledger, &ledger_key(cx), tokens, repeat)
}

pub fn broken(why: &LedgerError) -> String {
    format!("pinax health: internal error: {why}")
}

pub fn news(cx: &Context<'_>) -> Result<Vec<String>, LedgerError> {
    let fetch = Some(cx.fetch_timeout);
    let read =
        briefed(cx, Ask { no_tasks: false, no_remote: false, fetch, stale: None, unbounded: true, review: None });
    if read.store.is_none() { Ok(Vec::new()) } else { sent(cx, &read, &read.briefing.tokens) }
}

fn pointed(cx: &Context<'_>, read: &Briefed) -> Option<String> {
    if read.locked { None } else { pointer(cx.store, read.personal.as_deref()) }
}

fn hooked(cx: &Context<'_>, hook: String) -> String {
    let mut lines = store_lines(cx.default_store, &store_key(cx.store));
    lines.extend((!hook.is_empty()).then_some(hook));
    lines.join("\n")
}
