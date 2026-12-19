//! `pinax hook NAME [args]` (brain.py 12560–12729: the four `_hook_*` and `cmd_hook`): what a shim runs. The root
//! has already made the repository git runs it in the store. pre-commit regenerates the generated files from the
//! staged tree in silence (only in an unlocked store, or one with no repository: a locked one cannot encrypt), a
//! failure of its own never the verdict, then runs the commit gate (`check --staged`); commit-msg is
//! `check --commit-msg`; pre-push is `check --pre-push`; post-commit pushes the branch (the Commits context's
//! `post_commit`), then warms the activity cache as `hooks.warm` says, and never fails.

use std::ffi::OsStr;
use std::io::{self, Write};

use pinax_commits::hooks::Hook;
use pinax_commits::post_commit::{self, push, pushes};
use pinax_commits::reindex_staged::reindex_staged;
use pinax_config::resolved;
use pinax_config::validate::BuiltinFields;
use pinax_config::value::Value;
use pinax_encryption::state::CryptState;
use pinax_exec::run::Command;
use pinax_pages::fields;

use super::{Context, activity, check, encrypted, generated_files};
use crate::args::{ActivityArgs, CheckArgs, HookArgs};

/// The machine key that says how post-commit warms the activity cache.
const WARM: &str = "hooks.warm";

/// Runs the hook `args` names, with git's arguments; its exit status.
pub fn run(args: &HookArgs, cx: &Context<'_>, err: &mut dyn Write) -> io::Result<u8> {
    let hook = match Hook::parse(&args.name) {
        Ok(hook) => hook,
        Err(refused) => {
            writeln!(err, "pinax: {refused}")?;
            return Ok(refused.exit_status());
        }
    };
    let gate =
        |commit_msg, pre_push| CheckArgs { paths: Vec::new(), staged: false, strict: false, commit_msg, pre_push };
    match hook {
        Hook::PreCommit => {
            let state = cx.crypt_state_without_hooks();
            if matches!(state, CryptState::Unlocked | CryptState::Off) {
                // The gate below still judges the tree: a regeneration that fails is not its verdict.
                let encrypted = encrypted(&state);
                let _ = reindex_staged(&generated_files(), cx.git, cx.files, cx.writer, &encrypted);
            }
            check::run(&CheckArgs { staged: true, ..gate(None, None) }, cx, err)
        }
        Hook::CommitMsg => match args.rest.first() {
            None => {
                writeln!(err, "error: the commit-msg hook needs the message file")?;
                Ok(1)
            }
            Some(file) => check::run(&gate(Some(file.into()), None), cx, err),
        },
        Hook::PrePush => {
            let remote = args.rest.first().cloned().unwrap_or_else(|| "origin".to_owned());
            let url = args.rest.get(1).cloned().unwrap_or_default();
            check::run(&gate(None, Some(vec![remote, url])), cx, err)
        }
        Hook::PostCommit => {
            if !post_commit::runs(cx.autopush) {
                return Ok(0);
            }
            if pushes(cx.autopush, cx.hook_push) {
                // What the push says is shown; a message that cannot be written changes nothing about the commit.
                push(cx.git, &mut |said| drop(writeln!(err, "{said}")));
            }
            warm(cx);
            Ok(0)
        }
    }
}

/// Warms the activity cache as `hooks.warm` says: `detach` (the default) starts `pinax activity --warm` on the store
/// and leaves it running; `inline` warms it before returning; `off` does nothing. Silent either way: the commit is
/// done.
fn warm(cx: &Context<'_>) {
    let builtin: Vec<&str> = fields::names().collect();
    let mode = resolved::load(cx.files, cx.machine, cx.store, BuiltinFields(&builtin))
        .ok()
        .and_then(|config| match config.value(WARM) {
            Value::Str(mode) => Some(mode.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "detach".to_owned());
    match mode.as_str() {
        "off" => {}
        "inline" => {
            let mut sink = io::sink();
            let _ = activity::run(&ActivityArgs { warm: true, json: false }, cx, &mut sink, &mut io::sink());
        }
        _ => {
            if let Ok(exe) = cx.exe {
                let store = [OsStr::new("--store"), cx.store.as_os_str()];
                // A warm that cannot start leaves the cache to the next reader, which builds it.
                let _ = Command::new(exe).args(store).args(["activity", "--warm"]).detach();
            }
        }
    }
}
