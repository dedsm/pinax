#![cfg_attr(test, allow(clippy::too_many_lines))]

pub mod launchd;
pub mod systemd;

use std::ffi::OsStr;
use std::time::Duration;

use pinax_exec::run::{Command, RunOutcome};
use pinax_exec::tool::Tool;

const ANSWERS_WITHIN: Duration = Duration::from_secs(30);

fn asked<S: AsRef<OsStr>>(tool: &Tool, args: &[S]) -> RunOutcome {
    Command::new(tool.program()).args(args).timeout(ANSWERS_WITHIN).run()
}

fn done(ran: &RunOutcome) -> Result<(), String> {
    ran.detail().map_or(Ok(()), |why| Err(why.to_owned()))
}
