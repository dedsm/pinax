//! The planted composition root: it reads every context and adapter through their surfaces, and the environment.

mod args;
mod cmd;

use std::process::ExitCode;

fn main() -> ExitCode {
    cmd::run(&args::store())
}
