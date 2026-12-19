//! `pinax clone URL [DIR] [--key-file F]` (brain.py's `cmd_clone`, 12899–12917): the store at URL brought to this
//! machine. Lifecycle's `clone` makes the clone (git clone into a place nothing holds), then the Commits context's
//! hooks are installed, then, with `--key-file`, the Encryption context's unlock runs as `pinax encrypt --unlock
//! --key-file` runs it (under the unlock lock); without it the clone stays locked and the next step is printed.

use std::io::{self, Write};
use std::path::Path;

use pinax_kernel::refusal::Refusal;
use pinax_lifecycle::clone::{clone, cloned};

use super::encrypt::{key_file, unlock};
use super::{Context, install_hooks};
use crate::args::CloneArgs;

/// Runs `clone` with `args`: the clone made, its hooks installed and, with a key file, unlocked, exit 0; or the
/// refusal on `err`, exit 1.
pub fn run(args: &CloneArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    match steps(args, cx, out, err) {
        Ok(written) => written.map(|()| 0),
        Err(refused) => {
            writeln!(err, "pinax: {refused}")?;
            Ok(refused.exit_status())
        }
    }
}

/// The clone, the hooks, then the unlock or the next step; the first step that refuses stops it.
fn steps(
    args: &CloneArgs,
    cx: &Context<'_>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<io::Result<()>, Refusal> {
    clone(cx.store, &source(&args.url, cx.cwd), cx.git)?;
    install_hooks(cx)?;
    let Some(file) = &args.key_file else {
        return Ok(writeln!(out, "{}", cloned(cx.store, cx.bare_store)));
    };
    // After another command's unlock, never during it.
    let _held = cx.unlock().take_turn(err)?;
    unlock(Some(&key_file(file, cx)), cx, out, err)?;
    Ok(writeln!(out, "unlocked"))
}

/// The repository git clones: a URL or an scp-like address as given, a path read from the working directory `cwd`,
/// since git runs in the new store. git's own rule (`url_is_local_not_ssh`): a path has no `:`, or a `/` before its
/// first one.
fn source(url: &str, cwd: &Path) -> String {
    let local = match (url.find(':'), url.find('/')) {
        (None, _) => true,
        (Some(colon), Some(slash)) => slash < colon,
        (Some(_), None) => false,
    };
    if local { cwd.join(url).to_string_lossy().into_owned() } else { url.to_owned() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_read_from_the_working_directory_and_a_url_kept() {
        let cwd = Path::new("/w");
        assert_eq!(source("origin", cwd), "/w/origin");
        assert_eq!(source("../r.git", cwd), "/w/../r.git");
        assert_eq!(source("/abs/r.git", cwd), "/abs/r.git");
        assert_eq!(source("./a:b", cwd), "/w/./a:b", "a slash before the colon: a path");
        assert_eq!(source("host:store.git", cwd), "host:store.git", "scp-like");
        assert_eq!(source("ssh://host/store.git", cwd), "ssh://host/store.git");
        assert_eq!(source("file:///abs/r.git", cwd), "file:///abs/r.git");
    }
}
