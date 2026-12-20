//! `pinax rotate-log [--threshold --keep --force]` (brain.py's `cmd_rotate_log`): commits nothing.

use std::io::Write;

use pinax_capture::rotate::{Limits, Rotation, Unread, rotate};

use super::{Context, Ran, apply, unreadable};
use crate::args::RotateLogArgs;

pub fn run(args: &RotateLogArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let limits = Limits { threshold: args.threshold, keep: args.keep, force: args.force };
    let rotation = rotate(cx.files, limits).map_err(|Unread { path, error }| unreadable(&path, error))?;
    if let Rotation::Rotated(rotated) = &rotation {
        apply(cx, rotated.writes.iter().map(|(path, text)| (path, text.as_str())))?;
    }
    writeln!(out, "{rotation}")?;
    Ok(0)
}
