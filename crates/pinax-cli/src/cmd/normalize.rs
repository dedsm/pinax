use std::io::Write;
use std::path::{Path, PathBuf};

use path_clean::PathClean;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_pages::normalize::{Target, normalize};

use super::{Context, Ran, unreadable, write};

#[derive(Debug, clap::Args)]
pub struct NormalizeArgs {
    /// The files to normalize, from the working directory; none: every page, and every empty .gitkeep.
    pub paths: Vec<PathBuf>,
}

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
