//! `pinax normalize [paths]` (brain.py's `cmd_normalize`).
//!
//! Two departures from brain, both because a writer reaches only its store's files: a path named outside the store is
//! refused, and a page that cannot be read stops the run before any file is written.

use std::io::Write;
use std::path::Path;

use path_clean::PathClean;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_pages::normalize::{Target, normalize};

use super::{Context, Ran, unreadable, write};
use crate::args::NormalizeArgs;

fn outside(path: &Path, store: &Path) -> Refusal {
    Refusal::new(RefusalCode::BadValue, format!("{} is not in the store {}", path.display(), store.display()))
}

pub fn run(args: &NormalizeArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let target = plan(args, cx)?;
    let set = normalize(&target, cx.universe, cx.files, cx.clock.today()).map_err(|e| unreadable(&e.path, e.error))?;
    if set.is_empty() {
        writeln!(out, "nothing to normalize")?;
        return Ok(0);
    }
    for change in set.writes() {
        write(cx, &change.path, &change.text)?;
        writeln!(out, "normalized {}", change.path)?;
    }
    Ok(0)
}

fn plan(args: &NormalizeArgs, cx: &Context<'_>) -> Result<Target, Refusal> {
    if args.paths.is_empty() {
        return Ok(Target::Store);
    }
    let paths = args
        .paths
        .iter()
        .map(|p| cx.in_store(p).ok_or_else(|| outside(&cx.cwd.join(p).clean(), cx.store)))
        .collect::<Result<_, _>>()?;
    Ok(Target::Paths(paths))
}
