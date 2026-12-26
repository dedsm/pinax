use std::io::{self, Write};
use std::path::{Path, PathBuf};

use pinax_encryption::keys::verify_key;
use pinax_encryption::lock::lock;
use pinax_encryption::refusal::without_git;
use pinax_encryption::repoint::repoint;
use pinax_encryption::state::CryptState;
use pinax_gate::deep::deep;
use pinax_gate::ports::StagedTree;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use serde::Serialize;

use super::{Context, Ran, Stop, install_hooks, json};
use crate::args::EncryptArgs;
use crate::root::expand_user;

#[derive(Serialize)]
struct Status {
    state: &'static str,
    detail: String,
    remedy: Option<String>,
    hooks: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    findings: Option<Vec<String>>,
}

const UNLOCKED: &str = "unlocked";

const CLEAN: &str = "deep: every blob is ciphertext that decrypts or a fixed file, every message is generated";

pub fn run(args: &EncryptArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let reports = !(args.unlock || args.lock || args.verify_key || args.repoint);
    if !reports && let Some(refusal) = without_git(cx.repo) {
        return Err(refusal.into());
    }
    if args.unlock {
        unlocked(args.key_file.as_deref(), cx, out, err)?;
        return Ok(0);
    }
    let modifier = if args.key_file.is_some() {
        Some("--key-file goes with --unlock")
    } else if args.json && !args.status && !args.deep {
        Some("--json goes with --status or --deep")
    } else {
        None
    };
    match modifier {
        Some(why) => return Err(Refusal::new(RefusalCode::BadValue, why).into()),
        None if args.lock => {
            writeln!(out, "{}", lock(&cx.crypt_state_without_hooks(), cx.repo, cx.gitcrypt, cx.tasks)?)?
        }
        None if args.verify_key => {
            let mut written = Ok(());
            verify_key(cx.repo, cx.files, cx.gitcrypt, cx.keyring, &mut |verified| {
                if written.is_ok() {
                    written = writeln!(out, "{verified}");
                }
            })?;
            written?;
        }
        None if args.repoint => {
            if let Some(repointed) = repoint(cx.repo, cx.gitcrypt)? {
                writeln!(out, "{repointed}")?;
            }
        }
        None if args.deep => {
            let state = cx.crypt_state();
            let store = cx.store.display().to_string();
            let found = deep(&state, &store, cx.git, || StagedTree::attribute_sources(cx.git), cx.attr_source_set);
            return Ok(status(args, &state, Some(found), out, err)?);
        }
        None => return Ok(status(args, &cx.crypt_state(), None, out, err)?),
    }
    Ok(0)
}

pub(super) fn unlocked(
    named: Option<&Path>,
    cx: &Context<'_>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), Stop> {
    let _held = cx.unlock().take_turn(err)?;
    unlock(named.map(|f| key_file(f, cx)).as_deref(), cx, out, err)?;
    writeln!(out, "{UNLOCKED}")?;
    Ok(())
}

fn key_file(named: &Path, cx: &Context<'_>) -> PathBuf {
    cx.cwd.join(expand_user(named, cx.home))
}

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
    fn the_json_has_its_published_shape() {
        assert_eq!(
            status(&CryptState::Off, true),
            "{\n  \"state\": \"off\",\n  \"detail\": \"not a git repository\",\n  \"remedy\": null,\n  \"hooks\": \
             true\n}\n"
        );
        let locked = CryptState::Locked(Locked { cause: Cause::NoKey, hooks: false });
        assert!(status(&locked, true).contains("\"hooks\": false"));
    }
}
