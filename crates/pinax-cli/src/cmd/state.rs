//! What `day` and `health` read (brain.py 8617–8664 `_state`'s reads, 6929–6992 `_collect`, 8521–8616): the store, or
//! the fact that there is none, or that it is locked; then its configuration (its defaults when it is invalid or cannot
//! be read, and why), its pages with frontmatter and their milestones (a page that cannot be read is named, one still
//! ciphertext left to the encryption token), the activity clock (within this machine's `activity.budget_seconds` when
//! the reader is bounded), dstask's open tasks and the pages' mentions of them, git, the crypt state, and the store's
//! upkeep the store tokens come from: the encryption findings, the stamp, the hooks, the inbox, log.md, the digests,
//! the links, mocs/now.md and the remote (fetched first when the reader asks). Both commands compute the one briefing
//! from it, so they cannot disagree.

use std::time::Duration;

use pinax_activity::clock::{Dating, Sources, read};
use pinax_attention::briefing::{Briefing, Git, Reading, briefing, empty, locked};
use pinax_attention::hygiene::{ConfigRead, NowPage, Upkeep};
use pinax_capture::log;
use pinax_capture::rotate::due;
use pinax_commits::hooks::problems;
use pinax_commits::remote::state as remote_state;
use pinax_config::resolved::{self, Resolved};
use pinax_config::validate::BuiltinFields;
use pinax_encryption::fixed::{FIXED_FILES, current, is_plaintext_path};
use pinax_encryption::ports::Checkout;
use pinax_encryption::state::CryptState;
use pinax_fs::store::{has_store, store_key};
use pinax_gate::crypt_rules::attribute_sources;
use pinax_gate::ports::StagedTree;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{CRYPT_HEADER, ReadError};
use pinax_lifecycle::version::{CLI_VERSION, StoreVersion, store_version};
use pinax_links::blanking::texts;
use pinax_links::generated::Entry;
use pinax_links::lint::lint;
use pinax_pages::discover;
use pinax_pages::fields;
use pinax_pages::milestones::scan;
use pinax_pages::page::Page;
use pinax_pages::query::Listed;
use pinax_pages::schema::PERSONAL_FILE;
use pinax_pages::validate::{Store, digests};
use pinax_promises::context;
use pinax_promises::read::{Settings, read as read_tasks};
use pinax_views::day::{DayConfig, DayStore};

use super::Context;

/// The `now` page.
const NOW_PAGE: RelPath = RelPath::from_static("mocs/now.md");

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
}

/// The store's repository, as the briefing reads it.
fn git(cx: &Context<'_>) -> Git {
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
        return Briefed { briefing: empty(), store: None, config, window: 14, locked: false, personal: None };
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
        };
    }
    let builtin: Vec<&str> = fields::names().collect();
    let (config, read_as, errors) = match resolved::load(cx.files, cx.machine, cx.store, BuiltinFields(&builtin)) {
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
    let listed = cx.universe.files();
    // Each page with its body, its generated regions blanked, where its tasks' mentions are read; a page that cannot
    // be read is named, one still ciphertext left to the encryption token.
    let mut unreadable = Vec::new();
    let mut pages: Vec<Listed> = Vec::new();
    let mut bodies: Vec<String> = Vec::new();
    for path in discover::pages(&listed) {
        let text = match cx.files.read_text(&path) {
            Ok(text) => text,
            Err(ReadError::Locked | ReadError::Missing) => continue,
            Err(ReadError::NotText | ReadError::Unreadable(_)) => {
                unreadable.push(path);
                continue;
            }
        };
        let entry = Entry::new(path, text);
        let blanked = texts(entry.body());
        let milestones = scan(&blanked);
        if let Some(page) = entry.page {
            pages.push(Listed { page, path: entry.path, milestones });
            bodies.push(blanked.blanked().to_owned());
        }
    }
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
    let upkeep =
        upkeep(cx, UpkeepOf { crypt: &crypt, git: &git, config: read_as, listed, nodes: &nodes, unreadable, ask });
    let reading = Reading {
        today: cx.clock.today(),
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
    Briefed {
        briefing: briefing(&reading),
        store: Some(DayStore { path, version, cli_version: CLI_VERSION }),
        config: DayConfig { ok: Some(errors.is_empty()), errors },
        window: config.value("due.window_days").as_int().unwrap_or(14),
        locked: false,
        personal: cx.files.read_text(&PERSONAL_FILE).ok(),
    }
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
    let encryption = if *of.crypt == CryptState::Unlocked { encryption(cx, &of.listed) } else { Vec::new() };
    let repository = *of.git == Git::Repository;
    let log = files.read_text(&log::path()).ok();
    let found = digests(of.nodes.iter().map(|(p, page)| (p, page)), Store { files, listed: &of.listed });
    let undigested = found
        .undigested
        .into_iter()
        .filter_map(|p| files.read_bytes(&p).ok().map(|b| (p, u64::try_from(b.len()).unwrap_or(u64::MAX))))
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
        encryption,
        hooks_missing: repository && !problems(cx.git).is_empty(),
        config: of.config,
        log_to_rotate: log.as_deref().and_then(due),
        log,
        undigested,
        drifted: found.drifted.len(),
        unreadable: of.unreadable,
        broken_links,
        now,
        remote,
        store_arg: shlex::try_quote(&resolved).map_or_else(|_| resolved.to_string(), |q| q.into_owned()),
        files: of.listed,
    }
}

/// An unlocked store's encryption findings, each its detail and remedy (brain's `_encryption_findings`): an attribute
/// source the gate refuses (G5), a fixed file that is not the bytes Pinax writes, working files still ciphertext.
fn encryption(cx: &Context<'_>, listed: &[RelPath]) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> =
        attribute_sources(&StagedTree::attribute_sources(cx.git), cx.attr_source_set)
            .into_iter()
            .map(|f| (f.message, "remove the source (pinax check names it)".to_owned()))
            .collect();
    for path in &FIXED_FILES {
        let want = current(path).unwrap_or_default();
        if cx.files.read_bytes(path).ok().as_deref() != Some(want.as_bytes()) {
            found.push((format!("{path} is not the fixed bytes pinax writes"), "run `pinax sync`".to_owned()));
        }
    }
    let cipher: Vec<&RelPath> = listed
        .iter()
        .filter(|p| !is_plaintext_path(p))
        .filter(|p| cx.files.read_prefix(p, CRYPT_HEADER.len()).is_ok_and(|bytes| bytes == CRYPT_HEADER))
        .collect();
    if !cipher.is_empty() {
        let named: Vec<&str> = cipher.iter().take(3).map(|p| p.as_str()).collect();
        let detail = format!("{} working file(s) still ciphertext: {}", cipher.len(), named.join(", "));
        found.push((detail, "run `pinax encrypt --unlock`".to_owned()));
    }
    found
}
