//! `pinax log [MSG] [--for P]` (brain.py's `cmd_log` and `_append_log_entry`).

use std::io::Write;

use pinax_capture::log::{self, Message};
use pinax_kernel::store::{ReadError, log_path};

use super::{Context, Ran, unreadable, write};
use crate::args::LogArgs;

pub fn run(args: &LogArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    match args.page() {
        Some(named) => slice(named, cx, out),
        None => add(args.message.as_deref().unwrap_or_default(), cx, out),
    }
}

fn slice(named: &str, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let page = cx.page(named)?;
    let hits = log::entries_for(&page, &cx.universe.files(), cx.files);
    if hits.is_empty() {
        writeln!(out, "{}", log::no_entries(&page))?;
    }
    for hit in hits {
        writeln!(out, "{hit}")?;
    }
    Ok(0)
}

fn add(message: &str, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let message = Message::new(message)?;
    let path = log_path();
    let old = match cx.files.read_text(&path) {
        Ok(text) => Some(text),
        Err(ReadError::Missing) => None,
        Err(error) => return Err(unreadable(&path, error).into()),
    };
    let entry = log::entry(cx.clock.today(), &message);
    write(cx, &path, &log::insert(old.as_deref(), &entry))?;
    writeln!(out, "{entry}")?;
    Ok(0)
}
