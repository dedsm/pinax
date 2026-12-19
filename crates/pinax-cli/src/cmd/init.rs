//! `pinax init [DIR] [--gpg-key K|--no-gpg]` (brain.py's `cmd_init`, 12808–12880): a new store, made whole or not at
//! all. The steps are the owners': the place and the repository are lifecycle's RepoSetup (the git adapter), the
//! files the scaffold lifecycle renders (the manual's tables from their contributors: config's keys and the verbs
//! here), git-crypt's key and recipient the Encryption context's GitCrypt, the filter its `set_filter`, the dates the
//! Pages context's normalize, the stamp lifecycle's, the hooks the Commits context's. Here they are run in brain's
//! order and, when one fails, what was made is removed, so running it again works.
//!
//! The key is passed to `git-crypt add-gpg-user` as given (`--gpg-key`, else git's user.signingkey): Pinax resolves
//! and checks no key of its own (ST23's scope change); a key git-crypt refuses is its failure. Without `--gpg-key`,
//! the signing key is read once the repository exists (as the new repository reads it), so a store with no key to
//! encrypt to is made and removed again, where brain asked git before: either way nothing is left.

use std::io::{self, Write};

use pinax_commits::hooks::problems;
use pinax_config::registry::KeysTable;
use pinax_encryption::filters::set_filter;
use pinax_encryption::state::CryptState;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_lifecycle::init::{
    encrypting_to, failed, files, hooks_unverified, initialised, no_key, not_unlocked, taken, unwritten,
};
use pinax_lifecycle::ports::{Place, RepoSetup};
use pinax_lifecycle::stamp;
use pinax_pages::normalize::{Target, normalize};

use super::{Context, install_hooks, unreadable};
use crate::args::{InitArgs, VerbsTable};

/// Runs `init` with `args`: the store made and said on `out`, exit 0; or the refusal on `err`, exit 1, and nothing
/// left behind.
pub fn run(args: &InitArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    match init(args, cx, err) {
        Ok(()) => writeln!(out, "{}", initialised(cx.store, cx.bare_store)).map(|()| 0),
        Err(refusal) => {
            writeln!(err, "pinax: {refusal}")?;
            Ok(refusal.exit_status())
        }
    }
}

/// Everything that is checked before anything is made, then the making, undone when it fails.
fn init(args: &InitArgs, cx: &Context<'_>, err: &mut dyn Write) -> Result<(), Refusal> {
    let setup: &dyn RepoSetup = cx.git;
    let existed = match setup.place() {
        Place::Taken => return Err(taken(cx.store)),
        Place::Empty => true,
        Place::Free => false,
    };
    let program = cx.gitcrypt.program().map_err(|why| Refusal::new(RefusalCode::StorePlain, why))?;
    let files = files(&[&KeysTable, &VerbsTable])
        .map_err(|missing| Refusal::new(RefusalCode::BadValue, format!("the manual: {missing}")))?;
    let made = make(args, cx, &program, &files, err);
    if made.is_err() {
        setup.remove(existed);
    }
    made
}

/// The store made, step by step; the first step that fails stops it.
fn make(
    args: &InitArgs,
    cx: &Context<'_>,
    program: &std::path::Path,
    files: &[(pinax_kernel::relpath::RelPath, Vec<u8>)],
    err: &mut dyn Write,
) -> Result<(), Refusal> {
    let setup: &dyn RepoSetup = cx.git;
    setup.create().map_err(|why| failed("git init", &why))?;
    let key = match (&args.gpg_key, args.no_gpg) {
        (_, true) => None,
        (Some(key), false) => Some(key.clone()),
        (None, false) => Some(setup.signing_key().ok_or_else(no_key)?),
    };
    for (path, bytes) in files {
        cx.writer.write(path, bytes).map_err(|why| unwritten(path, &why.to_string()))?;
    }
    cx.gitcrypt.init().map_err(|why| failed("git-crypt init", &why))?;
    if let Some(key) = key {
        // A note that cannot be written changes nothing about the run.
        let _ = writeln!(err, "{}", encrypting_to(&key));
        cx.gitcrypt.add_gpg_user(&key).map_err(|why| failed("git-crypt add-gpg-user", &why))?;
    }
    set_filter(cx.repo, program)?;
    // The scaffold's sentinel dates restamped from the clock, said nowhere.
    let set =
        normalize(&Target::Store, cx.universe, cx.files, cx.clock.today()).map_err(|e| unreadable(&e.path, e.error))?;
    for write in set.writes() {
        cx.writer.write(&write.path, write.text.as_bytes()).map_err(|why| unwritten(&write.path, &why.to_string()))?;
    }
    stamp::write(cx.writer).map_err(|why| unwritten(&pinax_lifecycle::version::STAMP, &why.to_string()))?;
    install_hooks(cx)?;
    let problems = problems(cx.git);
    if !problems.is_empty() {
        return Err(hooks_unverified(&problems));
    }
    match cx.crypt_state() {
        CryptState::Unlocked => Ok(()),
        state => Err(not_unlocked(&state)),
    }
}
