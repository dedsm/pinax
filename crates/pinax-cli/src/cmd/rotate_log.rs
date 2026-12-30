use std::io::Write;

use pinax_capture::rotate::{KEEP_ENTRIES, Limits, MAX_LINES, Rotation, Unread, rotate};
use pinax_kernel::store::log_path;

use super::{Context, Ran, apply, unreadable};

#[derive(Debug, clap::Args)]
pub struct RotateLogArgs {
    /// Rotate only when log.md is longer than LINES.
    #[arg(long, value_name = "LINES", default_value_t = MAX_LINES)]
    pub threshold: usize,
    /// The newest entries to keep in log.md.
    #[arg(long, value_name = "N", default_value_t = KEEP_ENTRIES)]
    pub keep: usize,
    /// Rotate even within the threshold.
    #[arg(long)]
    pub force: bool,
}

pub fn run(args: &RotateLogArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let limits = Limits { threshold: args.threshold, keep: args.keep, force: args.force };
    let rotation = rotate(cx.files, limits).map_err(|Unread { path, error }| unreadable(&path, error))?;
    if let Rotation::Rotated(rotated) = &rotation {
        let log = log_path();
        let archives = rotated.archives.iter().map(|archive| (&archive.path, archive.now.as_str()));
        apply(cx, archives.chain([(&log, rotated.log.as_str())]))?;
    }
    writeln!(out, "{rotation}")?;
    Ok(0)
}
