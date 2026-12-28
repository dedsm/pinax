use std::io::Write;
use std::path::{Path, PathBuf};

use pinax_attention::briefing::locked;
use pinax_attention::health::{started_from, started_from_task, store_line, store_lines};
use pinax_attention::hygiene::plain_token;
use pinax_config::resolved::Resolved;
use pinax_config::switches::{ContextSwitch, Switch};
use pinax_config::validate::Unavailable;
use pinax_encryption::refusal::CommandClass;
use pinax_encryption::state::CryptState;
use pinax_fs::store::{enclosing, is_dir, store_key};
use pinax_kernel::refusal::Refusal;
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::manual::template;
use pinax_lifecycle::version::STAMP;
use pinax_links::graph::{Node, descendants};
use pinax_pages::new::Store;
use pinax_pages::page::{Page, reference};
use pinax_pages::resolve::store_pages;
use pinax_pages::set::{EditError, add_item, read};
use pinax_web::sessions::On;
use pinax_workspaces::claims::{self, FIELD, Located, State, Track, Where, all};
use pinax_workspaces::file::{File, SNOOZE_DAYS, WORKSPACES, switched_on, until};
use pinax_workspaces::hook::{advice, live_projects, other_store};
use pinax_workspaces::identity::{Workspace, not_a_directory, workspace_of};

use super::web::known;
use super::{Context, Ran, apply, json, pages_set, state, unreadable, write};
use crate::root::expand_user;

#[derive(Debug, clap::Args)]
pub struct WhereArgs {
    /// The folder to resolve (default: the working directory).
    #[arg(long, value_name = "D")]
    pub dir: Option<PathBuf>,
    /// The workspace and its state as JSON.
    #[arg(long)]
    pub json: bool,
    /// What a session here should be told, or nothing (for a harness's session-start wrapper; never fails).
    #[arg(long)]
    pub hook: bool,
    /// With --hook: the session's reference, for filing it later.
    #[arg(long, value_name = "HARNESS:ID")]
    pub session: Option<String>,
    /// Every tracked, ignored and snoozed workspace.
    #[arg(long)]
    pub all: bool,
}

impl WhereArgs {
    pub fn never_asks(&self) -> bool {
        self.json || self.hook
    }

    pub fn class(&self) -> CommandClass {
        if self.hook { CommandClass::Other } else { CommandClass::PageReader }
    }
}

#[derive(Debug, clap::Args)]
pub struct TrackArgs {
    /// The page that claims the workspace.
    pub page: String,
    #[command(flatten)]
    pub place: PlaceArgs,
}

#[derive(Debug, clap::Args)]
pub struct PlaceArgs {
    /// The folder (default: the working directory).
    #[arg(long, value_name = "D")]
    pub dir: Option<PathBuf>,
    /// Only this subfolder of the repository (repo//path).
    #[arg(long)]
    pub subdir: bool,
}

#[derive(Debug, clap::Args)]
pub struct SnoozeArgs {
    #[command(flatten)]
    pub place: PlaceArgs,
    /// How many days until a session asks again.
    #[arg(long, value_name = "N", default_value_t = SNOOZE_DAYS, allow_negative_numbers = true)]
    pub days: i64,
}

fn on_now(cx: &Context<'_>) -> Option<On> {
    let started = cx.started_on?;
    let now = cx.terminal.and_then(|terminal| cx.store_sessions().on(terminal));
    Some(now.unwrap_or_else(|| started.clone()))
}

fn told_on(cx: &Context<'_>) -> Option<String> {
    match on_now(cx)? {
        On::Day => None,
        On::Page(page) => started_from(&page),
        On::Task(id) => Some(started_from_task(&id, known(cx, &id).map(|task| task.summary).as_deref())),
    }
}

pub fn locate(args: &WhereArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let named = folder(args.dir.as_deref(), cx);
    let store = store_key(cx.store);
    let mut lines = if args.hook { store_lines(cx.default_store, &store) } else { Vec::new() };
    if args.hook {
        lines.extend(told_on(cx));
        lines.extend(other_store(enclosing(&named, STAMP.as_str()).as_deref(), &store));
    }
    if !is_dir(cx.store) {
        return said(&lines, out);
    }
    let crypt = cx.crypt_state();
    if args.hook && matches!(crypt, CryptState::Locked(_)) {
        lines.extend(locked(&crypt, &state::git(cx)).tokens.iter().map(store_line));
        return said(&lines, out);
    }
    let plain = args.hook && crypt == CryptState::Plain;
    if args.hook && switched(cx).is_err() {
        lines.extend(plain.then(|| store_line(&plain_token())));
        return said(&lines, out);
    }
    switched(cx)?;
    if args.all {
        let file = file(cx)?;
        return said(&all(&pages(cx), &file), out);
    }
    if !is_dir(&named) {
        return Ok(0);
    }
    let dir = store_key(&named);
    let pages = if dir.starts_with(&store) { Vec::new() } else { pages(cx) };
    let found = if dir.starts_with(&store) {
        Ok(Where::store(&dir))
    } else {
        let ws = workspace(&dir, cx);
        Where::locate(&dir, &ws, &pages, || File::read(cx.files, scaffold()), cx.clock.today())
    };
    let found = match found {
        Ok(found) => found,
        Err(_) if args.hook => return said(&lines, out),
        Err(e) => return Err(unreadable(&WORKSPACES, e).into()),
    };
    if args.hook {
        lines.extend(plain.then(|| store_line(&plain_token())));
        lines.extend(advice(&found, &store, args.session.as_deref(), &projects_of(&found, &pages)));
        return said(&lines, out);
    }
    if args.json {
        writeln!(out, "{}", json::dumps(&found))?;
        return Ok(0);
    }
    said(&found.lines(&store), out)
}

fn projects_of(found: &Where, pages: &[Node]) -> Vec<String> {
    let Where::Workspace(Located { state: State::Tracked { page, .. }, .. }) = found else { return Vec::new() };
    let root = pages.iter().find(|(path, _)| path == page);
    root.map_or_else(Vec::new, |root| live_projects(reference(page.as_str()), &descendants(root, pages)))
}

pub fn track(args: &TrackArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    switched(cx)?;
    let key = claim(&args.place, cx)?;
    let path = cx.page(&args.page)?;
    let page = read(cx.files, &path).map_err(refusal)?;
    let pages = pages(cx);
    if claims::track(&path, &page, &key, &pages)? == Track::Already {
        writeln!(out, "{path}: already claims {key}")?;
        return Ok(0);
    }
    let (extra, listed) = (cx.extra_fields(), cx.universe.files());
    let store = Store { files: cx.files, listed: &listed, extra: &extra };
    let more = |page: &Page| claims::findings(&path, page);
    let plan = add_item(&path, FIELD, &key, &store, cx.clock.today(), &more).map_err(refusal)?;
    apply(cx, pages_set(plan.set()))?;
    let mut file = file(cx)?;
    if file.names(&key) {
        file.forget(&key);
        write(cx, &WORKSPACES, &file.text())?;
    }
    writeln!(out, "{path}: {FIELD} += {key}")?;
    Ok(0)
}

pub fn ignore(args: &PlaceArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    switched(cx)?;
    let key = claim(args, cx)?;
    claims::untracked(&key, &pages(cx))?;
    let mut file = file(cx)?;
    file.ignore(&key, cx.clock.today());
    write(cx, &WORKSPACES, &file.text())?;
    writeln!(out, "{WORKSPACES}: ignoring {key}")?;
    Ok(0)
}

pub fn snooze(args: &SnoozeArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    switched(cx)?;
    let key = claim(&args.place, cx)?;
    let until = until(cx.clock.today(), args.days)?;
    let mut file = file(cx)?;
    file.snooze(&key, until);
    write(cx, &WORKSPACES, &file.text())?;
    writeln!(out, "{WORKSPACES}: {key} snoozed until {until}")?;
    Ok(0)
}

fn said(lines: &[String], out: &mut dyn Write) -> Ran {
    if !lines.is_empty() {
        writeln!(out, "{}", lines.join("\n"))?;
    }
    Ok(0)
}

fn switched(cx: &Context<'_>) -> Result<(), Refusal> {
    switched_on(setting(&cx.config()), cx.files)
}

pub(super) fn setting(config: &Result<Resolved, Unavailable>) -> Switch {
    let defaults = Resolved::defaults();
    config.as_ref().unwrap_or(&defaults).switch(ContextSwitch::Workspaces)
}

fn file(cx: &Context<'_>) -> Result<File, Refusal> {
    File::read(cx.files, scaffold()).map_err(|e| unreadable(&WORKSPACES, e))
}

fn scaffold() -> &'static str {
    template(&WORKSPACES).unwrap_or_else(|| unreachable!("the scaffold holds {WORKSPACES}"))
}

fn folder(dir: Option<&Path>, cx: &Context<'_>) -> PathBuf {
    match dir.filter(|d| !d.as_os_str().is_empty()) {
        Some(dir) => cx.cwd.join(expand_user(dir, cx.home)),
        None => cx.cwd.to_path_buf(),
    }
}

fn workspace(dir: &Path, cx: &Context<'_>) -> Workspace {
    let home = cx.home.map(store_key);
    workspace_of(dir, home.as_deref(), &cx.git.probe(dir))
}

fn claim(place: &PlaceArgs, cx: &Context<'_>) -> Result<String, Refusal> {
    let named = folder(place.dir.as_deref(), cx);
    if !is_dir(&named) {
        let given = place.dir.as_deref().filter(|d| !d.as_os_str().is_empty()).unwrap_or(&named);
        return Err(not_a_directory(given));
    }
    workspace(&store_key(&named), cx).claim(place.subdir)
}

fn pages(cx: &Context<'_>) -> Vec<(RelPath, Page)> {
    store_pages(&cx.universe.files(), cx.files)
}

fn refusal(error: EditError) -> Refusal {
    match error {
        EditError::Refused(refusal) => refusal,
        EditError::Unreadable(u) => unreadable(&u.path, u.error),
    }
}
