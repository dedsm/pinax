use std::ffi::OsStr;
use std::io::{self, Write};

use pinax_commits::hooks::{require, runs};
use pinax_commits::ports::Remote;
use pinax_commits::post_commit::{push, push_looked_at, pushes};
use pinax_config::value::Value;
use pinax_exec::run::Command;
use pinax_kernel::refusal::Refusal;

use super::activity::ActivityArgs;
use super::{Context, Ran, activity, check};

#[derive(Debug, clap::Args)]
pub struct HookArgs {
    /// pre-push.
    pub name: String,
    /// git's arguments to the hook: the remote and its URL.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub rest: Vec<String>,
}

const WARM: &str = "hooks.warm";

pub fn run(args: &HookArgs, cx: &Context<'_>, err: &mut dyn Write) -> Ran {
    runs(&args.name)?;
    let remote = args.rest.first().map_or("origin", String::as_str);
    let refused = check::push(remote, cx, err)?;
    for line in refused.way_back(&check::quoted(cx.store), cx.git.branch().as_deref()) {
        writeln!(err, "{line}")?;
    }
    Ok(u8::from(!refused.findings.is_empty()))
}

pub(super) fn after_a_commit(cx: &Context<'_>, err: &mut dyn Write) {
    sends(cx.git, cx.hook_push, err);
    warm(cx);
}

pub(super) fn after_a_change_of_tasks(cx: &Context<'_>, err: &mut dyn Write) {
    sends_looked_at(cx.git, require(cx.git), cx.hook_push, err);
}

pub(super) fn sends_looked_at(
    remote: &dyn Remote,
    look: Result<(), Refusal>,
    hook_push: Option<&str>,
    err: &mut dyn Write,
) {
    if pushes(hook_push) {
        push_looked_at(remote, look, &mut |said| drop(writeln!(err, "{said}")));
    }
}

pub(super) fn sends(remote: &dyn Remote, hook_push: Option<&str>, err: &mut dyn Write) {
    if pushes(hook_push) {
        push(remote, &mut |said| drop(writeln!(err, "{said}")));
    }
}

pub(super) fn warm(cx: &Context<'_>) {
    let mode = cx
        .config()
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
                let _ = Command::new(exe).args(store).args(["activity", "--warm"]).detach();
            }
        }
    }
}
