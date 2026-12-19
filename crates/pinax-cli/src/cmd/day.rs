//! `pinax day [--json] [--full] [--no-dstask]` (brain.py's `cmd_day`, 10100–10113): the workload briefing, as text or
//! as pinax.day/1. The briefing is the Attention context's, its document and its text the Views context's; here the
//! store is read for them: its configuration (the defaults when it is invalid or cannot be read, and why), its pages
//! with frontmatter and their milestones (a page that cannot be read is passed over), the activity clock within this
//! machine's time budget (`activity.budget_seconds`, 0: none), dstask's open tasks and the pages' mentions of them
//! (each page's body, its generated regions blanked), git and the crypt state. It never writes and never fetches.

use std::io::{self, Write};
use std::time::Duration;

use pinax_activity::clock::{Dating, Sources, read};
use pinax_attention::briefing::{Git, Reading, briefing};
use pinax_config::resolved::{self, Resolved};
use pinax_config::validate::BuiltinFields;
use pinax_encryption::ports::Checkout;
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::version::{CLI_VERSION, StoreVersion, store_version};
use pinax_links::blanking::texts;
use pinax_links::generated::Entry;
use pinax_pages::discover;
use pinax_pages::fields;
use pinax_pages::milestones::scan;
use pinax_pages::page::Page;
use pinax_pages::query::Listed;
use pinax_promises::context;
use pinax_promises::read::{Settings, read as read_tasks};
use pinax_views::day::{DayConfig, DayDoc, DayStore};
use pinax_views::day_text::text;
use pinax_views::head::Made;

use super::{Context, json};
use crate::args::DayArgs;

/// Runs `day` with `args`: the text, or the document with `--json`; exit 0.
pub fn run(args: &DayArgs, cx: &Context<'_>, out: &mut dyn Write) -> io::Result<u8> {
    let builtin: Vec<&str> = fields::names().collect();
    let (config, ok, errors) = match resolved::load(cx.files, cx.machine, cx.store, BuiltinFields(&builtin)) {
        Ok(config) => {
            let errors: Vec<String> = config.problems().map(ToString::to_string).collect();
            (config, errors.is_empty(), errors)
        }
        Err(unavailable) => (Resolved::defaults(), false, vec![unavailable.to_string()]),
    };
    // Each page with its body, its generated regions blanked, where its tasks' mentions are read.
    let (pages, bodies): (Vec<Listed>, Vec<String>) = discover::pages(&cx.universe.files())
        .into_iter()
        .filter_map(|path| cx.files.read_text(&path).ok().map(|t| Entry::new(path, t)))
        .filter_map(|entry| {
            let texts = texts(entry.body());
            let milestones = scan(&texts);
            Some((Listed { page: entry.page?, path: entry.path, milestones }, texts.blanked().to_owned()))
        })
        .unzip();
    let dating: Vec<Dating<'_>> = pages.iter().map(|l| (&l.path, Some(&l.page))).collect();
    let budget = config.value("activity.budget_seconds").as_int().and_then(|s| u64::try_from(s).ok()).unwrap_or(0);
    let budget = (budget > 0).then(|| Duration::from_secs(budget));
    let activity = read(&Sources { history: cx.git, cache: cx.git, clock: cx.clock, budget }, &dating);
    let tasks = read_tasks(Settings::of(&config), args.no_dstask, cx.tasks);
    let nodes: Vec<(RelPath, Page)> = pages.iter().map(|l| (l.path.clone(), l.page.clone())).collect();
    let mentions = if tasks.tasks().is_empty() {
        Vec::new()
    } else {
        context::mentions(nodes.iter().zip(bodies.iter().map(String::as_str)))
    };
    let git = match cx.repo.checkout() {
        Checkout::Repository { .. } => Git::Repository,
        Checkout::NotARepository => Git::NotARepository,
        Checkout::GitDoesNotRun { detail, .. } => Git::Failed(detail),
        Checkout::NoGitDir => Git::Failed("git cannot say where the repository is".to_owned()),
    };
    let crypt = cx.crypt_state();
    let today = cx.clock.today();
    let reading = Reading {
        today,
        pages: &pages,
        activity: &activity,
        config: &config,
        tasks: &tasks,
        mentions: &mentions,
        git,
        crypt: &crypt,
    };
    let briefing = briefing(&reading);
    let version = match store_version(cx.files) {
        StoreVersion::Stamped(stamp) => stamp.to_i64(),
        StoreVersion::Unstamped | StoreVersion::Locked => None,
    };
    let store = DayStore { path: cx.store.display().to_string(), version, cli_version: CLI_VERSION };
    let now = cx.clock.now();
    let doc = DayDoc::new(
        Made::at(now, cx.clock.utc_offset(now)),
        Some(store),
        DayConfig { ok: Some(ok), errors },
        &briefing,
    );
    if args.json {
        writeln!(out, "{}", json::dumps(&doc))?;
    } else {
        let window = config.value("due.window_days").as_int().unwrap_or(14);
        out.write_all(text(&doc, args.full, window).as_bytes())?;
    }
    Ok(0)
}
