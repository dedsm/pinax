//! `pinax normalize [paths]`: each page's frontmatter rewritten canonically, and every empty `.gitkeep` filled
//! (brain.py's `cmd_normalize`). The pass and what it reads are the Pages context's (`pinax_pages::normalize`); here
//! the paths named are read from the working directory, the write set is applied, and each file changed is said.
//!
//! Two departures from brain, both because a writer reaches only its store's files: a path named outside the store
//! is refused (brain rewrote any file named), and a page that cannot be read stops the run before any file is written
//! (brain had written the pages before it).

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use path_clean::PathClean;
use pinax_encryption::refusal::still_ciphertext;
use pinax_fs::store::store_key;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::ReadError;
use pinax_pages::normalize::{Target, Unreadable, normalize};

use super::Context;
use crate::args::NormalizeArgs;

/// A path named that is not a file of the store.
fn outside(path: &Path, store: &Path) -> Refusal {
    Refusal::new(RefusalCode::BadValue, format!("{} is not in the store {}", path.display(), store.display()))
}

/// A file `normalize` had to read and could not.
fn unreadable(Unreadable { path, error }: Unreadable) -> Refusal {
    match error {
        ReadError::Locked => still_ciphertext(&path),
        error => Refusal::new(RefusalCode::BadValue, format!("{path}: cannot be read ({error})")),
    }
}

/// Runs `normalize` with `args`: `normalized <path>` for each file changed, else `nothing to normalize`.
pub fn run(args: &NormalizeArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    match plan(args, cx) {
        Ok(target) => apply(&target, cx, out, err),
        Err(refusal) => {
            writeln!(err, "pinax: {refusal}")?;
            Ok(refusal.exit_status())
        }
    }
}

/// What to read: the store, or the paths named, each as a path of the store.
fn plan(args: &NormalizeArgs, cx: &Context<'_>) -> Result<Target, Refusal> {
    if args.paths.is_empty() {
        return Ok(Target::Store);
    }
    let root = store_key(cx.store);
    let paths = args
        .paths
        .iter()
        .map(|p| {
            let named: PathBuf = cx.cwd.join(p).clean();
            store_key(&named)
                .strip_prefix(&root)
                .ok()
                .and_then(Path::to_str)
                .and_then(|rel| RelPath::new(rel).ok())
                .ok_or_else(|| outside(&named, cx.store))
        })
        .collect::<Result<_, _>>()?;
    Ok(Target::Paths(paths))
}

/// Normalizes `target`, writes what changed and says so.
fn apply(target: &Target, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let set = match normalize(target, cx.universe, cx.files, cx.clock.today()) {
        Ok(set) => set,
        Err(e) => {
            let refusal = unreadable(e);
            writeln!(err, "pinax: {refusal}")?;
            return Ok(refusal.exit_status());
        }
    };
    if set.is_empty() {
        writeln!(out, "nothing to normalize")?;
        return Ok(0);
    }
    for write in set.writes() {
        if let Err(why) = cx.writer.write(&write.path, write.text.as_bytes()) {
            writeln!(err, "pinax: {}: cannot be written ({why})", write.path)?;
            return Ok(1);
        }
        writeln!(out, "normalized {}", write.path)?;
    }
    Ok(0)
}
