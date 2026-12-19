//! `pinax check [paths] [--staged] [--strict]` (brain.py's `cmd_check`). The rules and the verdict are the Gate's
//! (`pinax_gate::worktree` on the working tree, `pinax_gate::staged` on the staged tree), the configuration's findings
//! its own; here the configuration is loaded and handed to the Gate, the paths named are read from the working
//! directory (one outside the store is passed over, as brain passes over a path it cannot place), and the verdict is
//! printed: the warnings, then the errors, then the version note, then their count. With no path named, the working
//! tree's pass ends with the Capture context's inbox findings (brain.py 3308–3311), added to the Gate's verdict here:
//! the Gate reads no capture.
//!
//! Under `--staged`, the commit gate: G1 first, then the fixed clock's refusal unless the store opts in to fixed-clock
//! commits (brain.py 3125–3126), then the staged tree read once through the git adapter, its configuration loaded from
//! the index, and the store version's verdicts on the commit (the Store lifecycle context's, judged from HEAD's, the
//! index's and the working stamp) handed to the Gate. The version note is the index's stamp's. With no path named,
//! the store's pass ends with the inbox findings on the captures the commit adds (brain.py 3301–3303).

use std::io::{self, Write};

use pinax_capture::findings as inbox;
use pinax_config::resolved::{self, Resolved};
use pinax_config::validate::BuiltinFields;
use pinax_encryption::state::CryptState;
use pinax_gate::ports::StagedTree;
use pinax_gate::staged::{self, Snapshot, Staged};
use pinax_gate::verdict::Verdict;
use pinax_gate::worktree::{Target, Worktree, check, stopped};
use pinax_kernel::finding::FindingSource;
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::skew::{self, Stamps};
use pinax_lifecycle::stamp;
use pinax_lifecycle::version::{STAMP, Stamp, StoreVersion, VersionReport, store_version};
use pinax_pages::fields;
use pinax_pages::validate::Store;

use super::Context;
use crate::args::CheckArgs;
use crate::root::fixed_clock_commit;

/// Runs `check` with `args`, reporting on `err`; its exit status.
pub fn run(args: &CheckArgs, cx: &Context<'_>, err: &mut dyn Write) -> io::Result<u8> {
    // G1 before anything else of the store is read: a locked or plain store's files are never looked at.
    let state = cx.crypt_state();
    if let Some(stopped) = stopped(&state) {
        return report(&stopped, None, args.strict, err);
    }
    if args.staged {
        if cx.fixed_clock && !cx.git.fixed_clock_commits() {
            let refused = fixed_clock_commit();
            writeln!(err, "pinax: {refused}")?;
            return Ok(refused.exit_status());
        }
        return gate(args, cx, &state, err);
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

/// The three copies of the stamp a commit is judged by: HEAD's, the index's and the working tree's. The index's is
/// read apart from the snapshot: a snapshot that cannot be read still leaves HEAD's and the working stamp to judge,
/// and its failure is reported once.
pub(super) fn stamps(tree: &dyn StagedTree, cx: &Context<'_>) -> Stamps {
    let staged = tree.texts(&[STAMP]).ok().and_then(|mut texts| texts.remove(&STAMP));
    let working = match store_version(cx.files) {
        StoreVersion::Stamped(v) => Some(v),
        StoreVersion::Unstamped | StoreVersion::Locked => None,
    };
    let head = tree.at_head(&STAMP).ok().flatten().as_deref().and_then(Stamp::parse);
    Stamps { head, staged: staged.as_deref().and_then(Stamp::parse), working }
}

/// The commit gate on the staged tree.
fn gate(args: &CheckArgs, cx: &Context<'_>, state: &CryptState, err: &mut dyn Write) -> io::Result<u8> {
    let tree: &dyn StagedTree = cx.git;
    let store = cx.store.to_string_lossy();
    let store = shlex::try_quote(&store).map_or_else(|_| store.to_string(), |q| q.into_owned());
    let stamps = stamps(tree, cx);
    let version: Vec<String> = skew::verdicts(&stamps, &store).iter().map(ToString::to_string).collect();
    let note = stamp::note(&stamps.staged.clone().map_or(StoreVersion::Unstamped, StoreVersion::Stamped));
    let verdict = match Snapshot::read(tree) {
        Ok(snapshot) => {
            let builtin: Vec<&str> = fields::names().collect();
            let loaded = resolved::load(&snapshot, cx.machine, cx.store, BuiltinFields(&builtin));
            let config: &dyn FindingSource = match &loaded {
                Ok(config) => config,
                Err(unavailable) => unavailable,
            };
            let extra = loaded.as_ref().map(Resolved::extra_fields).unwrap_or_default();
            let listed = cx.universe.files();
            let staged = Staged {
                state,
                snapshot: &snapshot,
                working: Store { files: cx.files, listed: &listed },
                config,
                version: &version,
                extra: &extra,
                synced: VersionReport::read(cx.files).current(),
                store: &store,
            };
            let mut verdict = staged::check(&staged, args.paths.is_empty());
            if args.paths.is_empty() {
                verdict.extend(inbox::staged(snapshot.new_files(), snapshot.listed(), &snapshot));
            }
            verdict
        }
        Err(error) => staged::unreadable(state, &error, &version),
    };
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
