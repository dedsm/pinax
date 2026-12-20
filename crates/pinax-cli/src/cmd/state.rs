//! What `day` and `health` read (brain.py 8617–8664 `_state`'s reads, 6929–6992 `_collect`, 8521–8616): the store, or
//! the fact that there is none, or that it is locked; then its configuration (its defaults when it is invalid or cannot
//! be read, and why), its pages with frontmatter and their milestones (a page that cannot be read is named, one still
//! ciphertext left to the encryption token), the activity clock (within this machine's `activity.budget_seconds` when
//! the reader is bounded), dstask's open tasks and the pages' mentions of them, git, the crypt state, and the store's
//! upkeep the store tokens come from: the encryption findings, the stamp, the hooks, the inbox, log.md, the digests,
//! the links, mocs/now.md and the remote (fetched first when the reader asks). Both commands compute the one briefing
//! from it, so they cannot disagree.

use std::collections::BTreeSet;
use std::time::Duration;

use pinax_activity::clock::{Dating, Sources, read};
use pinax_attention::briefing::{Briefing, Git, Reading, briefing, empty, locked};
use pinax_attention::hygiene::{ConfigRead, NOW_PAGE, NowPage, Upkeep};
use pinax_attention::item::DatedSource;
use pinax_attention::review::{ReviewReads, ReviewView, review};
use pinax_attention::token::TokenSource;
use pinax_capture::log;
use pinax_capture::rotate::due;
use pinax_commits::hooks::problems;
use pinax_commits::remote::state as remote_state;
use pinax_config::resolved::Resolved;
use pinax_config::switches::ContextSwitch;
use pinax_encryption::fixed::{moved, still_ciphertext};
use pinax_encryption::ports::Checkout;
use pinax_encryption::state::CryptState;
use pinax_fs::store::{has_store, store_key};
use pinax_gate::crypt_rules::attribute_sources;
use pinax_gate::ports::StagedTree;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::ReadError;
use pinax_lifecycle::version::{CLI_VERSION, StoreVersion, store_version};
use pinax_links::blanking::texts;
use pinax_links::generated::{Entry, INDEX};
use pinax_links::lint::lint;
use pinax_meetings::items::Meetings;
use pinax_meetings::prepare::Reviews;
use pinax_pages::discover;
use pinax_pages::milestones::scan;
use pinax_pages::page::Page;
use pinax_pages::query::Listed;
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::PERSONAL_FILE;
use pinax_pages::validate::{Store, digests, named_date};
use pinax_promises::context;
use pinax_promises::read::{Settings, read as read_tasks};
use pinax_views::day::{DayConfig, DayStore};

use super::Context;

/// What a reader asks of the read.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ask {
    /// `--no-dstask`: dstask never runs.
    pub no_dstask: bool,
    /// Fetch from the remote first, within this bound.
    pub fetch: Option<Duration>,
    /// `--stale N`: N over every page's quiet threshold.
    pub stale: Option<i64>,
    /// Read the activity clock with no time budget (`health --notify`).
    pub unbounded: bool,
    /// `review`: its view too, with this many log entries.
    pub review: Option<usize>,
}

/// The briefing, and what the documents say of the store beside it.
pub struct Briefed {
    pub briefing: Briefing,
    /// The store, as the day's document names it; none when there is no store.
    pub store: Option<DayStore>,
    pub config: DayConfig,
    /// `due.window_days`, which the day's text counts within.
    pub window: i64,
    /// Whether the store is locked: nothing of it was read.
    pub locked: bool,
    /// PERSONAL.md's text, when it can be read.
    pub personal: Option<String>,
    /// The review's view, when the reader asked for it.
    pub review: Option<ReviewView>,
    /// The configuration's problems, each its message; or why it could not be read at all.
    pub config_read: ConfigRead,
}

/// The store's repository, as the briefing reads it.
pub(super) fn git(cx: &Context<'_>) -> Git {
    match cx.repo.checkout() {
        Checkout::Repository { .. } => Git::Repository,
        Checkout::NotARepository => Git::NotARepository,
        Checkout::GitDoesNotRun { detail, .. } => Git::Failed(detail),
        Checkout::NoGitDir => Git::Failed("git cannot say where the repository is".to_owned()),
    }
}

/// Reads the store for `ask` and computes its briefing.
pub fn briefed(cx: &Context<'_>, ask: Ask) -> Briefed {
    let path = cx.store.display().to_string();
    if !has_store(cx.store) {
        let config = DayConfig { ok: Some(true), errors: Vec::new() };
        return Briefed {
            briefing: empty(),
            store: None,
            config,
            window: 14,
            locked: false,
            personal: None,
            review: None,
            config_read: ConfigRead::Ok,
        };
    }
    let crypt = cx.crypt_state();
    let git = git(cx);
    if matches!(crypt, CryptState::Locked(_)) {
        return Briefed {
            briefing: locked(&crypt, &git),
            store: Some(DayStore { path, version: None, cli_version: CLI_VERSION }),
            config: DayConfig { ok: None, errors: Vec::new() },
            window: 14,
            locked: true,
            personal: None,
            review: None,
            config_read: ConfigRead::Ok,
        };
    }
    let (config, read_as, errors) = match cx.config() {
        Ok(config) => {
            let errors: Vec<String> = config.problems().map(ToString::to_string).collect();
            let read_as = if errors.is_empty() {
                ConfigRead::Ok
            } else {
                ConfigRead::Invalid { count: errors.len(), in_store: !config.errors().is_empty() }
            };
            (config, read_as, errors)
        }
        Err(unavailable) => {
            let why = unavailable.to_string();
            (Resolved::defaults(), ConfigRead::Unavailable(why.clone()), vec![why])
        }
    };
    if ask.review.is_some() && matches!(read_as, ConfigRead::Unavailable(_)) {
        // the review stops on a configuration it cannot read, before it reads anything else (brain's
        // `_config_or_defaults`)
        return Briefed {
            briefing: empty(),
            store: None,
            config: DayConfig { ok: Some(false), errors },
            window: 14,
            locked: false,
            personal: None,
            review: None,
            config_read: read_as,
        };
    }
    let listed = cx.universe.files();
    let Paged { pages, bodies, lines, unreadable } = paged(cx, &listed);
    let dating: Vec<Dating<'_>> = pages.iter().map(|l| (&l.path, Some(&l.page))).collect();
    let budget = config.value("activity.budget_seconds").as_int().and_then(|s| u64::try_from(s).ok()).unwrap_or(0);
    let budget = (budget > 0 && !ask.unbounded).then(|| Duration::from_secs(budget));
    let activity = read(&Sources { history: cx.git, cache: cx.git, clock: cx.clock, budget }, &dating);
    let tasks = read_tasks(Settings::of(&config), ask.no_dstask, cx.tasks);
    let nodes: Vec<(RelPath, Page)> = pages.iter().map(|l| (l.path.clone(), l.page.clone())).collect();
    let mentions = if tasks.tasks().is_empty() {
        Vec::new()
    } else {
        context::mentions(nodes.iter().zip(bodies.iter().map(String::as_str)))
    };
    let upkeep = upkeep(
        cx,
        UpkeepOf { crypt: &crypt, git: &git, config: read_as.clone(), listed, nodes: &nodes, unreadable, ask },
    );
    // The meetings and reviews context, when it runs: its sensitive pages, and its meetings in the day and health.
    let meetings_on = pinax_meetings::sensitive::switched_on(config.switch(ContextSwitch::Meetings)).is_ok();
    let sensitive: BTreeSet<RelPath> =
        if meetings_on { pinax_meetings::sensitive::set(&nodes).into_keys().collect() } else { BTreeSet::new() };
    let index = RefIndex::of(&nodes);
    let meetings = Meetings::new(&nodes, &index, &config, &sensitive, cx.clock.today());
    let reviews = Reviews::new(&nodes, &index, &config, &sensitive, cx.clock.today());
    let dated: Vec<&dyn DatedSource> = if meetings_on { vec![&meetings, &reviews] } else { Vec::new() };
    let token_sources: Vec<&dyn TokenSource> = if meetings_on { vec![&meetings, &reviews] } else { Vec::new() };
    let reading = Reading {
        today: cx.clock.today(),
        sensitive: &sensitive,
        dated: &dated,
        token_sources: &token_sources,
        pages: &pages,
        activity: &activity,
        config: &config,
        tasks: &tasks,
        mentions: &mentions,
        git,
        crypt: &crypt,
        upkeep: &upkeep,
        stale: ask.stale,
    };
    let version = match store_version(cx.files) {
        StoreVersion::Stamped(stamp) => stamp.to_i64(),
        StoreVersion::Unstamped | StoreVersion::Locked => None,
    };
    let briefing = briefing(&reading);
    let review = ask.review.map(|log| {
        let index = cx.files.read_text(&INDEX).ok();
        review(&reading, &briefing, &ReviewReads { index: index.as_deref(), lines: &lines, log })
    });
    Briefed {
        briefing,
        store: Some(DayStore { path, version, cli_version: CLI_VERSION }),
        config: DayConfig { ok: Some(errors.is_empty()), errors },
        window: config.value("due.window_days").as_int().unwrap_or(14),
        locked: false,
        personal: cx.files.read_text(&PERSONAL_FILE).ok(),
        review,
        config_read: read_as,
    }
}

/// The store's pages with frontmatter, each with its body's milestones; their bodies with the generated regions
/// blanked, where the tasks' mentions are read; their lines; and the pages that cannot be read.
pub struct Paged {
    pub pages: Vec<Listed>,
    pub bodies: Vec<String>,
    pub lines: Vec<usize>,
    pub unreadable: Vec<RelPath>,
}

/// Reads the pages among `listed`: a page that cannot be read is named, one still ciphertext left to the encryption
/// token.
pub fn paged(cx: &Context<'_>, listed: &[RelPath]) -> Paged {
    let mut out = Paged { pages: Vec::new(), bodies: Vec::new(), lines: Vec::new(), unreadable: Vec::new() };
    for path in discover::pages(listed) {
        let text = match cx.files.read_text(&path) {
            Ok(text) => text,
            Err(ReadError::Locked | ReadError::Missing) => continue,
            Err(ReadError::NotText | ReadError::Unreadable(_)) => {
                out.unreadable.push(path);
                continue;
            }
        };
        let lines = text.lines().count();
        let entry = Entry::new(path, text);
        let blanked = texts(entry.body());
        let milestones = scan(&blanked);
        if let Some(page) = entry.page {
            out.pages.push(Listed { page, path: entry.path, milestones });
            out.bodies.push(blanked.blanked().to_owned());
            out.lines.push(lines);
        }
    }
    out
}

/// What the upkeep is read beside.
struct UpkeepOf<'a> {
    crypt: &'a CryptState,
    git: &'a Git,
    config: ConfigRead,
    listed: Vec<RelPath>,
    nodes: &'a [(RelPath, Page)],
    unreadable: Vec<RelPath>,
    ask: Ask,
}

/// The store's upkeep: what the store tokens come from.
fn upkeep(cx: &Context<'_>, of: UpkeepOf<'_>) -> Upkeep {
    let files = cx.files;
    let version = match store_version(files) {
        StoreVersion::Stamped(stamp) => stamp.to_i64(),
        StoreVersion::Unstamped | StoreVersion::Locked => None,
    };
    // An unlocked store's encryption findings: the attribute sources G5 refuses, the fixed files moved, the files
    // still ciphertext.
    let unlocked = *of.crypt == CryptState::Unlocked;
    let attribute_sources = if unlocked {
        attribute_sources(&StagedTree::attribute_sources(cx.git), cx.attr_source_set)
            .into_iter()
            .map(|f| f.message)
            .collect()
    } else {
        Vec::new()
    };
    let fixed_moved = if unlocked { moved(files) } else { Vec::new() };
    let ciphertext = if unlocked { still_ciphertext(&of.listed, files) } else { Vec::new() };
    let repository = *of.git == Git::Repository;
    let log = files.read_text(&log::path()).ok();
    let found = digests(of.nodes.iter().map(|(p, page)| (p, page)), Store { files, listed: &of.listed });
    let undigested = found
        .undigested
        .into_iter()
        .filter_map(|p| {
            let size = u64::try_from(files.read_bytes(&p).ok()?.len()).unwrap_or(u64::MAX);
            let named = named_date(&p);
            Some((p, size, named))
        })
        .collect();
    let broken_links = lint(&of.listed, files).map(|report| report.errors.len()).unwrap_or(0);
    let now = files.read_text(&NOW_PAGE).ok().map(|text| {
        let entry = Entry::new(NOW_PAGE, text);
        let updated = entry.page.as_ref().and_then(|p| p.text("updated")).and_then(|d| d.parse().ok());
        NowPage { body: entry.body().to_owned(), updated }
    });
    let remote = if repository { remote_state(cx.git, cx.clock, of.ask.fetch) } else { None };
    let resolved = store_key(cx.store);
    let resolved = resolved.to_string_lossy();
    Upkeep {
        version,
        attribute_sources,
        fixed_moved,
        ciphertext,
        hooks_missing: repository && !problems(cx.git).is_empty(),
        config: of.config,
        log_to_rotate: log.as_deref().and_then(due),
        log,
        undigested,
        drifted: found.drifted,
        unreadable: of.unreadable,
        broken_links,
        now,
        remote,
        store_arg: shlex::try_quote(&resolved).map_or_else(|_| resolved.to_string(), |q| q.into_owned()),
        files: of.listed,
    }
}
