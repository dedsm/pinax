//! `pinax reindex [--check]` (brain.py's `cmd_reindex`, 3587–3612): index.md's generated region and the directories'
//! "Where they appear" column, rewritten from the pages. What to write is the Links context's (`generated::reindex`);
//! here the generated files this build provides are chosen, the result is written (or, with `--check`, named as
//! stale) and each step said. With `--staged` (the pre-commit hook's), the Commits context regenerates them from the
//! staged tree and stages them, in silence.

use std::io::{self, Write};

use pinax_kernel::refusal::Refusal;
use pinax_links::directory::DIRECTORIES;
use pinax_links::generated::{Catalog, GeneratedFile, INDEX, Reindex, Unreadable, reindex};

use pinax_commits::reindex_staged::reindex_staged;

use super::{Context, encrypted, unreadable};
use crate::args::ReindexArgs;

/// Runs `reindex` with `args`. Writing: `reindexed index.md`, then `refreshed …` for each generated file that changed,
/// and a note on stderr naming the pages listed without a summary; exit 0. `--check`: `index.md is up to date`, exit
/// 0, or the stale files on stderr, exit 1.
pub fn run(args: &ReindexArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    if args.staged {
        let encrypted = encrypted(&cx.crypt_state());
        return match reindex_staged(cx.git, cx.files, cx.writer, &encrypted) {
            Ok(()) => Ok(0),
            Err(refusal) => {
                writeln!(err, "pinax: {refusal}")?;
                Ok(refusal.exit_status())
            }
        };
    }
    let outcome = match computed(cx) {
        Ok(outcome) => outcome,
        Err(refusal) => {
            writeln!(err, "pinax: {refusal}")?;
            return Ok(refusal.exit_status());
        }
    };
    if args.check {
        return check(&outcome, out, err);
    }
    write(&outcome, cx, out, err)
}

/// What reindex would write, from the store's pages and the generated files this build provides.
pub(super) fn computed(cx: &Context<'_>) -> Result<Reindex, Refusal> {
    let providers: Vec<&dyn GeneratedFile> = DIRECTORIES.iter().map(|d| d as &dyn GeneratedFile).collect();
    let refuse = |Unreadable { path, error }: Unreadable| unreadable(&path, error);
    let catalog = Catalog::read(&cx.universe.files(), cx.files).map_err(refuse)?;
    reindex(&catalog, cx.files, &providers).map_err(refuse)
}

/// `--check`: whether anything is stale.
fn check(outcome: &Reindex, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let stale = outcome.stale();
    if stale.is_empty() {
        writeln!(out, "index.md is up to date")?;
        return Ok(0);
    }
    writeln!(err, "pinax reindex --check: {} stale (run `pinax reindex`)", stale.join(", "))?;
    Ok(1)
}

/// Writes index.md and each generated file that changed, saying so.
pub(super) fn write(outcome: &Reindex, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let writes = std::iter::once((&INDEX, &outcome.index, format!("reindexed {INDEX}")))
        .chain(outcome.refreshed.iter().map(|r| (&r.path, &r.text, r.said.clone())));
    for (path, text, said) in writes {
        if let Err(why) = cx.writer.write(path, text.as_bytes()) {
            writeln!(err, "pinax: {path}: cannot be written ({why})")?;
            return Ok(1);
        }
        writeln!(out, "{said}")?;
    }
    note_missing_summaries(&outcome.missing_summary, err)?;
    Ok(0)
}

/// The note naming the pages the index lists by their title, for want of a summary.
fn note_missing_summaries(missing: &[String], err: &mut dyn Write) -> io::Result<()> {
    if missing.is_empty() {
        return Ok(());
    }
    let mut slugs: Vec<&str> = missing.iter().map(String::as_str).collect();
    slugs.sort_unstable();
    slugs.dedup();
    writeln!(err, "note: {} page(s) have no 'summary' (used title as fallback): {}", missing.len(), slugs.join(", "))
}
