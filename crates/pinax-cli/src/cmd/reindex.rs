use std::io::{self, Write};

use pinax_encryption::refusal::CommandClass;
use pinax_kernel::refusal::Refusal;
use pinax_links::generated::{Catalog, INDEX, Reindex, Unreadable, reindex};

use pinax_commits::reindex_staged::reindex_staged;

use super::{Context, Ran, Stop, generated_files, unreadable};

#[derive(Debug, clap::Args)]
pub struct ReindexArgs {
    /// Write nothing: exit 1, naming the stale files, when reindex would change any.
    #[arg(long)]
    pub check: bool,
    /// Regenerate from the staged tree and stage the result, as every commit of Pinax's does: other sessions' unsaved
    /// pages stay out.
    #[arg(long)]
    pub staged: bool,
}

impl ReindexArgs {
    pub fn class(&self) -> CommandClass {
        if self.check && !self.staged { CommandClass::PageReader } else { CommandClass::Writer }
    }
}

pub fn run(args: &ReindexArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    if args.staged {
        reindex_staged(&generated_files(cx), cx.git, cx.files, cx.writer)?;
        return Ok(0);
    }
    let outcome = computed(cx)?;
    if args.check {
        return check(&outcome, out, err);
    }
    write(&outcome, cx, out, err)?;
    Ok(0)
}

pub(super) fn computed(cx: &Context<'_>) -> Result<Reindex, Refusal> {
    let providers = generated_files(cx);
    let refuse = |Unreadable { path, error }: Unreadable| unreadable(&path, error);
    let catalog = Catalog::read(&cx.universe.files(), cx.files).map_err(refuse)?;
    reindex(&catalog, cx.files, &providers).map_err(refuse)
}

fn check(outcome: &Reindex, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let stale = outcome.stale();
    if stale.is_empty() {
        writeln!(out, "index.md is up to date")?;
        return Ok(0);
    }
    writeln!(err, "pinax reindex --check: {} stale (run `pinax reindex`)", stale.join(", "))?;
    Ok(1)
}

pub(super) fn write(outcome: &Reindex, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Result<(), Stop> {
    let writes = std::iter::once((&INDEX, &outcome.index, format!("reindexed {INDEX}")))
        .chain(outcome.refreshed.iter().map(|r| (&r.path, &r.text, r.said.clone())));
    for (path, text, said) in writes {
        super::write(cx, path, text)?;
        writeln!(out, "{said}")?;
    }
    note_missing_summaries(&outcome.missing_summary, err)?;
    Ok(())
}

fn note_missing_summaries(missing: &[String], err: &mut dyn Write) -> io::Result<()> {
    if missing.is_empty() {
        return Ok(());
    }
    let mut slugs: Vec<&str> = missing.iter().map(String::as_str).collect();
    slugs.sort_unstable();
    slugs.dedup();
    writeln!(err, "note: {} page(s) have no 'summary' (used title as fallback): {}", missing.len(), slugs.join(", "))
}
