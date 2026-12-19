//! `pinax normalize [paths]`: each page's frontmatter rewritten canonically, and every empty `.gitkeep` filled
//! (brain.py's `cmd_normalize`). The pass and what it reads are the Pages context's (`pinax_pages::normalize`); here
//! the paths named are read from the working directory, the write set is applied, and each file changed is said.
//!
//! Two departures from brain, both because a writer reaches only its store's files: a path named outside the store
//! is refused (brain rewrote any file named), and a page that cannot be read stops the run before any file is written
//! (brain had written the pages before it).

use std::io::Write;
use std::path::Path;

use path_clean::PathClean;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_pages::normalize::{Target, normalize};

use super::{Context, Ran, unreadable, write};
use crate::args::NormalizeArgs;

/// A path named that is not a file of the store.
fn outside(path: &Path, store: &Path) -> Refusal {
    Refusal::new(RefusalCode::BadValue, format!("{} is not in the store {}", path.display(), store.display()))
}

/// Runs `normalize` with `args`: `normalized <path>` for each file changed, else `nothing to normalize`.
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

/// What to read: the store, or the paths named, each as a path of the store.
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
