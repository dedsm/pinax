//! `pinax init [DIR] [--gpg-key K|--no-gpg]` (brain.py's `cmd_init`, 12808–12880).
//!
//! The key is passed to `git-crypt add-gpg-user` as given (`--gpg-key`, else git's user.signingkey): Pinax resolves
//! and checks no key of its own. Without `--gpg-key`, the signing key is read once the repository exists, so a store
//! with no key to encrypt to is made and removed again.

use std::io::Write;

use pinax_commits::hooks::problems;
use pinax_config::registry::KeysTable;
use pinax_encryption::filters::set_filter;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_lifecycle::init::{Key, Owners, initialised, make, unwritten};
use pinax_pages::normalize::{Target, normalize};

use super::{Context, Ran, install_hooks, unreadable};
use crate::args::{InitArgs, VerbsTable};

pub fn run(args: &InitArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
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
    make(cx.store, key, cx.git, cx.writer, &[&KeysTable, &VerbsTable], &owners, err)?;
    writeln!(out, "{}", initialised(cx.store, cx.bare_store))?;
    Ok(0)
}
