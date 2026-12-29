#![cfg_attr(test, allow(clippy::too_many_lines))]

mod args;
mod cmd;
mod root;

use std::process::ExitCode;

use clap::CommandFactory;

pub fn run() -> ExitCode {
    root::run(args::Invocation::parse())
}

pub fn command_line() -> clap::Command {
    args::Cli::command()
}
