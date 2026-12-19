//! `pinax capture TEXT [--text --title --about --from]` (brain.py's `cmd_capture` without `--commit`, `--drop` and
//! `--module`). The files and their bytes are the Capture context's (`pinax_capture::capture`); here the arguments
//! are checked in brain's order, the text is read (from stdin for `-`), the page `--about` names is resolved, and the
//! file is written when nothing is at its path yet: `<path> ← entry <id> (<n> pending)` for an inbox capture,
//! `wrote <path> (<n> bytes)` for a named raw file.

use std::io::{self, Read, Write};

use pinax_capture::capture::{self, Capture, FromView, Text, Title};
use pinax_capture::inbox::pending;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_pages::page::PageRef;

use super::Context;
use crate::args::CaptureArgs;

/// Runs `capture` with `args`.
pub fn run(args: &CaptureArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let planned = plan(args, cx).and_then(|c| c.taken(cx.files).map_or(Ok(c), Err));
    let capture = match planned {
        Ok(capture) => capture,
        Err(refusal) => {
            writeln!(err, "pinax: {refusal}")?;
            return Ok(refusal.exit_status());
        }
    };
    if let Err(why) = cx.writer.write(capture.path(), capture.content().as_bytes()) {
        writeln!(err, "pinax: {}: cannot be written ({why})", capture.path())?;
        return Ok(1);
    }
    match &capture {
        Capture::Inbox { path, id, .. } => {
            writeln!(out, "{path} ← entry {id} ({} pending)", pending(&cx.universe.files()))?;
        }
        Capture::Named { path, content } => writeln!(out, "wrote {path} ({} bytes)", content.len())?,
    }
    Ok(0)
}

/// The file to write, or why there is none, each argument checked in brain's order.
fn plan(args: &CaptureArgs, cx: &Context<'_>) -> Result<Capture, Refusal> {
    // An empty argument beside --text is none, as brain tests it for truth.
    let given = match (args.text.as_deref(), args.text_option.as_deref()) {
        (Some(argument), Some(_)) if !argument.is_empty() => {
            return Err(Refusal::new(RefusalCode::BadValue, "give the text once: as the argument or as --text"));
        }
        (_, Some(text)) | (Some(text), None) => text,
        (None, None) => {
            return Err(Refusal::new(
                RefusalCode::MissingArgument,
                "nothing to capture: give the text (or '-' to read stdin)",
            ));
        }
    };
    let text = Text::new(if given == "-" { stdin()? } else { given.to_owned() })?;
    // An empty --about is none, and so is an empty --from beside --title, as brain tests them for truth; an empty
    // --from on an inbox capture is refused, as brain checks it against its grammar whenever it is given.
    let about = args.about.as_deref().filter(|a| !a.is_empty());
    let link = || -> Result<Option<PageRef>, Refusal> {
        about.map(|named| Ok(capture::about(&cx.page(named)?, &cx.universe.files()))).transpose()
    };
    if let Some(title) = &args.title {
        if !title.is_empty() && args.from.as_deref().is_some_and(|f| !f.is_empty()) {
            return Err(Refusal::new(
                RefusalCode::BadValue,
                "--item and --from go with an inbox capture, not a named raw file",
            ));
        }
        let title = Title::new(title)?;
        return Ok(capture::named(cx.clock.today(), &text, link()?.as_ref(), &title));
    }
    let from = args.from.as_deref().map(FromView::new).transpose()?;
    Ok(capture::inbox(cx.clock.now(), &text, link()?.as_ref(), from.as_ref()))
}

/// The text on stdin.
fn stdin() -> Result<String, Refusal> {
    let mut text = String::new();
    io::stdin()
        .read_to_string(&mut text)
        .map_err(|e| Refusal::new(RefusalCode::BadValue, format!("cannot read the text from stdin ({e})")))?;
    Ok(text)
}
