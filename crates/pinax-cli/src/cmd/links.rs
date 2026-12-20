//! `pinax links [--to P] [--strict] [--json]` (brain.py's `cmd_links`): the link lint, or a page's backlinks as text
//! or as pinax.links/1. The lint and the backlinks are the Links context's, the page's resolution the Pages
//! context's (`Context::page`), the view and its renderings the Views context's; here the store's state is read for
//! the document's head, and the outcome is printed with its exit status.

use std::io::Write;

use pinax_encryption::refusal::still_ciphertext;
use pinax_fs::store::{has_store, store_key};
use pinax_kernel::refusal::Refusal;
use pinax_lifecycle::version::store_version;
use pinax_links::lint::{LinkProblem, StillCiphertext, backlinks, lint};
use pinax_meetings::sensitive::set;
use pinax_pages::frontmatter::parse;
use pinax_pages::resolve::store_pages;
use pinax_views::head::{Made, Store, StoreHead};
use pinax_views::links::Backlinks;
use serde::Serialize;

use super::{Context, Ran, Stop, json};
use crate::args::LinksArgs;

/// The lint's `--json` document: brain's shape, uncontracted (the glossary's "Contracts").
#[derive(Serialize)]
struct Lint {
    errors: Vec<String>,
    warnings: Vec<String>,
}

/// Runs `links` with `args`.
pub fn run(args: &LinksArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    match args.page() {
        None => return lint_store(args, cx, out, err),
        Some(named) if args.json => document(named, cx, out)?,
        Some(named) => out.write_all(view(named, cx)?.text().as_bytes())?,
    }
    Ok(0)
}

/// The lint: warnings, then errors, on `err`, then their count, or `links ok`; or its JSON. 1 on errors, and on
/// warnings with `--strict`.
fn lint_store(args: &LinksArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let report = lint(&cx.universe.files(), cx.files).map_err(|StillCiphertext(path)| still_ciphertext(&path))?;
    let failed = !report.errors.is_empty() || (args.strict && !report.warnings.is_empty());
    if args.json {
        let said = |ps: &[LinkProblem]| ps.iter().map(ToString::to_string).collect();
        let doc = Lint { errors: said(&report.errors), warnings: said(&report.warnings) };
        writeln!(out, "{}", json::dumps(&doc))?;
        return Ok(u8::from(failed));
    }
    for warning in &report.warnings {
        writeln!(err, "warning: {warning}")?;
    }
    for error in &report.errors {
        writeln!(err, "error: {error}")?;
    }
    if !report.errors.is_empty() {
        writeln!(err, "pinax links: {} broken/ambiguous internal link(s)", report.errors.len())?;
    } else if report.warnings.is_empty() {
        writeln!(out, "links ok")?;
    }
    Ok(u8::from(failed))
}

/// The backlinks of the page `named` names.
fn view(named: &str, cx: &Context<'_>) -> Result<Backlinks, Refusal> {
    let to = cx.page(named)?;
    let page = cx.files.read_text(&to).ok().and_then(|text| parse(&text));
    let listed = cx.universe.files();
    let sensitive = set(&store_pages(&listed, cx.files));
    Ok(Backlinks::new(&to, page.as_ref(), &backlinks(&to, &listed, cx.files), &|p| sensitive.contains_key(p)))
}

/// pinax.links/1: the head, then the backlinks of the page `named` names when the store can be read.
fn document(named: &str, cx: &Context<'_>, out: &mut dyn Write) -> Result<(), Stop> {
    let now = cx.clock.now();
    let made = Made::at(now, cx.clock.utc_offset(now));
    let path = store_key(cx.store);
    let head = if has_store(cx.store) {
        let (state, version) = (cx.crypt_state(), store_version(cx.files));
        StoreHead::of(&path, Store::Present { state: &state, version: &version })
    } else {
        StoreHead::of(&path, Store::Absent)
    };
    let view = if head.readable() { Some(view(named, cx)?) } else { None };
    let doc = Backlinks::document(view.as_ref(), made, head);
    writeln!(out, "{}", json::dumps(&doc))?;
    Ok(())
}
