//! `pinax encrypt --status [--json]`: the store's crypt state, what it rests on and its remedy (brain.py's
//! `_encrypt_status`). It exits 0 whatever the state: the state is its answer. `pinax encrypt --deep [--json]`: the
//! state, then the Gate's deep findings over history (`pinax_gate::deep`), on stderr (in the document with `--json`),
//! or the clean line; exit 1 with any finding.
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
use pinax_gate::deep::deep;
use pinax_gate::ports::StagedTree;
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
    #[serde(skip_serializing_if = "Option::is_none")]
    findings: Option<Vec<String>>,
}

/// The line an unlock ends with.
const UNLOCKED: &str = "unlocked";

/// The line a deep check with no finding prints.
const CLEAN: &str = "deep: every blob is ciphertext that decrypts or a fixed file, every message is generated";

/// Runs `encrypt` in its mode: `--unlock`, `--lock`, `--verify-key`, `--repoint`, `--deep`, or `--status`.
pub fn run(args: &EncryptArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    if args.unlock {
        return match unlocked(args.key_file.as_deref(), cx, out, err) {
            Ok(written) => written.map(|()| 0),
            Err(refused) => {
                writeln!(err, "pinax: {refused}")?;
                Ok(refused.exit_status())
            }
        };
    }
    let modifier = if args.key_file.is_some() {
        Some("--key-file goes with --unlock")
    } else if args.json && !args.status && !args.deep {
        Some("--json goes with --status or --deep")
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
        None if args.deep => {
            let state = cx.crypt_state();
            let store = cx.store.display().to_string();
            let found = deep(&state, &store, cx.git, || StagedTree::attribute_sources(cx.git), cx.attr_source_set);
            return status(args, &state, Some(found), out, err);
        }
        None => return status(args, &cx.crypt_state(), None, out, err),
    };
    match ran {
        Ok(written) => written.map(|()| 0),
        Err(refused) => {
            writeln!(err, "pinax: {refused}")?;
            Ok(refused.exit_status())
        }
    }
}

/// The unlock `--unlock` runs, from the key file `named` when one is given: under the unlock lock (after another
/// command's unlock, never during it), each step it says printed, then its last line, `unlocked` (`clone --key-file`
/// runs it too).
pub(super) fn unlocked(
    named: Option<&Path>,
    cx: &Context<'_>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<io::Result<()>, Refusal> {
    let _held = cx.unlock().take_turn(err)?;
    unlock(named.map(|f| key_file(f, cx)).as_deref(), cx, out, err)?;
    Ok(writeln!(out, "{UNLOCKED}"))
}

/// The key file `--key-file` names: `~` expanded, read from the working directory.
fn key_file(named: &Path, cx: &Context<'_>) -> PathBuf {
    cx.cwd.join(expand_user(named, cx.home))
}

/// The unlock, each step it says printed as it goes (a key replaced on stderr, the rest on stdout).
pub(super) fn unlock(
    key_file: Option<&Path>,
    cx: &Context<'_>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), Refusal> {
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

/// Prints `state` as text (`state: <name>[ (<detail>)]`, then `remedy: <remedy>` when there is one) or as JSON, and
/// with the deep check's `findings`, each on stderr (in the document with `--json`) or the clean line: exit 1 with
/// any.
fn status(
    args: &EncryptArgs,
    state: &CryptState,
    findings: Option<Vec<String>>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<u8> {
    let code = u8::from(findings.as_ref().is_some_and(|f| !f.is_empty()));
    let status = Status {
        state: state.name(),
        detail: state.detail(),
        remedy: state.remedy().map(|r| r.to_string()),
        hooks: state.hooks(),
        findings,
    };
    if args.json {
        writeln!(out, "{}", json::dumps(&status))?;
        return Ok(code);
    }
    match status.detail.as_str() {
        detail if detail == status.state => writeln!(out, "state: {}", status.state)?,
        detail => writeln!(out, "state: {} ({detail})", status.state)?,
    }
    if let Some(remedy) = &status.remedy {
        writeln!(out, "remedy: {remedy}")?;
    }
    match &status.findings {
        Some(found) if found.is_empty() => writeln!(out, "{CLEAN}")?,
        Some(found) => found.iter().try_for_each(|f| writeln!(err, "{f}"))?,
        None => {}
    }
    Ok(code)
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
            deep: false,
            json,
            key_file: None,
        };
        let code = super::status(&args, state, None, &mut out, &mut Vec::new()).expect("written");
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
