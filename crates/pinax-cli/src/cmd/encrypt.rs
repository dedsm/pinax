//! `pinax encrypt --status [--json]`: the store's crypt state, what it rests on and its remedy (brain.py's
//! `_encrypt_status`, less `--deep`, which is E23's). It exits 0 whatever the state: the state is its answer.

use std::io::{self, Write};

use pinax_encryption::state::CryptState;
use serde::Serialize;

use super::json;
use crate::args::EncryptArgs;

/// The `--json` document: brain's shape, uncontracted (the glossary's "Contracts").
#[derive(Serialize)]
struct Status {
    state: &'static str,
    detail: String,
    remedy: Option<String>,
    hooks: bool,
}

/// Prints `state` as text (`state: <name>[ (<detail>)]`, then `remedy: <remedy>` when there is one) or as JSON.
pub fn run(args: &EncryptArgs, state: &CryptState, out: &mut dyn Write) -> io::Result<u8> {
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
        let code = run(&EncryptArgs { status: true, json }, state, &mut out).expect("written");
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
