mod args;
mod cmd;
mod root;

use std::process::ExitCode;

fn main() -> ExitCode {
    root::run(args::Invocation::parse())
}
