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
