use std::io::Write;

use pinax_attention::hygiene::ConfigRead;
use pinax_attention::review::window;
use pinax_kernel::store::log_path;
use pinax_views::review::{ReviewDoc, WindowDoc, text, window_text};

use super::state::{Ask, briefed, paged};
use super::{Context, Ran, Stop, json};

#[derive(Debug, clap::Args)]
pub struct ReviewArgs {
    /// Window mode: what moved in the last DAYS (at most a century).
    #[arg(long, value_name = "DAYS", value_parser = clap::value_parser!(i64).range(0..=36_500))]
    pub since: Option<i64>,
    /// Gone-quiet threshold for every page, overriding pinax.toml and the pages' own `quiet_days` (default: each
    /// page's own).
    #[arg(long, value_name = "DAYS")]
    pub stale: Option<i64>,
    /// How many log entries to show.
    #[arg(long, value_name = "N", default_value_t = 5)]
    pub log: usize,
    #[arg(long)]
    pub json: bool,
}

impl ReviewArgs {
    pub fn never_asks(&self) -> bool {
        self.json
    }
}

pub fn run(args: &ReviewArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    if let Some(days) = args.since {
        let today = cx.clock.today();
        let pages = paged(cx, &cx.universe.files()).pages;
        let log = cx.files.read_text(&log_path()).ok();
        let cut = window(today, days, &pages, log.as_deref()).expect("--since is at most a century");
        if args.json {
            writeln!(out, "{}", json::dumps(&WindowDoc::new(&cut)))?;
        } else {
            out.write_all(window_text(&cut).as_bytes())?;
        }
        return Ok(0);
    }
    let read = briefed(cx, Ask { stale: args.stale, unbounded: true, review: Some(args.log), ..Ask::default() });
    match &read.config_read {
        ConfigRead::Unavailable(why) => return Err(Stop::Failed(why.clone())),
        ConfigRead::Invalid { .. } => {
            for problem in &read.config.errors {
                writeln!(err, "warning: {problem} — that file is ignored (see `pinax config --check`)")?;
            }
        }
        ConfigRead::Ok => {}
    }
    let Some(view) = read.review else {
        return Ok(0);
    };
    if args.json {
        writeln!(out, "{}", json::dumps(&ReviewDoc::new(&view)))?;
    } else {
        out.write_all(text(&view).as_bytes())?;
    }
    Ok(0)
}
