//! `pinax check [paths] [--strict]` on the working tree (brain.py's `cmd_check` without `--staged`). The rules and
//! the verdict are the Gate's (`pinax_gate::worktree`), the configuration's findings its own; here the configuration
//! is loaded and handed to the Gate, the paths named are read from the working directory (one outside the store is passed over, as brain passes
//! over a path it cannot place), and the verdict is printed: the warnings, then the errors, then their count. The rules
//! of other contexts the Gate runs without reading them (milestones and horizon nesting, the Pages context's) and the
//! text a page's lints read (the Links context's) are wired to their owners here (`Owners`).

use std::io::{self, Write};

use pinax_config::resolved::{self, Resolved};
use pinax_config::validate::BuiltinFields;
use pinax_gate::verdict::Verdict;
use pinax_gate::worktree::{Owners, Target, Worktree, check, stopped};
use pinax_kernel::finding::{Finding, FindingSource};
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::version::VersionReport;
use pinax_links::region;
use pinax_pages::page::Page;
use pinax_pages::{fields, horizon, milestones};

use super::Context;
use crate::args::CheckArgs;

/// Runs `check` with `args`, reporting on `err`; its exit status.
pub fn run(args: &CheckArgs, cx: &Context<'_>, err: &mut dyn Write) -> io::Result<u8> {
    // G1 before anything else of the store is read: a locked or plain store's files are never looked at.
    let state = cx.crypt_state();
    if let Some(stopped) = stopped(&state) {
        return report(&stopped, args.strict, err);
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
        owners: &PageOwners,
    };
    let named: Vec<RelPath> = args.paths.iter().filter_map(|p| cx.in_store(p)).collect();
    let target = if args.paths.is_empty() { Target::Store } else { Target::Paths(&named) };
    report(&check(&tree, target), args.strict, err)
}

/// The owners of the rules the Gate runs without reading them.
struct PageOwners;

impl Owners for PageOwners {
    fn authored(&self, text: &str) -> String {
        region::authored(text)
    }

    fn milestones(&self, path: &RelPath, page: &Page, text: &str, authored: &str) -> Vec<Finding> {
        milestones::findings(path, page, text, authored)
    }

    fn horizon(&self, pages: &[(RelPath, Page)]) -> Vec<Finding> {
        horizon::findings(pages)
    }
}

/// The verdict on `err`: each warning, each error, then their count when the check fails.
fn report(verdict: &Verdict, strict: bool, err: &mut dyn Write) -> io::Result<u8> {
    for warning in verdict.warnings() {
        writeln!(err, "warning: {warning}")?;
    }
    for error in verdict.errors() {
        writeln!(err, "error: {error}")?;
    }
    let failures = verdict.failures(strict);
    if failures > 0 {
        writeln!(err, "pinax check: {failures} error(s)")?;
    }
    Ok(verdict.exit_status(strict))
}
