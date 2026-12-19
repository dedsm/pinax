//! `pinax encrypt --status [--json]`: the store's crypt state, what it rests on and its remedy (brain.py's
//! `_encrypt_status`, less `--deep`, which is ST55's). It exits 0 whatever the state: the state is its answer.
//! `pinax encrypt --unlock [--key-file F]`: the unlock, under the unlock lock (brain.py's `cmd_encrypt`); the
//! procedure is the Encryption context's (`unlock`), the hooks it installs first the Commits context's.
//! `pinax encrypt --lock`, `--verify-key` and `--repoint`: the Encryption context's `lock`, `keys::verify_key` and
//! `repoint`, each line they say printed here.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use pinax_encryption::keys::verify_key;
use pinax_encryption::lock::lock;
use pinax_encryption::repoint::repoint;
use pinax_encryption::state::CryptState;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use serde::Serialize;

use super::{Context, install_hooks, json};
use crate::args::EncryptArgs;
use crate::root::expand_user;

/// The `--json` document: brain's shape, uncontracted (the glossary's "Contracts").
#[derive(Serialize)]
struct Status {
    state: &'static str,
    detail: String,
    remedy: Option<String>,
    hooks: bool,
}

/// Runs `encrypt` in its mode: `--unlock`, `--lock`, `--verify-key`, `--repoint`, or `--status`.
pub fn run(args: &EncryptArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    if args.unlock {
        // After another command's unlock, never during it.
        let ran = cx.unlock().take_turn(err).and_then(|_held| {
            let key_file = args.key_file.as_deref().map(|f| key_file(f, cx));
            unlock(key_file.as_deref(), cx, out, err)
        });
        return match ran {
            Ok(()) => writeln!(out, "unlocked").map(|()| 0),
            Err(refused) => {
                writeln!(err, "pinax: {refused}")?;
                Ok(refused.exit_status())
            }
        };
    }
    let modifier = if args.key_file.is_some() {
        Some("--key-file goes with --unlock")
    } else if args.json && !args.status {
        Some("--json goes with --status")
    } else {
        None
    };
    let ran = match modifier {
        Some(why) => Err(Refusal::new(RefusalCode::BadValue, why)),
        None if args.lock => {
            lock(&cx.crypt_state_without_hooks(), cx.repo, cx.gitcrypt).map(|locked| writeln!(out, "{locked}"))
        }
        None if args.verify_key => {
            let mut written = Ok(());
            verify_key(cx.repo, cx.files, cx.gitcrypt, cx.keyring, &mut |verified| {
                if written.is_ok() {
                    written = writeln!(out, "{verified}");
                }
            })
            .map(|()| written)
        }
        None if args.repoint => {
            repoint(cx.repo, cx.gitcrypt).map(|repointed| repointed.map_or(Ok(()), |r| writeln!(out, "{r}")))
        }
        None => return status(args, &cx.crypt_state(), out),
    };
    match ran {
        Ok(written) => written.map(|()| 0),
        Err(refused) => {
            writeln!(err, "pinax: {refused}")?;
            Ok(refused.exit_status())
        }
    }
}

/// The key file `--key-file` names: `~` expanded, read from the working directory.
fn key_file(named: &Path, cx: &Context<'_>) -> PathBuf {
    cx.cwd.join(expand_user(named, cx.home))
}

/// The unlock, each step it says printed as it goes (a key replaced on stderr, the rest on stdout).
fn unlock(key_file: Option<&Path>, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Result<(), Refusal> {
    let mut failed = None;
    let ran = cx.unlock().run(key_file, &mut || install_hooks(cx), &mut |said| {
        let to: &mut dyn Write = if said.on_stderr() { &mut *err } else { &mut *out };
        if let Err(e) = writeln!(to, "{said}") {
            failed.get_or_insert(e);
        }
    });
    if let Some(e) = failed {
        return Err(Refusal::new(RefusalCode::BadValue, format!("writing the output: {e}")));
    }
    ran
}

/// Prints `state` as text (`state: <name>[ (<detail>)]`, then `remedy: <remedy>` when there is one) or as JSON.
fn status(args: &EncryptArgs, state: &CryptState, out: &mut dyn Write) -> io::Result<u8> {
    let status = Status {
        state: state.name(),
        detail: state.detail(),
        remedy: state.remedy().map(|r| r.to_string()),
        hooks: state.hooks(),
    };
    if args.json {
        writeln!(out, "{}", json::dumps(&status))?;
        return Ok(0);
    }
    match status.detail.as_str() {
        detail if detail == status.state => writeln!(out, "state: {}", status.state)?,
        detail => writeln!(out, "state: {} ({detail})", status.state)?,
    }
    if let Some(remedy) = &status.remedy {
        writeln!(out, "remedy: {remedy}")?;
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use pinax_encryption::state::{Cause, Locked};

    use super::*;

    fn status(state: &CryptState, json: bool) -> String {
        let mut out = Vec::new();
        let args = EncryptArgs {
            status: true,
            unlock: false,
            lock: false,
            verify_key: false,
            repoint: false,
            json,
            key_file: None,
        };
        let code = super::status(&args, state, &mut out).expect("written");
        assert_eq!(code, 0);
        String::from_utf8(out).expect("text")
    }

    #[test]
    fn the_text_names_the_state_its_detail_when_it_says_more_and_the_remedy() {
        assert_eq!(status(&CryptState::Unlocked, false), "state: unlocked\n");
        assert_eq!(status(&CryptState::Off, false), "state: off (not a git repository)\n");
        let locked = CryptState::Locked(Locked { cause: Cause::NoKey, hooks: false });
        assert_eq!(
            status(&locked, false),
            "state: locked (no key on this checkout)\nremedy: pinax hooks --install first, then pinax encrypt \
             --unlock (needs your GPG key)\n"
        );
    }

    #[test]
    fn the_json_is_brains_shape() {
        assert_eq!(
            status(&CryptState::Off, true),
            "{\n  \"state\": \"off\",\n  \"detail\": \"not a git repository\",\n  \"remedy\": null,\n  \"hooks\": \
             true\n}\n"
        );
        let locked = CryptState::Locked(Locked { cause: Cause::NoKey, hooks: false });
        assert!(status(&locked, true).contains("\"hooks\": false"));
    }
}
