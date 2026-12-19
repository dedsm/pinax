//! `pinax check [paths] [--strict]` on the working tree (brain.py's `cmd_check` without `--staged`). The rules and
//! the verdict are the Gate's (`pinax_gate::worktree`), the configuration's findings its own; here the configuration
//! is loaded and handed to the Gate, the paths named are read from the working directory (one outside the store is passed over, as brain passes
//! over a path it cannot place), and the verdict is printed: the warnings, then the errors, then their count. With no
//! path named, the store's pass ends with the Capture context's inbox findings (brain.py 3308–3311), added to the
//! Gate's verdict here: the Gate reads no capture.

use std::io::{self, Write};

use pinax_capture::findings as inbox;
use pinax_config::resolved::{self, Resolved};
use pinax_config::validate::BuiltinFields;
use pinax_gate::verdict::Verdict;
use pinax_gate::worktree::{Target, Worktree, check, stopped};
use pinax_kernel::finding::FindingSource;
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::stamp;
use pinax_lifecycle::version::{VersionReport, store_version};
use pinax_pages::fields;

use super::Context;
use crate::args::CheckArgs;

/// Runs `check` with `args`, reporting on `err`; its exit status.
pub fn run(args: &CheckArgs, cx: &Context<'_>, err: &mut dyn Write) -> io::Result<u8> {
    // G1 before anything else of the store is read: a locked or plain store's files are never looked at.
    let state = cx.crypt_state();
    if let Some(stopped) = stopped(&state) {
        return report(&stopped, None, args.strict, err);
    }
    let builtin: Vec<&str> = fields::names().collect();
    let loaded = resolved::load(cx.files, cx.machine, cx.store, BuiltinFields(&builtin));
    let config: &dyn FindingSource = match &loaded {
        Ok(config) => config,
        Err(unavailable) => unavailable,
    };
    let extra = loaded.as_ref().map(Resolved::extra_fields).unwrap_or_default();
    let listed = cx.universe.files();
    let tree = Worktree {
        state: &state,
        files: cx.files,
        listed: &listed,
        revisions: cx.revisions,
        config,
        extra: &extra,
        synced: VersionReport::read(cx.files).current(),
    };
    let named: Vec<RelPath> = args.paths.iter().filter_map(|p| cx.in_store(p)).collect();
    let target = if args.paths.is_empty() { Target::Store } else { Target::Paths(&named) };
    // Version drift is a note, never a finding: the verdict and its exit status are the Gate's alone.
    let note = stamp::note(&store_version(cx.files));
    let mut verdict = check(&tree, target);
    if let Target::Store = target {
        verdict.extend(inbox::worktree(&listed, cx.files));
    }
    report(&verdict, note, args.strict, err)
}

/// The verdict on `err`: each warning, each error, the stamp's note when there is one, then their count when the
/// check fails.
fn report(verdict: &Verdict, note: Option<stamp::StampNote>, strict: bool, err: &mut dyn Write) -> io::Result<u8> {
    for warning in verdict.warnings() {
        writeln!(err, "warning: {warning}")?;
    }
    for error in verdict.errors() {
        writeln!(err, "error: {error}")?;
    }
    if let Some(note) = note {
        writeln!(err, "note: {note}")?;
    }
    let failures = verdict.failures(strict);
    if failures > 0 {
        writeln!(err, "pinax check: {failures} error(s)")?;
    }
    Ok(verdict.exit_status(strict))
}
