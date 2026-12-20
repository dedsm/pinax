//! `pinax version` (brain.py's `cmd_version`): the CLI's store format beside the store's stamp; `--stamp` writes it.

use std::io::Write;

use pinax_lifecycle::stamp;
use pinax_lifecycle::version::{STAMP, VersionReport};

use super::{Context, Ran, Stop};
use crate::args::VersionArgs;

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
