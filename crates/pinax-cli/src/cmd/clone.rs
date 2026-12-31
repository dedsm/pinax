use std::io::Write;
use std::path::PathBuf;

use pinax_encryption::state::Ways;
use pinax_lifecycle::clone::{clone, cloned};

use super::encrypt::unlocked;
use super::{Context, Ran, install_hooks};

#[derive(Debug, clap::Args)]
pub struct CloneArgs {
    /// The store's repository, as git clone takes it (a path is read from the working directory).
    pub url: String,
    /// Where to clone it (absent: the store this run names); nothing may be there but an empty directory.
    pub dir: Option<PathBuf>,
    /// Unlock the clone with this exported git-crypt key; without it, the clone stays locked and the next step is
    /// printed.
    #[arg(long, value_name = "F")]
    pub key_file: Option<PathBuf>,
}

pub fn run(args: &CloneArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    clone(cx.store, &args.url, cx.cwd, cx.git)?;
    install_hooks(cx)?;
    match &args.key_file {
        None => writeln!(out, "{}", cloned(cx.store, cx.bare_store, Ways::of(cx.repo, cx.files)))?,
        Some(file) => unlocked(Some(file), cx, out, err)?,
    }
    Ok(0)
}
