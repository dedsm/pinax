//! `pinax check [paths] [--staged] [--strict] [--commit-msg F] [--pre-push REMOTE URL]` (brain.py's `cmd_check`). The rules and the verdict are the Gate's
//! (`pinax_gate::worktree` on the working tree, `pinax_gate::staged` on the staged tree), the configuration's findings
//! its own; here the configuration is loaded and handed to the Gate, the paths named are read from the working
//! directory (one outside the store is passed over, as brain passes over a path it cannot place), and the verdict is
//! printed: the warnings, then the errors, then the version note, then their count. With no path named, the working
//! tree's pass ends with the Capture context's inbox findings (brain.py 3308–3311), added to the Gate's verdict here:
//! the Gate reads no capture. While workspaces are on, the Workspaces context's findings join it the same way: each
//! judged page's claims that are no identity (brain's `validate_page`, 2616–2619, here after the Gate's own findings),
//! and, on the store's pass, after the inbox, each workspace two live pages claim (3312–3318).
//!
//! Under `--staged`, the commit gate: G1 first, then the fixed clock's refusal unless the store opts in to fixed-clock
//! commits (brain.py 3125–3126), then the staged tree read once through the git adapter, its configuration loaded from
//! the index, and the store version's verdicts on the commit (the Store lifecycle context's, judged from HEAD's, the
//! index's and the working stamp) handed to the Gate. The version note is the index's stamp's. With no path named,
//! the store's pass ends with the inbox findings on the captures the commit adds (brain.py 3301–3303), and the claims
//! are judged on the pages the commit writes and, on the store's pass, those the index holds. In an unlocked
//! store the encryption rules come first (G2–G5, the Gate's), with the repository's attribute sources and whether
//! GIT_ATTR_SOURCE is set; when they fail, their findings and their count are all that is said.
//!
//! `--commit-msg F` is G6 alone, before anything else and in every state (brain.py 3110–3111): the message file is
//! read here, from the working directory, through the fs adapter, and judged by the Gate. `--pre-push REMOTE URL` is
//! P1 (3112–3116): git's pre-push lines are read from stdin, whole, once (D-011), and each refusal the Gate gives is
//! printed on its own line; any refusal fails the push.

use std::io::{self, Read, Write};
use std::path::Path;

use pinax_capture::findings as inbox;
use pinax_config::resolved::Resolved;
use pinax_config::validate::Unavailable;
use pinax_encryption::state::CryptState;
use pinax_fs::store::read_named;
use pinax_gate::message_rules;
use pinax_gate::ports::{PushRange, StagedTree};
use pinax_gate::push::pre_push;
use pinax_gate::staged::{self, Snapshot, Staged};
use pinax_gate::verdict::{FAILED, PASSED, Verdict};
use pinax_gate::worktree::{Target, Worktree, check, stopped};
use pinax_git::objects::push_lines;
use std::collections::BTreeSet;

use pinax_kernel::finding::{Finding, FindingSource};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::StoreFiles;
use pinax_lifecycle::skew::{self, Stamps};
use pinax_lifecycle::stamp;
use pinax_lifecycle::version::{STAMP, Stamp, StoreVersion, VersionReport, store_version};
use pinax_meetings::rules::{carry, evidence, n1, n2};
use pinax_meetings::successors::{Carried, successors, unreadable};
use pinax_pages::discover::markdown;
use pinax_pages::page::Page;
use pinax_pages::resolve::store_pages;
use pinax_pages::validate::Store;
use pinax_workspaces::claims::{claimed_twice, findings as claim_findings};
use pinax_workspaces::file::switched_on;

use super::{Context, Ran, meetings_in};
use crate::args::CheckArgs;
use crate::root::fixed_clock_commit;

/// Runs `check` with `args`, reporting on `err`; its exit status.
pub fn run(args: &CheckArgs, cx: &Context<'_>, err: &mut dyn Write) -> Ran {
    if let Some(file) = &args.commit_msg {
        return commit_msg(file, cx, err);
    }
    if let Some(remote) = args.pre_push.as_ref().and_then(|words| words.first()) {
        return push(remote, cx, err);
    }
    // G1 before anything else of the store is read: a locked or plain store's files are never looked at.
    let state = cx.crypt_state();
    if let Some(stopped) = stopped(&state) {
        return report(&stopped, None, args.strict, err);
    }
    if args.staged {
        if cx.fixed_clock && !cx.git.fixed_clock_commits() {
            return Err(fixed_clock_commit().into());
        }
        return gate(args, cx, &state, err);
    }
    let loaded = cx.config();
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
        markdown: &markdown(&listed).cloned().collect::<Vec<_>>(),
        attributes: &|| StagedTree::attribute_sources(cx.git),
        attr_source_set: cx.attr_source_set,
    };
    let named: Vec<RelPath> = args.paths.iter().filter_map(|p| cx.in_store(p)).collect();
    let target = if args.paths.is_empty() { Target::Store } else { Target::Paths(&named) };
    // Version drift is a note, never a finding: the verdict and its exit status are the Gate's alone.
    let note = stamp::note(&store_version(cx.files));
    let mut verdict = check(&tree, target);
    let claims = workspaces_on(&loaded, cx.files).then(|| store_pages(&listed, cx.files));
    if let Some(pages) = &claims {
        let judged = pages.iter().filter(|(path, _)| matches!(target, Target::Store) || named.contains(path));
        verdict.extend(claims_of(judged));
    }
    if let Target::Store = target {
        verdict.extend(inbox::worktree(&listed, cx.files));
        verdict.extend(claims.as_deref().map(claimed_twice).unwrap_or_default());
        if meetings_in(&loaded).is_ok() {
            let pages = claims.unwrap_or_else(|| store_pages(&listed, cx.files));
            verdict.extend(n1(&pages, None));
            verdict.extend(evidence(&pages, cx.files, None, (&Carried::new(), Vec::new())));
            verdict.extend(carry(&pages, None, false));
        }
    }
    report(&verdict, note, args.strict, err)
}

/// Whether the Workspaces context's findings are judged: workspaces are on, as `contexts.workspaces` in `config` (its
/// default when it cannot be read) and the store's `files` say.
fn workspaces_on(config: &Result<Resolved, Unavailable>, files: &dyn StoreFiles) -> bool {
    switched_on(super::workspaces::setting(config), files).is_ok()
}

/// The claims of `pages` that are no identity.
fn claims_of<'a>(pages: impl IntoIterator<Item = &'a (RelPath, Page)>) -> Vec<Finding> {
    pages.into_iter().flat_map(|(path, page)| claim_findings(path, page)).collect()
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

/// G6 on the commit message in `file` (from the working directory): silent when it is a generated one.
fn commit_msg(file: &Path, cx: &Context<'_>, err: &mut dyn Write) -> Ran {
    let read = read_named(&cx.cwd.join(file)).map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
    let refused = match &read {
        Ok(text) => message_rules::commit_msg(Ok(text)),
        Err(e) => message_rules::commit_msg(Err(&e.to_string())),
    };
    match refused {
        None => Ok(PASSED),
        Some(why) => {
            writeln!(err, "error: {why}")?;
            Ok(FAILED)
        }
    }
}

/// P1 on git's pre-push lines, read from stdin, for a push to `remote`.
fn push(remote: &str, cx: &Context<'_>, err: &mut dyn Write) -> Ran {
    let mut lines = String::new();
    io::stdin().read_to_string(&mut lines)?;
    let history: &dyn PushRange = cx.git;
    let refusals = pre_push(&cx.crypt_state(), remote, &push_lines(&lines), history);
    for line in &refusals {
        writeln!(err, "{line}")?;
    }
    Ok(if refusals.is_empty() { PASSED } else { FAILED })
}

/// The commit gate on the staged tree.
fn gate(args: &CheckArgs, cx: &Context<'_>, state: &CryptState, err: &mut dyn Write) -> Ran {
    let tree: &dyn StagedTree = cx.git;
    // G2–G5 first, on raw bytes: when any fails, the rules below would read ciphertext, so the gate stops there.
    if let Some(stopped) = staged::encryption(state, tree, || tree.attribute_sources(), cx.attr_source_set) {
        return report(&stopped, None, args.strict, err);
    }
    let store = cx.store.to_string_lossy();
    let store = shlex::try_quote(&store).map_or_else(|_| store.to_string(), |q| q.into_owned());
    let stamps = stamps(tree, cx);
    let version: Vec<String> = skew::verdicts(&stamps, &store).iter().map(ToString::to_string).collect();
    let note = stamp::note(&stamps.staged.clone().map_or(StoreVersion::Unstamped, StoreVersion::Stamped));
    let verdict = match Snapshot::read(tree) {
        Ok(snapshot) => {
            let loaded = cx.config_in(&snapshot);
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
            // the switch's file as the working tree holds it: the snapshot reads only what the gate judges
            let claims = workspaces_on(&loaded, cx.files);
            if claims {
                verdict.extend(claims_of(&store_pages(snapshot.written(), &snapshot)));
            }
            if args.paths.is_empty() {
                verdict.extend(inbox::staged(snapshot.new_files(), snapshot.listed(), &snapshot));
                if claims {
                    verdict.extend(claimed_twice(&store_pages(snapshot.listed(), &snapshot)));
                }
                if meetings_in(&loaded).is_ok() {
                    verdict.extend(neutral_rules(&snapshot, tree));
                }
            }
            verdict
        }
        Err(error) => staged::unreadable(state, &error, &version),
    };
    report(&verdict, note, args.strict, err)
}

/// The Meetings context's rules on the commit, as the Gate's `snapshot` of the staged tree gives them: N1 on the
/// pages it touches, N2 on them with the paths it removes as what it changes, the evidence rules on the pages it
/// touches, their committed lines (as `tree`'s HEAD holds them at the paths it modifies or removes) carried, and the
/// carry rule. With no HEAD (a root commit) N2 and prepend-only find nothing.
fn neutral_rules(snapshot: &Snapshot, tree: &dyn StagedTree) -> Vec<Finding> {
    let pages = store_pages(snapshot.listed(), snapshot);
    let touched: BTreeSet<RelPath> = snapshot.touched().iter().cloned().collect();
    let changed: BTreeSet<RelPath> = touched.iter().chain(snapshot.removed()).cloned().collect();
    let mut found = n1(&pages, Some(&touched));
    found.extend(n2(&pages, &touched, &changed, snapshot.has_head()));
    let mut carried = Carried::new();
    let mut lost = Vec::new();
    if snapshot.has_head() {
        let candidates: Vec<RelPath> = changed.iter().filter(|p| p.as_str().ends_with(".md")).cloned().collect();
        if !candidates.is_empty() {
            match tree.head_texts(&candidates) {
                Ok(head) => {
                    let added: BTreeSet<RelPath> = touched.iter().filter(|p| !head.contains_key(*p)).cloned().collect();
                    (carried, lost) = successors(&head, &pages, snapshot, &added);
                }
                Err(error) => lost.push(unreadable(&candidates, &error.to_string())),
            }
        }
    }
    found.extend(evidence(&pages, snapshot, Some(&touched), (&carried, lost)));
    found.extend(carry(&pages, Some(&touched), true));
    found
}

/// The verdict on `err`: each warning, each error, the stamp's note when there is one, then their count when the
/// check fails.
fn report(verdict: &Verdict, note: Option<stamp::StampNote>, strict: bool, err: &mut dyn Write) -> Ran {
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
