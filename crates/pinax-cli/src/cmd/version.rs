//! `pinax version`: the CLI's store format beside the store's stamp (brain.py's `cmd_version`), exit 0 only when
//! they are equal. It reads the stamp and writes nothing; `--stamp` (a writer) writes it instead, at the format the
//! CLI writes.

use std::io::Write;

use pinax_lifecycle::stamp;
use pinax_lifecycle::version::{STAMP, VersionReport};

use super::{Context, Ran, Stop};
use crate::args::VersionArgs;

/// Prints `cli v23, store <shown>` on a line of its own; 0 when the store is at the CLI's version, 1 otherwise. With
/// `--stamp`, writes the stamp and prints `stamped .pinax-version = v23`; a stamp that cannot be written stops it,
/// exit 1.
pub fn run(args: &VersionArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    if args.stamp {
        stamp::write(cx.writer).map_err(|why| Stop::unwritten(STAMP, "written", &why))?;
        writeln!(out, "{}", stamp::stamped_line())?;
        return Ok(0);
    }
    let report = VersionReport::read(cx.files);
    writeln!(out, "{report}")?;
    Ok(if report.current() { 0 } else { 1 })
}
