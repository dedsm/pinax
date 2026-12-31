use std::collections::BTreeSet;
use std::time::Duration;

use pinax_activity::clock::{Activity, Dating, Sources, read};
use pinax_attention::briefing::{Briefing, Git, Reading, briefing, empty, locked};
use pinax_attention::hygiene::{ConfigRead, NOW_PAGE, NowPage, Upkeep};
use pinax_attention::item::DatedSource;
use pinax_attention::review::{ReviewReads, ReviewView, review};
use pinax_attention::token::TokenSource;
use pinax_capture::rotate::due;
use pinax_commits::hooks::problems;
use pinax_commits::remote::state as remote_state;
use pinax_config::resolved::Resolved;
use pinax_config::switches::ContextSwitch;
use pinax_encryption::fixed::{moved, still_ciphertext};
use pinax_encryption::ports::{Checkout, NoGit};
use pinax_encryption::state::CryptState;
use pinax_fs::store::{has_store, store_key};
use pinax_gate::crypt_rules::attribute_sources;
use pinax_gate::ports::StagedTree;
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, log_path};
use pinax_lifecycle::manual::untouched_personal;
use pinax_lifecycle::notes::untold;
use pinax_lifecycle::version::{CLI_VERSION, StoreVersion, store_version};
use pinax_links::blanking::{characters, texts};
use pinax_links::generated::{Entry, INDEX};
use pinax_links::graph::histories;
use pinax_links::lint::lint;
use pinax_meetings::items::Meetings;
use pinax_meetings::prepare::Reviews;
use pinax_pages::discover;
use pinax_pages::milestones::scan;
use pinax_pages::page::Page;
use pinax_pages::query::Listed;
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::PERSONAL_FILE;
use pinax_pages::validate::{Digests, Store, digests, named_date};
use pinax_tasks::context;
use pinax_tasks::task::Task;
use pinax_views::day::{DayConfig, DayStore};

use super::Context;

#[derive(Clone, Copy, Debug, Default)]
pub struct Ask {
    pub no_tasks: bool,
    pub no_remote: bool,
    pub fetch: Option<Duration>,
    pub stale: Option<i64>,
    pub unbounded: bool,
    pub review: Option<usize>,
}

pub struct Briefed {
    pub briefing: Briefing,
    pub store: Option<DayStore>,
    pub pages: Vec<(RelPath, Page)>,
    pub listed: Vec<Listed>,
    pub tasks: Vec<Task>,
    pub today: Date,
    pub meetings_on: bool,
    pub resolved: Resolved,
    pub activity: Option<Activity>,
    pub config: DayConfig,
    pub window: i64,
    pub locked: bool,
    pub personal: Option<String>,
    pub review: Option<ReviewView>,
    pub config_read: ConfigRead,
}

pub(super) fn git(cx: &Context<'_>) -> Git {
    match cx.repo.checkout() {
        Checkout::Repository { .. } => Git::Repository,
        Checkout::NotARepository => Git::NotARepository,
        Checkout::GitDoesNotRun { detail, .. } | Checkout::NoGit(NoGit { detail, .. }) => Git::Failed(detail),
        Checkout::NoGitDir => Git::Failed("git cannot say where the repository is".to_owned()),
    }
}

pub fn budget(config: &Resolved) -> Option<Duration> {
    let seconds = config.value("activity.budget_seconds").as_int().and_then(|s| u64::try_from(s).ok())?;
    (seconds > 0).then(|| Duration::from_secs(seconds))
}

pub fn activity(cx: &Context<'_>, budget: Option<Duration>, dating: &[Dating<'_>]) -> Activity {
    read(&Sources { history: cx.git, cache: cx.git, clock: cx.clock, budget }, dating)
}

pub fn briefed(cx: &Context<'_>, ask: Ask) -> Briefed {
    let path = cx.store.display().to_string();
    if !has_store(cx.store) {
        let config = DayConfig { ok: Some(true), errors: Vec::new() };
        return Briefed {
            briefing: empty(),
            store: None,
            pages: Vec::new(),
            listed: Vec::new(),
            tasks: Vec::new(),
            today: cx.clock.today(),
            meetings_on: false,
            resolved: Resolved::defaults(),
            activity: None,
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
            pages: Vec::new(),
            listed: Vec::new(),
            tasks: Vec::new(),
            today: cx.clock.today(),
            meetings_on: false,
            resolved: Resolved::defaults(),
            activity: None,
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
        return Briefed {
            briefing: empty(),
            store: None,
            pages: Vec::new(),
            listed: Vec::new(),
            tasks: Vec::new(),
            today: cx.clock.today(),
            meetings_on: false,
            resolved: Resolved::defaults(),
            activity: None,
            config: DayConfig { ok: Some(false), errors },
            window: 14,
            locked: false,
            personal: None,
            review: None,
            config_read: read_as,
        };
    }
    let listed = cx.universe.files();
    let Paged { pages, bodies, unreadable } = paged(cx, &listed);
    let dating: Vec<Dating<'_>> = pages.iter().map(|l| (&l.path, Some(&l.page))).collect();
    let activity = activity(cx, if ask.unbounded { None } else { budget(&config) }, &dating);
    let tasks = cx.tasks_unless(ask.no_tasks, &config);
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
    let meetings_on =
        !cx.is_shared() && pinax_meetings::sensitive::switched_on(config.switch(ContextSwitch::Meetings)).is_ok();
    let sensitive: BTreeSet<RelPath> =
        if meetings_on { pinax_meetings::sensitive::set(&nodes).into_keys().collect() } else { BTreeSet::new() };
    let refs = RefIndex::of(&nodes);
    let today = cx.clock.today();
    let meetings = Meetings::new(&nodes, &refs, &config, &sensitive, today);
    let reviews = Reviews::new(&nodes, &refs, &config, &sensitive, today);
    let dated: Vec<&dyn DatedSource> = if meetings_on { vec![&meetings, &reviews] } else { Vec::new() };
    let token_sources: Vec<&dyn TokenSource> = if meetings_on { vec![&meetings, &reviews] } else { Vec::new() };
    let reading = Reading {
        today,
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
    let whole = cx.whole();
    let version = match store_version(whole.files) {
        StoreVersion::Stamped(stamp) => stamp.to_i64(),
        StoreVersion::Unstamped | StoreVersion::Locked => None,
    };
    let briefing = briefing(&reading);
    let review = ask.review.map(|log| {
        let index = cx.files.read_text(&INDEX).ok();
        let characters: Vec<usize> = pages.iter().map(|l| characters(l.page.body())).collect();
        let histories = histories(&nodes, &refs);
        let reads = ReviewReads { index: index.as_deref(), characters: &characters, histories: &histories, log };
        review(&reading, &briefing, &reads)
    });
    let window = config.value("due.window_days").as_int().unwrap_or(14);
    Briefed {
        briefing,
        store: Some(DayStore { path, version, cli_version: CLI_VERSION }),
        pages: nodes,
        listed: pages,
        tasks: tasks.tasks().to_vec(),
        today,
        meetings_on,
        resolved: config,
        activity: Some(activity),
        config: DayConfig { ok: Some(errors.is_empty()), errors },
        window,
        locked: false,
        personal: cx.files.read_text(&PERSONAL_FILE).ok().filter(|text| !untouched_personal(text)),
        review,
        config_read: read_as,
    }
}

pub struct Paged {
    pub pages: Vec<Listed>,
    pub bodies: Vec<String>,
    pub unreadable: Vec<RelPath>,
}

pub fn paged(cx: &Context<'_>, listed: &[RelPath]) -> Paged {
    let mut out = Paged { pages: Vec::new(), bodies: Vec::new(), unreadable: Vec::new() };
    for path in discover::pages(listed) {
        let text = match cx.files.read_text(&path) {
            Ok(text) => text,
            Err(ReadError::Locked | ReadError::Missing) => continue,
            Err(ReadError::NotText | ReadError::Unreadable(_)) => {
                out.unreadable.push(path);
                continue;
            }
        };
        let entry = Entry::new(path, text);
        let blanked = texts(entry.body());
        let milestones = scan(&blanked);
        if let Some(page) = entry.page {
            out.pages.push(Listed { page, path: entry.path, milestones });
            out.bodies.push(blanked.blanked().to_owned());
        }
    }
    out
}

struct UpkeepOf<'a> {
    crypt: &'a CryptState,
    git: &'a Git,
    config: ConfigRead,
    listed: Vec<RelPath>,
    nodes: &'a [(RelPath, Page)],
    unreadable: Vec<RelPath>,
    ask: Ask,
}

pub fn of_a_sync(cx: &Context<'_>, crypt: &CryptState) -> Upkeep {
    let whole = cx.whole();
    let version = match store_version(whole.files) {
        StoreVersion::Stamped(stamp) => stamp.to_i64(),
        StoreVersion::Unstamped | StoreVersion::Locked => None,
    };
    Upkeep {
        version,
        behind: cx.behind(),
        untold: untold(whole.files).len(),
        fixed_moved: if *crypt == CryptState::Unlocked { moved(whole.files) } else { Vec::new() },
        ..Upkeep::default()
    }
}

fn upkeep(cx: &Context<'_>, of: UpkeepOf<'_>) -> Upkeep {
    let (files, whole) = (cx.files, cx.whole());
    let of_a_sync = of_a_sync(cx, of.crypt);
    let unlocked = *of.crypt == CryptState::Unlocked;
    let attribute_sources = if unlocked {
        attribute_sources(&StagedTree::attribute_sources(cx.git), cx.attr_source_set)
            .into_iter()
            .map(|f| f.message)
            .collect()
    } else {
        Vec::new()
    };
    let ciphertext = if unlocked { still_ciphertext(&of.listed, files) } else { Vec::new() };
    let repository = *of.git == Git::Repository;
    let log = files.read_text(&log_path()).ok();
    let found = match cx.veil {
        Some(_) => Digests { undigested: Vec::new(), drifted: Vec::new() },
        None => digests(of.nodes.iter().map(|(p, page)| (p, page)), Store { files, listed: &of.listed }),
    };
    let undigested = found
        .undigested
        .into_iter()
        .filter_map(|p| {
            let size = u64::try_from(files.read_bytes(&p).ok()?.len()).unwrap_or(u64::MAX);
            let named = named_date(&p);
            Some((p, size, named))
        })
        .collect();
    let is_told = |path: &RelPath| cx.veil.is_none_or(|veil| veil.shows(path));
    let broken_links = lint(&whole.universe.files(), whole.files)
        .map(|report| report.errors.iter().filter(|error| is_told(&error.path)).count())
        .unwrap_or(0);
    let now = files.read_text(&NOW_PAGE).ok().map(|text| {
        let entry = Entry::new(NOW_PAGE, text);
        let updated = entry.page.as_ref().and_then(|p| p.text("updated")).and_then(|d| d.parse().ok());
        NowPage { body: entry.body().to_owned(), updated }
    });
    let remote = if repository && !of.ask.no_remote { remote_state(cx.git, cx.clock, of.ask.fetch) } else { None };
    let resolved = store_key(cx.store);
    let resolved = resolved.to_string_lossy();
    Upkeep {
        attribute_sources,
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
        ..of_a_sync
    }
}
