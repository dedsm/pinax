//! The verbs, each a function over the values the root chose for it (the clock, the store and its files, the
//! machine's configuration, later the contexts' adapters), writing to the output it is given and returning the run's
//! exit status.

mod config;
mod json;
mod today;
mod version;

use std::io::{self, Write};
use std::path::Path;

use pinax_config::ports::MachineConfig;
use pinax_kernel::clock::Clock;
use pinax_kernel::store::StoreFiles;

use crate::args::Command;

/// What the root chose for a verb.
pub struct Context<'a> {
    /// The clock the run is on.
    pub clock: &'a dyn Clock,
    /// The run's store's path: absolute, as the root settled it.
    pub store: &'a Path,
    /// The files of the run's store.
    pub files: &'a dyn StoreFiles,
    /// This machine's configuration.
    pub machine: &'a dyn MachineConfig,
}

/// Runs `command`, writing what it prints to `out` and what it reports to `err`; its exit status.
pub fn run(command: &Command, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    match command {
        Command::Today => today::run(cx.clock, out).map(|()| 0),
        Command::Version => version::run(cx.files, out),
        Command::Config(args) => config::run(args, cx, out, err),
    }
}
