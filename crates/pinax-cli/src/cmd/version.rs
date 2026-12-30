use std::io::Write;

use pinax_encryption::refusal::CommandClass;
use pinax_lifecycle::stamp;
use pinax_lifecycle::tasks_move::may_stamp;
use pinax_lifecycle::version::{STAMP, VersionReport, store_version};

use super::{Context, Ran, Stop};

#[derive(Debug, clap::Args)]
pub struct VersionArgs {
    /// Write the stamp: .pinax-version, at the format this CLI writes.
    #[arg(long)]
    pub stamp: bool,
}

impl VersionArgs {
    pub fn class(&self) -> CommandClass {
        if self.stamp { CommandClass::Writer } else { CommandClass::Other }
    }
}

pub fn run(args: &VersionArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    if args.stamp {
        may_stamp(&store_version(cx.files), cx.old_tasks)?;
        stamp::write(cx.writer).map_err(|why| Stop::unwritten(STAMP, "written", &why))?;
        writeln!(out, "{}", stamp::stamped_line())?;
        return Ok(0);
    }
    let report = VersionReport::read(cx.files);
    writeln!(out, "{report}")?;
    Ok(if report.current() { 0 } else { 1 })
}
