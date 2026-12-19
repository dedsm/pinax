//! `pinax log [MSG] [--for P]` (brain.py's `cmd_log` and `_append_log_entry`). The entry, where it goes and a page's
//! slice are the Capture context's (`pinax_capture::log`); here the page `--for` names is resolved and its slice
//! printed, or log.md is read, the entry put in and the file written, and the entry printed.

use std::io::{self, Write};

use pinax_capture::log::{self, Message};
use pinax_kernel::refusal::Refusal;
use pinax_kernel::store::ReadError;

use super::{Context, unreadable};
use crate::args::LogArgs;

/// Runs `log` with `args`.
pub fn run(args: &LogArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    match args.page() {
        Some(named) => slice(named, cx, out, err),
        None => add(args.message.as_deref().unwrap_or_default(), cx, out, err),
    }
}

/// Prints the slice of the log of the page `named` names.
fn slice(named: &str, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let page = match cx.page(named) {
        Ok(page) => page,
        Err(refusal) => return refuse(&refusal, err),
    };
    let hits = log::entries_for(&page, &cx.universe.files(), cx.files);
    if hits.is_empty() {
        writeln!(out, "{}", log::no_entries(&page))?;
    }
    for hit in hits {
        writeln!(out, "{hit}")?;
    }
    Ok(0)
}

/// Puts the entry `message` makes today into log.md, and prints it.
fn add(message: &str, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let message = match Message::new(message) {
        Ok(message) => message,
        Err(refusal) => return refuse(&refusal, err),
    };
    let path = log::path();
    let old = match cx.files.read_text(&path) {
        Ok(text) => Some(text),
        Err(ReadError::Missing) => None,
        Err(error) => return refuse(&unreadable(&path, error), err),
    };
    let entry = log::entry(cx.clock.today(), &message);
    if let Err(why) = cx.writer.write(&path, log::insert(old.as_deref(), &entry).as_bytes()) {
        writeln!(err, "pinax: {path}: cannot be written ({why})")?;
        return Ok(1);
    }
    writeln!(out, "{entry}")?;
    Ok(0)
}

/// Says `refusal` and gives its exit status.
fn refuse(refusal: &Refusal, err: &mut dyn Write) -> io::Result<u8> {
    writeln!(err, "pinax: {refusal}")?;
    Ok(refusal.exit_status())
}
