//! `pinax where [--dir D] [--json] [--hook] [--session S] [--all]`, `pinax track P [--dir D] [--subdir]`, `pinax ignore
//! [--dir D] [--subdir]` and `pinax snooze [--dir D] [--subdir] [--days N]` (brain.py's `cmd_where`, `cmd_track`,
//! `cmd_ignore`, `cmd_snooze`, 13625–13756). The identities, claims, workspaces.md, the suggestions and the hook's
//! advice are the Workspaces context's; here the folder is found and resolved (the fs adapter), git asked about it
//! (the git adapter's probe), the pages and workspaces.md read, the claim written by the Pages context's plan, and the
//! session hook's store lines put first: the store when it is not the default one (Attention's), a folder inside
//! another store, and a plain store's encryption line (Attention's token). A locked store's hook is its store lines and
//! the locked line. Every verb is refused with ContextOff when workspaces are switched off, but the hook, which says its
//! store lines alone.

use std::io::Write;
use std::path::{Path, PathBuf};

use pinax_attention::briefing::locked;
use pinax_attention::health::{store_line, store_lines};
use pinax_attention::hygiene::plain_token;
use pinax_config::resolved::Resolved;
use pinax_config::switches::{ContextSwitch, Switch};
use pinax_config::validate::Unavailable;
use pinax_encryption::state::CryptState;
use pinax_fs::store::{enclosing, is_dir, store_key};
use pinax_kernel::refusal::Refusal;
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::manual::template;
use pinax_lifecycle::version::STAMP;
use pinax_pages::new::Store;
use pinax_pages::page::Page;
use pinax_pages::resolve::store_pages;
use pinax_pages::set::{EditError, add_item, read};
use pinax_workspaces::claims::{self, FIELD, Track, Where, all};
use pinax_workspaces::file::{File, WORKSPACES, switched_on, until};
use pinax_workspaces::hook::{advice, other_store};
use pinax_workspaces::identity::{Workspace, not_a_directory, workspace_of};

use super::{Context, Ran, apply, json, pages_set, state, unreadable, write};
use crate::args::{PlaceArgs, SnoozeArgs, TrackArgs, WhereArgs};
use crate::root::expand_user;

/// Runs `where`.
pub fn locate(args: &WhereArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let named = folder(args.dir.as_deref(), cx);
    let store = store_key(cx.store);
    let mut lines = if args.hook { store_lines(cx.default_store, &store) } else { Vec::new() };
    if args.hook {
        lines.extend(other_store(enclosing(&named, STAMP.as_str()).as_deref(), &store));
    }
    if !is_dir(cx.store) {
        // no store on this machine: say nothing else, fail nothing
        return said(&lines, out);
    }
    let crypt = cx.crypt_state();
    if args.hook && matches!(crypt, CryptState::Locked(_)) {
        lines.extend(locked(&crypt, &state::git(cx)).tokens.iter().map(store_line));
        return said(&lines, out);
    }
    let plain = args.hook && crypt == CryptState::Plain;
    if args.hook && switched(cx).is_err() {
        // switched off: the session still hears where its store is and how it is kept, never a refusal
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
    let found = if dir.starts_with(&store) {
        Ok(Where::store(&dir))
    } else {
        let ws = workspace(&dir, cx);
        Where::locate(&dir, &ws, &pages(cx), || File::read(cx.files, scaffold()), cx.clock.today())
    };
    let found = match found {
        Ok(found) => found,
        // a hook never breaks a session: what it could not read leaves the store lines alone
        Err(_) if args.hook => return said(&lines, out),
        Err(e) => return Err(unreadable(&WORKSPACES, e).into()),
    };
    if args.hook {
        lines.extend(plain.then(|| store_line(&plain_token())));
        lines.extend(advice(&found, &store, args.session.as_deref()));
        return said(&lines, out);
    }
    if args.json {
        writeln!(out, "{}", json::dumps(&found))?;
        return Ok(0);
    }
    said(&found.lines(&store), out)
}

/// Runs `track`.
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

/// Runs `ignore`.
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

/// Runs `snooze`.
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

/// Prints `lines`, when there are any; exit 0.
fn said(lines: &[String], out: &mut dyn Write) -> Ran {
    if !lines.is_empty() {
        writeln!(out, "{}", lines.join("\n"))?;
    }
    Ok(0)
}

/// The ContextOff refusal, when workspaces are switched off.
fn switched(cx: &Context<'_>) -> Result<(), Refusal> {
    switched_on(setting(&cx.config()), cx.files)
}

/// `contexts.workspaces` in force: as `config` sets it, or its default when the configuration cannot be read (which
/// `check` reports).
pub(super) fn setting(config: &Result<Resolved, Unavailable>) -> Switch {
    let defaults = Resolved::defaults();
    config.as_ref().unwrap_or(&defaults).switch(ContextSwitch::Workspaces)
}

/// workspaces.md as the store holds it, or the scaffold a new store starts with.
fn file(cx: &Context<'_>) -> Result<File, Refusal> {
    File::read(cx.files, scaffold()).map_err(|e| unreadable(&WORKSPACES, e))
}

/// The workspaces.md a new store starts with (the Lifecycle context's template).
fn scaffold() -> &'static str {
    template(&WORKSPACES).unwrap_or_else(|| unreachable!("the scaffold holds {WORKSPACES}"))
}

/// The folder `--dir` names (`~` expanded, from the working directory), or the working directory.
fn folder(dir: Option<&Path>, cx: &Context<'_>) -> PathBuf {
    match dir.filter(|d| !d.as_os_str().is_empty()) {
        Some(dir) => cx.cwd.join(expand_user(dir, cx.home)),
        None => cx.cwd.to_path_buf(),
    }
}

/// The workspace of `dir` (its links resolved), git asked about it.
fn workspace(dir: &Path, cx: &Context<'_>) -> Workspace {
    let home = cx.home.map(store_key);
    workspace_of(dir, home.as_deref(), &cx.git.probe(dir))
}

/// The identity `track`, `ignore` and `snooze` record for the folder `place` names: refused when it is no folder.
fn claim(place: &PlaceArgs, cx: &Context<'_>) -> Result<String, Refusal> {
    let named = folder(place.dir.as_deref(), cx);
    if !is_dir(&named) {
        let given = place.dir.as_deref().filter(|d| !d.as_os_str().is_empty()).unwrap_or(&named);
        return Err(not_a_directory(given));
    }
    workspace(&store_key(&named), cx).claim(place.subdir)
}

/// The store's pages with frontmatter, read from the working tree.
fn pages(cx: &Context<'_>) -> Vec<(RelPath, Page)> {
    store_pages(&cx.universe.files(), cx.files)
}

/// A page writer's refusal, or the file it could not read.
fn refusal(error: EditError) -> Refusal {
    match error {
        EditError::Refused(refusal) => refusal,
        EditError::Unreadable(u) => unreadable(&u.path, u.error),
    }
}
