//! `pinax rotate-log [--threshold --keep --force]` (brain.py's `cmd_rotate_log`). The rotation and what it says are
//! the Capture context's (`pinax_capture::rotate`); here it is computed, its files written, archives first, and what
//! it says printed. It commits nothing.

use std::io::{self, Write};

use pinax_capture::rotate::{Limits, Rotation, Unread, rotate};

use super::{Context, unreadable};
use crate::args::RotateLogArgs;

/// Runs `rotate-log` with `args`.
pub fn run(args: &RotateLogArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let limits = Limits { threshold: args.threshold, keep: args.keep, force: args.force };
    let rotation = match rotate(cx.files, limits) {
        Ok(rotation) => rotation,
        Err(Unread { path, error }) => {
            let refusal = unreadable(&path, error);
            writeln!(err, "pinax: {refusal}")?;
            return Ok(refusal.exit_status());
        }
    };
    if let Rotation::Rotated(rotated) = &rotation {
        for (path, text) in &rotated.writes {
            if let Err(why) = cx.writer.write(path, text.as_bytes()) {
                writeln!(err, "pinax: {path}: cannot be written ({why})")?;
                return Ok(1);
            }
        }
    }
    writeln!(out, "{rotation}")?;
    Ok(0)
}
