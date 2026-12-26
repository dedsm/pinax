use std::collections::BTreeSet;
use std::io::Write;

use pinax_encryption::refusal::CommandClass;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_meetings::evidence::{Request, listing, prepend};
use pinax_meetings::sensitive::set;
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_views::evidence::EvidenceList;

use super::meet::head;
use super::{Context, Ran, apply, json};

#[derive(Debug, clap::Args)]
pub struct EvidenceArgs {
    /// [<person>] "<what happened, impact>": a first word naming a person page is the subject, else it is you.
    pub words: Vec<String>,
    /// A page the line points at.
    #[arg(long, value_name = "REF")]
    pub page: Option<String>,
    /// The person it came from.
    #[arg(long = "from", value_name = "PERSON")]
    pub from_: Option<String>,
    /// The line's date (default: today).
    #[arg(long, value_name = "YYYY-MM-DD|today")]
    pub date: Option<String>,
    /// Read only: the subject's evidence lines, newest first.
    #[arg(long)]
    pub list: bool,
    /// With --list: the document (pinax.evidence/1).
    #[arg(long)]
    pub json: bool,
}

impl EvidenceArgs {
    pub fn never_asks(&self) -> bool {
        self.json
    }

    pub fn class(&self) -> CommandClass {
        match self.list {
            true if self.json => CommandClass::ContractRead,
            true => CommandClass::PageReader,
            false => CommandClass::Writer,
        }
    }
}

fn usage(why: &str) -> Refusal {
    Refusal::new(RefusalCode::BadValue, why)
}

pub fn run(args: &EvidenceArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    if args.json && !args.list {
        return Err(usage("--json goes with --list: pinax evidence [<person>] --list --json").into());
    }
    if args.list {
        if args.page.is_some() || args.from_.is_some() || args.date.is_some() || args.words.len() > 1 {
            return Err(usage("--list reads one subject's evidence: pinax evidence [<person>] --list [--json]").into());
        }
        cx.meetings()?;
        return list(args, cx, out);
    }
    cx.meetings()?;
    let listed = cx.universe.files();
    let pages = store_pages(&listed, cx.files);
    let request = Request {
        words: &args.words,
        page: args.page.as_deref(),
        from: args.from_.as_deref(),
        date: args.date.as_deref(),
    };
    let (path, text) = prepend(&request, &pages, &listed, &|named| cx.page(named), cx.clock.today())?;
    apply(cx, [(&path, text.as_str())])?;
    writeln!(out, "{path}")?;
    Ok(0)
}

fn list(args: &EvidenceArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let (made, head) = head(cx);
    let readable = !args.json || head.readable();
    let pages = if readable { store_pages(&cx.universe.files(), cx.files) } else { Vec::new() };
    let index = RefIndex::of(&pages);
    let view = if readable {
        Some(EvidenceList { listing: listing(&pages, &index, args.words.first().map(String::as_str))? })
    } else {
        None
    };
    if !args.json {
        out.write_all(view.as_ref().map(EvidenceList::text).unwrap_or_default().as_bytes())?;
        return Ok(0);
    }
    let sensitive: BTreeSet<RelPath> = set(&pages).into_keys().collect();
    let doc = EvidenceList::document(view.as_ref(), made, head, &|p| sensitive.contains(p));
    writeln!(out, "{}", json::dumps(&doc))?;
    Ok(0)
}
