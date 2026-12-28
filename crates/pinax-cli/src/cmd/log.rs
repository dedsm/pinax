use std::io::Write;

use pinax_capture::log::{self, Message};
use pinax_encryption::refusal::CommandClass;
use pinax_kernel::store::{ReadError, log_path};

use super::{Context, Ran, unreadable, write};

#[derive(Debug, clap::Args)]
pub struct LogArgs {
    /// The entry: `- <today> — MESSAGE`.
    pub message: Option<String>,
    /// List the entries of log.md and its archives that link to PAGE (a slug or a path) instead of writing one.
    #[arg(long = "for", value_name = "PAGE")]
    pub for_page: Option<String>,
}

impl LogArgs {
    pub fn page(&self) -> Option<&str> {
        self.for_page.as_deref().filter(|page| !page.is_empty())
    }

    pub fn class(&self) -> CommandClass {
        if self.page().is_some() { CommandClass::PageReader } else { CommandClass::Writer }
    }
}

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
    let old = match cx.files.read_text_anew(&path) {
        Ok(text) => Some(text),
        Err(ReadError::Missing) => None,
        Err(error) => return Err(unreadable(&path, error).into()),
    };
    let entry = log::entry(cx.clock.today(), &message);
    write(cx, &path, &log::insert(old.as_deref(), &entry))?;
    writeln!(out, "{entry}")?;
    Ok(0)
}
