//! `pinax sync [--dry-run]` (brain.py's `cmd_sync`, 13896–14109), and the adoption of a brain store by it.

use std::io::Write;

use pinax_commits::hooks::{self, installed, require};
use pinax_commits::ports::HooksDir;
use pinax_commits::reindex_staged::reindex_staged;
use pinax_commits::writeset;
use pinax_config::registry::KeysTable;
use pinax_config::resolved::Resolved;
use pinax_config::validate::BuiltinFields;
use pinax_encryption::repoint;
use pinax_fs::ledger::notify_json;
use pinax_fs::machine::{BRAIN_DIR, DIR, local_toml};
use pinax_fs::store::{is_dir, is_file, read_named};
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::adopt::{Adoption, Held, Move, is_brain};
use pinax_lifecycle::init::files;
use pinax_lifecycle::sync_apply::{Adopt, Outside, Owners, Stopped, Store, sync};
use pinax_lifecycle::sync_plan::{Plan, gap};
use pinax_lifecycle::version::store_version;
use pinax_pages::normalize::{Target, normalize};
use pinax_pages::ports::PageUniverse;

use super::{Context, Ran, Stop, activity, encrypted, generated_files, install_hooks, unreadable};
use crate::args::{SyncArgs, VerbsTable};

// The files a sync normalizes: what the index holds and what sync created, never an untracked draft.
struct Listed(Vec<RelPath>);

impl PageUniverse for Listed {
    fn files(&self) -> Vec<RelPath> {
        self.0.clone()
    }
}

pub fn run(args: &SyncArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    cx.repository()?;
    let gap = gap(&store_version(cx.files))?;
    let template = files(&[&KeysTable, &VerbsTable])
        .map_err(|missing| Refusal::new(RefusalCode::BadValue, format!("the manual: {missing}")))?;
    let is_dir = |dir: &RelPath| is_dir(&cx.store.join(dir.as_str()));
    let present = cx.universe.files();
    let adoption = match is_brain(cx.files) {
        true => Some(Adoption::read(gap, cx.files, &present, moves(cx))?),
        false => None,
    };
    let plan = Plan::make(gap, template, cx.files, &present, &is_dir, adoption);
    if args.dry_run {
        write!(out, "{}", plan.dry_run())?;
        by_hand(cx, out)?;
        return Ok(0);
    }
    let encrypted = encrypted(&cx.crypt_state());
    let generated = generated_files(cx);
    let paths = writeset::generated_files(&generated);
    let hooks = || shims(cx);
    let filter = || filter(cx);
    let owners = Owners {
        hooks: &|| require(cx.git),
        normalize: &|paths| {
            let set = normalize(&Target::Store, &Listed(paths), cx.files, cx.clock.today())
                .map_err(|e| unreadable(&e.path, e.error))?;
            Ok(set.writes().iter().map(|write| (write.path.clone(), write.text.clone())).collect())
        },
        reindex: &|| reindex_staged(&generated, cx.git, cx.files, cx.writer, &encrypted),
        generated: &paths,
        warm: &|| activity::warm(cx),
        adopt: Some(Adopt { hooks: &hooks, filter: &filter }),
    };
    let store = Store { files: cx.files, writer: cx.writer, clock: cx.clock, is_dir: &is_dir };
    match sync(&plan, &store, cx.git, &owners, out, err) {
        Ok(synced) => {
            by_hand(cx, out)?;
            Ok(synced.exit_status())
        }
        Err(Stopped::Refused(refusal)) => Err(Stop::Refused(refusal)),
        Err(Stopped::Output(error)) => Err(Stop::Output(error)),
    }
}

// What this machine's local.toml still holds that no sync writes: named for its owner to delete.
fn by_hand(cx: &Context<'_>, out: &mut dyn Write) -> std::io::Result<()> {
    let Some(path) = local_toml(cx.config_home, cx.home, DIR) else { return Ok(()) };
    let Ok(bytes) = read_named(&path) else { return Ok(()) };
    let text = String::from_utf8_lossy(&bytes);
    let local = Resolved::resolve(None, Some(&text), cx.store, cx.machine, BuiltinFields(&[]));
    for leftover in local.leftovers() {
        writeln!(out, "delete by hand: {}: {leftover}", path.display())?;
    }
    Ok(())
}

// What brain kept on this machine that Pinax keeps elsewhere: its local.toml when it holds a table for this store,
// and its notify state.
fn moves(cx: &Context<'_>) -> Vec<Move> {
    let table = |text: &str| {
        // A local.toml with no table for the store says so in a note; one that is no TOML is named too, for the
        // owner to read.
        Resolved::resolve(None, Some(text), cx.store, cx.machine, BuiltinFields(&[])).notes().is_empty()
    };
    let text = |path: &std::path::Path| read_named(path).ok().map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
    let mut moves = Vec::new();
    let local = |dir| local_toml(cx.config_home, cx.home, dir);
    if let (Some(brain), Some(pinax)) = (local(BRAIN_DIR), local(DIR))
        && text(&brain).is_some_and(|t| table(&t))
    {
        let held = match text(&pinax) {
            None => Held::Nothing,
            Some(t) if table(&t) => Held::Part,
            Some(_) => Held::File,
        };
        moves.push(Move::Config { brain, pinax, store: cx.store.to_path_buf(), held });
    }
    let (brain, pinax) = (notify_json(cx.state_home, cx.home, BRAIN_DIR), notify_json(cx.state_home, cx.home, DIR));
    if is_file(&brain) {
        let held = if is_file(&pinax) { Held::File } else { Held::Nothing };
        moves.push(Move::Notify { brain, pinax, held });
    }
    moves
}

// Brain's shims replaced by Pinax's, which must then pass the hooks check; put back as they were.
fn shims<'a>(cx: &'a Context<'a>) -> Result<Outside<'a>, Refusal> {
    let saved = hooks::before(cx.git);
    match install_hooks(cx).and_then(|()| require(cx.git)) {
        Ok(()) => Ok(Outside {
            said: Some(installed(&HooksDir::location(cx.git))),
            undo: Box::new(move || hooks::put_back(cx.git, saved)),
        }),
        Err(refusal) => {
            hooks::put_back(cx.git, saved)?;
            Err(refusal)
        }
    }
}

// The git-crypt filter re-pointed at this machine's git-crypt; put back to the values it had.
fn filter<'a>(cx: &'a Context<'a>) -> Result<Outside<'a>, Refusal> {
    let saved = repoint::before(cx.repo);
    match repoint::repoint(cx.repo, cx.gitcrypt) {
        Ok(repointed) => Ok(Outside {
            said: repointed.map(|r| r.to_string()),
            undo: Box::new(move || repoint::put_back(cx.repo, saved)),
        }),
        Err(refusal) => {
            repoint::put_back(cx.repo, saved)?;
            Err(refusal)
        }
    }
}
