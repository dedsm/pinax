//! The verbs, each a function over the values the root chose for it (the clock, later the store and the contexts'
//! adapters), writing to the output it is given.

mod today;

use std::io::{self, Write};

use pinax_kernel::clock::Clock;

use crate::args::Command;

/// Runs `command`, writing what it prints to `out`.
pub fn run(command: &Command, clock: &dyn Clock, out: &mut dyn Write) -> io::Result<()> {
    match command {
        Command::Today => today::run(clock, out),
    }
}
