use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use pinax_capture::findings as inbox;
use pinax_commits::ports::Judged;
use pinax_config::resolved::Resolved;
use pinax_config::validate::Unavailable;
use pinax_encryption::state::CryptState;
use pinax_fs::store::read_named;
use pinax_gate::message_rules;
use pinax_gate::ports::{PushRange, StagedTree};
use pinax_gate::push::{Refused, pre_push};
use pinax_gate::staged::{self, Snapshot, Staged};
use pinax_gate::verdict::{FAILED, PASSED, Verdict};
use pinax_gate::worktree::{Target, Worktree, check, stopped};
use pinax_git::objects::push_lines;
use std::collections::BTreeSet;

use pinax_kernel::finding::{Finding, FindingSource};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::StoreFiles;
use pinax_lifecycle::manual::is_manual;
use pinax_lifecycle::skew::{self, Stamps};
use pinax_lifecycle::stamp;
use pinax_lifecycle::version::{
    Behind, Build, STAMP, SYNCED, Stamp, StoreVersion, VersionReport, behind, store_version,
};
use pinax_meetings::rules::{carry, evidence, n1, n2};
use pinax_meetings::successors::{Carried, successors, unreadable};
use pinax_pages::discover::markdown;
use pinax_pages::page::Page;
use pinax_pages::resolve::store_pages;
use pinax_pages::validate::Store;
use pinax_workspaces::claims::{claimed_twice, findings as claim_findings};
use pinax_workspaces::file::switched_on;

use super::{Context, Ran, Stop, meetings_in, template};
use crate::root::fixed_clock_commit;

#[derive(Debug, clap::Args)]
pub struct CheckArgs {
    /// The pages to check, from the working directory; none: every page, then the store's links and PERSONAL.md.
    pub paths: Vec<PathBuf>,
    /// Judge the staged tree, what the commit records: the commit gate.
    #[arg(long)]
    pub staged: bool,
    /// Warnings fail the check too.
    #[arg(long)]
    pub strict: bool,
    /// G6 only: the commit message in FILE is a generated one.
    #[arg(long, value_name = "FILE")]
    pub commit_msg: Option<PathBuf>,
    /// P1: what git's pre-push lines on stdin would send to REMOTE (the pre-push hook).
    #[arg(long, num_args = 2, value_names = ["REMOTE", "URL"])]
    pub pre_push: Option<Vec<String>>,
}

pub fn run(args: &CheckArgs, cx: &Context<'_>, err: &mut dyn Write) -> Ran {
    if let Some(file) = &args.commit_msg {
        return commit_msg(file, cx, err);
    }
    if let Some(remote) = args.pre_push.as_ref().and_then(|words| words.first()) {
        return Ok(if push(remote, cx, err)?.findings.is_empty() { PASSED } else { FAILED });
    }
    let state = cx.crypt_state();
    if let Some(stopped) = stopped(&state) {
        return report(&stopped, None, args.strict, err);
    }
    if args.staged {
        if cx.fixed_clock && !cx.git.fixed_clock_commits() {
            return Err(fixed_clock_commit().into());
        }
        let (verdict, note) = of_the_staged(cx.git, args.paths.is_empty(), cx, &state);
        return report(&verdict, note, args.strict, err);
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
    let note = noted(&store_version(cx.files), || cx.behind());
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

fn workspaces_on(config: &Result<Resolved, Unavailable>, files: &dyn StoreFiles) -> bool {
    switched_on(super::workspaces::setting(config), files).is_ok()
}

fn claims_of<'a>(pages: impl IntoIterator<Item = &'a (RelPath, Page)>) -> Vec<Finding> {
    pages.into_iter().flat_map(|(path, page)| claim_findings(path, page)).collect()
}

pub(super) fn stamps(tree: &dyn StagedTree, cx: &Context<'_>) -> Stamps {
    let staged = tree.texts(&[STAMP]).ok().and_then(|mut texts| texts.remove(&STAMP));
    let working = match store_version(cx.files) {
        StoreVersion::Stamped(v) => Some(v),
        StoreVersion::Unstamped | StoreVersion::Locked => None,
    };
    let head = tree.at_head(&STAMP).ok().flatten().as_deref().and_then(Stamp::parse);
    Stamps { head, staged: staged.as_deref().and_then(Stamp::parse), working }
}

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

pub(super) fn push(remote: &str, cx: &Context<'_>, err: &mut dyn Write) -> Result<Refused, Stop> {
    let mut lines = String::new();
    io::stdin().read_to_string(&mut lines)?;
    let history: &dyn PushRange = cx.git;
    let refused =
        pre_push(&cx.crypt_state(), remote, &push_lines(&lines), history, &|data| cx.passwords.is_locked(data));
    for line in &refused.findings {
        writeln!(err, "{line}")?;
    }
    Ok(refused)
}

pub(super) fn judged(tree: &dyn StagedTree, cx: &Context<'_>) -> Judged {
    let state = cx.crypt_state_without_hooks();
    let (verdict, note) = stopped(&state).map_or_else(|| of_the_staged(tree, true, cx, &state), |found| (found, None));
    let mut said = Vec::new();
    let is_right = matches!(report(&verdict, note, false, &mut said), Ok(PASSED));
    Judged { is_right, said: String::from_utf8_lossy(&said).into_owned() }
}

pub(super) fn quoted(store: &Path) -> String {
    let store = store.to_string_lossy();
    shlex::try_quote(&store).map_or_else(|_| store.to_string(), std::borrow::Cow::into_owned)
}

fn of_the_staged(
    tree: &dyn StagedTree,
    is_whole: bool,
    cx: &Context<'_>,
    state: &CryptState,
) -> (Verdict, Option<String>) {
    if let Some(stopped) = staged::unstorable(state, tree) {
        return (stopped, None);
    }
    let store = quoted(cx.store);
    let stamps = stamps(tree, cx);
    let version: Vec<String> = skew::verdicts(&stamps, &store).iter().map(ToString::to_string).collect();
    let template = template().unwrap_or_default();
    let manual = template.iter().map(|(path, _)| path).filter(|path| is_manual(path)).cloned();
    let told_by: Vec<RelPath> = [STAMP, SYNCED].into_iter().chain(manual).collect();
    let mut is_behind = None;
    let verdict = match Snapshot::read(tree, &told_by) {
        Ok(snapshot) => {
            is_behind = behind(&template, &Build::running(), &snapshot, snapshot.listed());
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
            let mut verdict = staged::check(&staged, is_whole);
            let claims = workspaces_on(&loaded, cx.files);
            if claims {
                verdict.extend(claims_of(&store_pages(snapshot.written(), &snapshot)));
            }
            if is_whole {
                verdict.extend(inbox::staged(snapshot.new_files(), snapshot.listed(), &snapshot, &|path| {
                    tree.last_removed(path).map_err(|why| why.to_string())
                }));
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
    let stamped = stamps.staged.map_or(StoreVersion::Unstamped, StoreVersion::Stamped);
    let note = noted(&stamped, || is_behind);
    (verdict, note)
}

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

fn noted(stamped: &StoreVersion, behind: impl FnOnce() -> Option<Behind>) -> Option<String> {
    stamp::note(stamped).map(|note| note.to_string()).or_else(|| behind().map(|behind| behind.to_string()))
}

fn report(verdict: &Verdict, note: Option<String>, strict: bool, err: &mut dyn Write) -> Ran {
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
