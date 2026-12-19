//! `pinax rotate-log [--threshold --keep --force]` (brain.py's `cmd_rotate_log`). The rotation and what it says are
//! the Capture context's (`pinax_capture::rotate`); here it is computed, its files written, archives first, and what
//! it says printed. It commits nothing.

use std::io::Write;

use pinax_capture::rotate::{Limits, Rotation, Unread, rotate};

use super::{Context, Ran, apply, unreadable};
use crate::args::RotateLogArgs;

/// Runs `rotate-log` with `args`.
pub fn run(args: &RotateLogArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let limits = Limits { threshold: args.threshold, keep: args.keep, force: args.force };
    let rotation = rotate(cx.files, limits).map_err(|Unread { path, error }| unreadable(&path, error))?;
    if let Rotation::Rotated(rotated) = &rotation {
        apply(cx, rotated.writes.iter().map(|(path, text)| (path, text.as_str())))?;
    }
    writeln!(out, "{rotation}")?;
    Ok(0)
}
