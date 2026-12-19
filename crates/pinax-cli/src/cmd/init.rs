//! `pinax init [DIR] [--gpg-key K|--no-gpg]` (brain.py's `cmd_init`, 12808–12880): a new store, made whole or not at
//! all by lifecycle's `make`, which runs the steps in brain's order and undoes them when one fails. Here each step
//! another context owns is wired to its owner: git-crypt's key and recipient to the Encryption context's GitCrypt,
//! the filter to its `set_filter`, the dates to the Pages context's normalize, the hooks to the Commits context's;
//! the manual's tables come from config's keys and the verbs here.
//!
//! The key is passed to `git-crypt add-gpg-user` as given (`--gpg-key`, else git's user.signingkey): Pinax resolves
//! and checks no key of its own (ST23's scope change); a key git-crypt refuses is its failure. Without `--gpg-key`,
//! the signing key is read once the repository exists (as the new repository reads it), so a store with no key to
//! encrypt to is made and removed again, where brain asked git before: either way nothing is left.

use std::io::{self, Write};

use pinax_commits::hooks::problems;
use pinax_config::registry::KeysTable;
use pinax_encryption::filters::set_filter;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_lifecycle::init::{Key, Owners, initialised, make, unwritten};
use pinax_pages::normalize::{Target, normalize};

use super::{Context, install_hooks, unreadable};
use crate::args::{InitArgs, VerbsTable};

/// Runs `init` with `args`: the store made and said on `out`, exit 0; or the refusal on `err`, exit 1, and nothing
/// left behind.
pub fn run(args: &InitArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let key = match (&args.gpg_key, args.no_gpg) {
        (_, true) => Key::None,
        (Some(key), false) => Key::Given(key),
        (None, false) => Key::Signing,
    };
    let found = || cx.gitcrypt.program().map_err(|why| Refusal::new(RefusalCode::StorePlain, why));
    let owners = Owners {
        git_crypt: &|| found().map(drop),
        crypt_init: &|| cx.gitcrypt.init(),
        add_gpg_user: &|key| cx.gitcrypt.add_gpg_user(key),
        filter: &|| set_filter(cx.repo, &found()?),
        normalize: &|| {
            // The scaffold's sentinel dates restamped from the clock, said nowhere.
            let set = normalize(&Target::Store, cx.universe, cx.files, cx.clock.today())
                .map_err(|e| unreadable(&e.path, e.error))?;
            set.writes().iter().try_for_each(|write| {
                cx.writer
                    .write(&write.path, write.text.as_bytes())
                    .map_err(|why| unwritten(&write.path, &why.to_string()))
            })
        },
        hooks: &|| install_hooks(cx).map(|()| problems(cx.git)),
        state: &|| cx.crypt_state(),
    };
    match make(cx.store, key, cx.git, cx.writer, &[&KeysTable, &VerbsTable], &owners, err) {
        Ok(()) => writeln!(out, "{}", initialised(cx.store, cx.bare_store)).map(|()| 0),
        Err(refusal) => {
            writeln!(err, "pinax: {refusal}")?;
            Ok(refusal.exit_status())
        }
    }
}
