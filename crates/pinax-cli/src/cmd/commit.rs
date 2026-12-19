//! `pinax commit [-m MSG] [--log E] [paths] [--paths-from-stdin]` (brain.py's `cmd_commit`, `_store_relpath`). The
//! commit is the Commits context's (`pinax_commits::commit`); here, in brain's order, a directory that is no
//! repository is refused, then paths given both ways, then a store whose hooks git would not run (the Commits
//! context's check: the commit would skip its gate), then a store newer than the binary (the Store lifecycle
//! context's verdict on the highest stamp of HEAD, the index and the working tree), then the paths are read (from
//! stdin, NUL-separated, read whole once) and made store paths, and git's own account of the commit is printed. The
//! fixed clock's refusal comes before all of it, at the root.
//!
//! A bare relative path is the store's, whatever the working directory: an agent in another repository names
//! `projects/x.md` and means the store's. Only `.`, `..`, `./…` and `../…` are read from the working directory, and
//! every form must land inside the store, never on its root.

use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use path_clean::PathClean;
use pinax_capture::log;
use pinax_commits::commit::{Request, Store, commit, failed};
use pinax_commits::hooks::require;
use pinax_encryption::ports::Checkout;
use pinax_fs::store::store_key;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::skew::{self, Skew};

use super::check::stamps;
use super::{Context, encrypted, generated_files};
use crate::args::CommitArgs;

/// Runs `commit` with `args`: git's output, then, when it did not commit, why; its exit status.
pub fn run(args: &CommitArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    match committed(args, cx) {
        Ok(recorded) => {
            out.write_all(&recorded.stdout)?;
            err.write_all(recorded.stderr.as_bytes())?;
            if recorded.ok {
                return Ok(0);
            }
            let refused = failed();
            writeln!(err, "pinax: {refused}")?;
            Ok(refused.exit_status())
        }
        Err(refused) => {
            writeln!(err, "pinax: {refused}")?;
            Ok(refused.exit_status())
        }
    }
}

/// The commit `args` ask for, or the refusal that stops it.
fn committed(args: &CommitArgs, cx: &Context<'_>) -> Result<pinax_commits::ports::Recorded, Refusal> {
    if cx.repo.checkout() == Checkout::NotARepository {
        return Err(Refusal::new(
            RefusalCode::NotARepository,
            format!("{} is not a git repository", cx.store.display()),
        ));
    }
    if args.paths_from_stdin && !args.paths.is_empty() {
        return Err(Refusal::new(
            RefusalCode::BadValue,
            "pass the paths as arguments OR on stdin (--paths-from-stdin), not both",
        ));
    }
    // Without its hooks, git would record the commit past the gate.
    require(cx.git)?;
    // The store may be newer than this binary (another machine already synced): a binary that does not know its
    // rules must not commit to it. HEAD, the staged stamp and the working one all count.
    let newer = skew::verdicts(&stamps(cx.git, cx), "").into_iter().find(|s| matches!(s, Skew::Newer(_)));
    if let Some(newer) = newer {
        return Err(Refusal::new(RefusalCode::VersionSkew, newer.to_string()));
    }
    let raw: Vec<PathBuf> = if args.paths_from_stdin { stdin_paths()? } else { args.paths.clone() };
    let paths = raw.iter().map(|p| store_path(p, cx)).collect::<Result<Vec<RelPath>, Refusal>>()?;
    // The entry, dated by the clock; an empty `--log` is none (brain tests it for truth).
    let entry = match args.log.as_deref().filter(|l| !l.is_empty()) {
        Some(given) => Some(log::entry(cx.clock.today(), &log::Message::new(given)?)),
        None => None,
    };
    let request = Request { message: args.message.clone(), log: entry, paths };
    let encrypted = encrypted(&cx.crypt_state());
    let generated = generated_files();
    let store =
        Store { index: cx.git, files: cx.files, writer: cx.writer, generated: &generated, encrypted: &encrypted };
    commit(&request, &store)
}

/// The paths on stdin, NUL-separated (`git ls-files -z … | pinax commit --paths-from-stdin`): names with spaces stay
/// whole, and however many there are, one commit. Read whole, once (D-011).
fn stdin_paths() -> Result<Vec<PathBuf>, Refusal> {
    let mut text = String::new();
    io::stdin()
        .read_to_string(&mut text)
        .map_err(|e| Refusal::new(RefusalCode::BadValue, format!("cannot read the paths from stdin ({e})")))?;
    let paths: Vec<PathBuf> = text.split('\0').filter(|p| !p.is_empty()).map(PathBuf::from).collect();
    if paths.is_empty() {
        return Err(Refusal::new(RefusalCode::MissingArgument, "no paths on stdin"));
    }
    Ok(paths)
}

/// The store path `raw` names: absolute as it is, `.`/`..`-led from the working directory, any other from the
/// store's root; its links followed as far as it exists (as brain's `resolve`), and refused outside the store or on
/// its root.
fn store_path(raw: &Path, cx: &Context<'_>) -> Result<RelPath, Refusal> {
    let text = raw.to_string_lossy();
    let from_cwd = text == "." || text == ".." || text.starts_with("./") || text.starts_with("../");
    let base = if raw.is_absolute() {
        raw.to_path_buf()
    } else if from_cwd {
        cx.cwd.join(raw)
    } else {
        cx.store.join(raw)
    };
    let root = store_key(cx.store);
    let outside = || Refusal::new(RefusalCode::BadValue, format!("{text} is outside {}", root.display()));
    let key = store_key(&base.clean());
    let rel = key.strip_prefix(&root).map_err(|_| outside())?;
    if rel.as_os_str().is_empty() {
        return Err(Refusal::new(
            RefusalCode::BadValue,
            format!("{text} is the whole store — name the files to commit"),
        ));
    }
    let rel = rel.to_str().ok_or_else(|| Refusal::new(RefusalCode::BadValue, format!("{text}: not UTF-8")))?;
    RelPath::new(rel).map_err(|_| outside())
}
