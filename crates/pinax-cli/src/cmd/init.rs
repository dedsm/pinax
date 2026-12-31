use std::io::Write;
use std::path::PathBuf;

use pinax_commits::hooks::problems;
use pinax_config::registry::KeysTable;
use pinax_encryption::filters::set_filter;
use pinax_encryption::ports::GpgError;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_lifecycle::init::{Key, NotAdded, OpenedBy, Owners, initialised, make, opened_by, unwritten};
use pinax_pages::normalize::{Target, normalize};

use super::{Context, Ran, install_hooks, unreadable};
use crate::args::VerbsTable;

#[derive(Debug, clap::Args)]
pub struct InitArgs {
    /// Where to make the store (absent: the store this run names); nothing may be there but an empty directory.
    pub dir: Option<PathBuf>,
    /// The GPG key git-crypt encrypts the store's key to, passed to `git-crypt add-gpg-user` as given; without it,
    /// git's user.signingkey, when git signs with GPG.
    #[arg(long, value_name = "K", conflicts_with = "no_gpg")]
    pub gpg_key: Option<String>,
    /// No GPG recipient: the store's key stays symmetric, for you to export yourself (git-crypt export-key).
    #[arg(long)]
    pub no_gpg: bool,
    /// No GPG recipient: a password opens the store, six words chosen at random or your own, asked for at the terminal.
    #[arg(long, conflicts_with_all = ["gpg_key", "no_gpg"])]
    pub password: bool,
}

type Chooses<'a> = dyn Fn(&mut dyn Write) -> Result<String, Refusal> + 'a;

pub fn run(args: &InitArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let key = match &args.gpg_key {
        _ if args.password => Key::Password,
        _ if args.no_gpg => Key::None,
        Some(key) => Key::Given(key),
        None => Key::Signing,
    };
    let way = made(cx, key, &|notes| cx.password().choose("pinax init --password", notes), err)?;
    writeln!(out, "{}\n{}", initialised(cx.store, cx.bare_store), opened_by(cx.store, &way))?;
    Ok(0)
}

pub(super) fn made(
    cx: &Context<'_>,
    key: Key<'_>,
    choose_password: &Chooses<'_>,
    notes: &mut dyn Write,
) -> Result<OpenedBy, Refusal> {
    let found = || cx.gitcrypt.program().map_err(|why| Refusal::new(RefusalCode::StorePlain, why));
    let owners = Owners {
        git_crypt: &|| found().map(drop),
        crypt_init: &|| cx.gitcrypt.init(),
        add_gpg_user: &|key| {
            cx.gitcrypt.add_gpg_user(key).map_err(|why| match why {
                GpgError::NotHere(why) => NotAdded::NoGpg(why),
                GpgError::Stopped(why) | GpgError::Failed(why) => NotAdded::Refused(why),
            })
        },
        choose_password,
        keep_password: &|password| cx.password().keep(password),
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
    make(cx.store, key, cx.git, cx.writer, &[&KeysTable, &VerbsTable], &owners, notes)
}
