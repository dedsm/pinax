use std::io::{self, Read, Write};

use pinax_capture::capture::{self, Capture, Item, Text, Title};
use pinax_capture::inbox::pending;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_pages::page::PageRef;
use pinax_pages::resolve::store_pages;
use pinax_tasks::read::project_page;

use super::{Context, Ran, write};

#[derive(Debug, clap::Args)]
pub struct CaptureArgs {
    /// The capture, or '-' to read stdin.
    pub text: Option<String>,
    /// The capture as an option (for a caller that cannot use stdin).
    #[arg(long = "text", id = "text_option", value_name = "TEXT")]
    pub text_option: Option<String>,
    /// Write raw/YYYY-MM-DD-SLUG.md instead of an inbox capture (a source file a digest may pin; --about is its only
    /// other option).
    #[arg(long, value_name = "SLUG")]
    pub title: Option<String>,
    /// The page the capture is about: written as `about: [[<page>]]`.
    #[arg(long, value_name = "REF")]
    pub about: Option<String>,
    /// The item it is about (a path, task:<id>, …); a task's page is what it is about when --about
    /// is not given.
    #[arg(long, value_name = "ITEM")]
    pub item: Option<String>,
}

pub fn run(args: &CaptureArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let capture = plan(args, cx).and_then(|c| c.taken(cx.files).map_or(Ok(c), Err))?;
    write(cx, capture.path(), capture.content())?;
    match &capture {
        Capture::Inbox { path, id, .. } => {
            writeln!(out, "{path} ← entry {id} ({} pending)", pending(&cx.universe.files()))?;
        }
        Capture::Named { path, content } => writeln!(out, "wrote {path} ({} bytes)", content.len())?,
    }
    Ok(0)
}

fn plan(args: &CaptureArgs, cx: &Context<'_>) -> Result<Capture, Refusal> {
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
    let about = args.about.as_deref().filter(|a| !a.is_empty());
    let link = || -> Result<Option<PageRef>, Refusal> {
        about.map(|named| Ok(capture::about(&cx.page(named)?, &cx.universe.files()))).transpose()
    };
    let given = |value: &Option<String>| value.as_deref().is_some_and(|v| !v.is_empty());
    if let Some(title) = &args.title {
        if !title.is_empty() && given(&args.item) {
            return Err(Refusal::new(RefusalCode::BadValue, "--item goes with an inbox capture, not a named raw file"));
        }
        let title = Title::new(title)?;
        return Ok(capture::named(cx.clock.today(), &text, link()?.as_ref(), &title));
    }
    let item = args.item.as_deref().map(Item::new).transpose()?;
    let link = match (link()?, &item) {
        (None, Some(item)) => {
            let files = cx.universe.files();
            project_page(item.as_str(), || cx.task_read(), || store_pages(&files, cx.files))
                .map(|page| capture::about(&page, &files))
        }
        (link, _) => link,
    };
    Ok(capture::inbox(cx.clock.now(), &text, link.as_ref(), item.as_ref()))
}

fn stdin() -> Result<String, Refusal> {
    let mut text = String::new();
    io::stdin()
        .read_to_string(&mut text)
        .map_err(|e| Refusal::new(RefusalCode::BadValue, format!("cannot read the text from stdin ({e})")))?;
    Ok(text)
}
