use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use path_clean::PathClean;
use pinax_capture::log;
use pinax_commits::commit::{Related, Request, Store, commit, failed};
use pinax_commits::hooks::require;
use pinax_commits::ports::Recorded;
use pinax_fs::store::store_key;
use pinax_gate::ports::StagedTree;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::skew::{self, Skew};

use super::check::{judged, stamps};
use super::hook::after_a_commit;
use super::{Context, Ran, generated_files};
use crate::root::fixed_clock_commit;

#[derive(Debug, clap::Args)]
pub struct CommitArgs {
    /// The commit message; without it one is generated from the staged paths (`projects: 2 files, log`), naming no
    /// page.
    #[arg(short = 'm', long = "message")]
    pub message: Option<String>,
    /// This session's log.md entry (dated from the clock), committed without anyone else's uncommitted entries.
    #[arg(long, value_name = "ENTRY")]
    pub log: Option<String>,
    /// The files this session wrote or moved (both sides of a move).
    pub paths: Vec<PathBuf>,
    /// Read NUL-separated store paths from stdin and make one commit of them.
    #[arg(long)]
    pub paths_from_stdin: bool,
    /// You looked for what other pages still say of a change of where a live page stands (its status, summary, next step
    /// or current state), and mended it: without this or --same-facts such a commit is refused.
    #[arg(long, conflicts_with = "same_facts")]
    pub checked: bool,
    /// No fact changed that another page could repeat, as when the words alone are better: commit it without looking.
    #[arg(long)]
    pub same_facts: bool,
}

impl CommitArgs {
    fn related(&self) -> Related {
        match (self.checked, self.same_facts) {
            (true, _) => Related::Checked,
            (_, true) => Related::SameFacts,
            _ => Related::Unchecked,
        }
    }
}

pub fn run(args: &CommitArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let recorded = committed(args, cx)?;
    out.write_all(&recorded.stdout)?;
    err.write_all(recorded.stderr.as_bytes())?;
    if recorded.ok {
        out.flush()?;
        after_a_commit(cx, err);
        return Ok(0);
    }
    Err(failed().into())
}

pub(super) fn may_commit(cx: &Context<'_>) -> Result<(), Refusal> {
    cx.repository()?;
    require(cx.git)?;
    is_no_newer_store(cx)
}

pub(super) fn is_no_newer_store(cx: &Context<'_>) -> Result<(), Refusal> {
    let newer = skew::verdicts(&stamps(cx.git, cx), "").into_iter().find(|s| matches!(s, Skew::Newer(_)));
    newer.map_or(Ok(()), |newer| Err(Refusal::new(RefusalCode::VersionSkew, newer.to_string())))
}

fn committed(args: &CommitArgs, cx: &Context<'_>) -> Result<Recorded, Refusal> {
    cx.repository()?;
    cx.git.as_it_stands(&cx.universe.files());
    if args.paths_from_stdin && !args.paths.is_empty() {
        return Err(Refusal::new(
            RefusalCode::BadValue,
            "pass the paths as arguments OR on stdin (--paths-from-stdin), not both",
        ));
    }
    may_commit(cx)?;
    let raw: Vec<PathBuf> = if args.paths_from_stdin { stdin_paths()? } else { args.paths.clone() };
    let paths = raw.iter().map(|p| store_path(p, cx)).collect::<Result<Vec<RelPath>, Refusal>>()?;
    let entry = match args.log.as_deref().filter(|l| !l.is_empty()) {
        Some(given) => Some(log::entry(cx.clock.today(), &log::Message::new(given)?)),
        None => None,
    };
    recorded(&Request { message: args.message.clone(), log: entry, paths, related: args.related() }, cx)
}

pub(super) fn first_commit(cx: &Context<'_>) -> Result<(), Refusal> {
    if cx.fixed_clock && !cx.git.fixed_clock_commits() {
        return Err(fixed_clock_commit());
    }
    cx.git.as_it_stands(&cx.universe.files());
    may_commit(cx)?;
    let paths = cx.universe.files();
    let first = recorded(&Request { message: None, log: None, paths, related: Related::Unchecked }, cx)?;
    if first.ok { Ok(()) } else { Err(Refusal::new(RefusalCode::GateFailed, first.what_it_said())) }
}

fn recorded(request: &Request, cx: &Context<'_>) -> Result<Recorded, Refusal> {
    let generated = generated_files(cx);
    let judge = |tree: &dyn StagedTree| judged(tree, cx);
    commit(request, &Store { files: cx.files, writer: cx.writer, generated: &generated, judge: &judge }, cx.git)
}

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
    let outside =
        || Refusal::new(RefusalCode::BadValue, format!("{text} is outside {}", store_key(cx.store).display()));
    let rel = cx.store_rel(&base.clean()).ok_or_else(outside)?;
    if rel.as_os_str().is_empty() {
        return Err(Refusal::new(
            RefusalCode::BadValue,
            format!("{text} is the whole store — name the files to commit"),
        ));
    }
    let rel = rel.to_str().ok_or_else(|| Refusal::new(RefusalCode::BadValue, format!("{text}: not UTF-8")))?;
    RelPath::new(rel).map_err(|_| outside())
}
