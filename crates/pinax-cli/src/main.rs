//! The pinax command: the composition root, where every context meets its adapters.

mod args;
mod cmd;
mod root;

use std::process::ExitCode;

fn main() -> ExitCode {
    // A usage error is clap's: its message on stderr, exit 2.
    root::run(args::Invocation::parse())
}
// perf probe: a crate's source changes, its dependencies do not (reverted next)
