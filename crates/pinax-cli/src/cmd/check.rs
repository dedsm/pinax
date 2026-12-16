//! `pinax check [paths] [--strict]` on the working tree (brain.py's `cmd_check` without `--staged`). The rules and
//! the verdict are the Gate's (`pinax_gate::worktree`); here the configuration is loaded and its findings handed to
//! it, the paths named are read from the working directory (one outside the store is passed over, as brain passes
//! over a path it cannot place), and the verdict is printed: the warnings, then the errors, then their count.

use std::collections::BTreeSet;
use std::io::{self, Write};

use pinax_config::resolved::{self, Resolved};
use pinax_config::validate::BuiltinFields;
use pinax_config::value::Value;
use pinax_gate::verdict::Verdict;
use pinax_gate::worktree::{Target, Worktree, check};
use pinax_kernel::finding::{Finding, FindingSource, Rule, Severity};
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::version::VersionReport;
use pinax_pages::fields;

use super::Context;
use crate::args::CheckArgs;

/// A problem of pinax.toml or local.toml, or a file of them that could not be read.
const CONFIG: Rule = Rule::new("config.file");

/// The configuration's findings: pinax.toml's problems are errors; local.toml's, and the retired keys, warnings
/// (local.toml is this machine's, never a commit's); a file that cannot be read at all, an error.
struct ConfigFindings(Vec<Finding>);

impl ConfigFindings {
    fn of(loaded: &Result<Resolved, pinax_config::validate::Unavailable>) -> ConfigFindings {
        let found = match loaded {
            Err(why) => vec![Finding::bare(Severity::Error, CONFIG, why.to_string())],
            Ok(config) => {
                let errors = config.errors().iter().map(|e| Finding::bare(Severity::Error, CONFIG, e.to_string()));
                let local =
                    config.local_errors().iter().map(|e| Finding::bare(Severity::Warning, CONFIG, e.to_string()));
                let retired = config.warnings().iter().map(|w| Finding::bare(Severity::Warning, CONFIG, w.to_string()));
                errors.chain(local).chain(retired).collect()
            }
        };
        ConfigFindings(found)
    }
}

impl FindingSource for ConfigFindings {
    fn findings(&self) -> Vec<Finding> {
        self.0.clone()
    }
}

/// The fields the store declares: none when its configuration could not be read.
fn extra_fields(loaded: &Result<Resolved, pinax_config::validate::Unavailable>) -> BTreeSet<String> {
    match loaded.as_ref().map(|config| config.value("schema.extra_fields")) {
        Ok(Value::List(items)) => items.iter().cloned().collect(),
        _ => BTreeSet::new(),
    }
}

/// Runs `check` with `args`, reporting on `err`; its exit status.
pub fn run(args: &CheckArgs, cx: &Context<'_>, err: &mut dyn Write) -> io::Result<u8> {
    let builtin: Vec<&str> = fields::names().collect();
    let loaded = resolved::load(cx.files, cx.machine, cx.store, BuiltinFields(&builtin));
    let config = ConfigFindings::of(&loaded);
    let extra = extra_fields(&loaded);
    let listed = cx.universe.files();
    let state = cx.crypt_state();
    let tree = Worktree {
        state: &state,
        files: cx.files,
        listed: &listed,
        revisions: cx.revisions,
        config: &config,
        extra: &extra,
        synced: VersionReport::read(cx.files).current(),
    };
    let named: Vec<RelPath> = args.paths.iter().filter_map(|p| cx.in_store(p)).collect();
    let target = if args.paths.is_empty() { Target::Store } else { Target::Paths(&named) };
    report(&check(&tree, target), args.strict, err)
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
