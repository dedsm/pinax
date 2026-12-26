use std::io::Write;

use pinax_commits::hooks::problems;
use pinax_config::registry::KeysTable;
use pinax_encryption::filters::set_filter;
use pinax_encryption::ports::GpgError;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_lifecycle::init::{Key, NotAdded, Owners, initialised, make, unwritten};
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
        add_gpg_user: &|key| {
            cx.gitcrypt.add_gpg_user(key).map_err(|why| match why {
                GpgError::NotHere(why) => NotAdded::NoGpg(why),
                GpgError::Failed(why) => NotAdded::Refused(why),
            })
        },
        filter: &|| set_filter(cx.repo, &found()?),
        normalize: &|| {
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
