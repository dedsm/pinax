//! The pinax command: the composition root, where every context meets its adapters.

use clap::Parser;

/// A local-first second brain that coding agents keep.
#[derive(Parser)]
#[command(name = "pinax", version)]
struct Cli {}

fn main() {
    Cli::parse();
}
