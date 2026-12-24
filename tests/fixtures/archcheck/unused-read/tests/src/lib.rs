//! The planted black-box harness: it drives the binary as a program, in a directory it makes.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The binary under test.
pub fn bin() -> PathBuf {
    std::env::var_os("PINAX_BIN").map(PathBuf::from).unwrap_or_default()
}

/// The binary, run in `dir`, which is made first.
pub fn run(dir: &Path) -> std::io::Result<Output> {
    std::fs::create_dir_all(dir)?;
    Command::new(bin()).current_dir(dir).output()
}
