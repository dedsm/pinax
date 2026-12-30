use pinax_capture::log;
use pinax_kernel::message::{self, has_mechanical_trailer, is_mechanical, mechanical};
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles, StoreWriter, log_path};
use pinax_links::generated::GeneratedFile;

use crate::apart::{Change, Halted, LogEdit, Sides, Undone, and_what_stays, not_held};
use crate::ports::{HoldIndex, Holds, Judge, Recorded};
use crate::related::{moved_on, unchecked};
use crate::writeset::{add, claimed, generated_files, git_refusal};

#[derive(Clone, Debug, Default)]
pub struct Request {
    pub message: Option<String>,
    pub log: Option<String>,
    pub paths: Vec<RelPath>,
    pub related: Related,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Related {
    #[default]
    Unchecked,
    Checked,
    SameFacts,
}

pub struct Store<'a> {
    pub files: &'a dyn StoreFiles,
    pub writer: &'a dyn StoreWriter,
    pub generated: &'a [&'a dyn GeneratedFile],
    pub judge: Judge<'a>,
}

// D-067
pub fn commit(request: &Request, store: &Store<'_>, index: &dyn HoldIndex) -> Result<Recorded, Refusal> {
    let mut paths = request.paths.clone();
    paths.sort();
    paths.dedup();
    let log = log_path();
    if request.log.is_some() && paths.contains(&log) {
        return Err(Refusal::new(RefusalCode::BadValue, "pass log.md OR --log, not both"));
    }
    let generated = generated_files(store.generated);
    let held = index.hold(Holds::WhatIsStaged).map_err(not_held)?;
    let commit = held.of_the_commit();
    let todo = claimed(&paths, &generated, store.files, commit)?;
    let mut change = Change { is_staged: true, ..Change::default() };
    if let Some(entry) = request.log.as_deref() {
        let staged = commit
            .staged_text(&log)
            .map_err(|e| Refusal::new(RefusalCode::BadValue, format!("cannot read the staged log.md: {e}")))?;
        let was = match store.files.read_text(&log) {
            Ok(text) => Some(text),
            Err(ReadError::Missing) => None,
            Err(e) => return Err(Refusal::new(RefusalCode::BadValue, format!("{log}: cannot be read ({e})"))),
        };
        let now = Sides { committed: log::insert(staged.as_deref(), entry), file: log::insert(was.as_deref(), entry) };
        change.enters(LogEdit::Adds(entry), was, now, store, held.as_ref())?;
    }
    add(&todo, commit)?;
    let staged = commit.staged(false).map_err(git_refusal)?;
    if staged.is_empty() && request.log.is_none() {
        return Err(nothing_to_commit());
    }
    if request.related == Related::Unchecked {
        let moved = moved_on(&staged, commit)?;
        if !moved.is_empty() {
            return Err(unchecked(&moved));
        }
    }
    let message = match request.message.as_deref().filter(|m| !m.is_empty()) {
        Some(given) if is_mechanical(given) && !has_mechanical_trailer(given) => mechanical(given.trim()),
        Some(given) => given.to_owned(),
        None => {
            let content: Vec<&str> =
                staged.iter().map(String::as_str).filter(|n| !generated.iter().any(|g| g.as_str() == *n)).collect();
            let is_generated = content.is_empty() && request.log.is_none();
            let named = if is_generated { staged.iter().map(String::as_str).collect() } else { content };
            let with_log = request.log.is_some() || named.contains(&log.as_str());
            let archives = change.texts.iter().map(|(path, _)| path.as_str());
            message::generated(named.into_iter().chain(archives).filter(|n| *n != log.as_str()), with_log)
                .ok_or_else(nothing_to_commit)?
        }
    };
    let recorded = match change.carried_out(&message, store, held.as_ref()) {
        Ok(recorded) => recorded.ok_or_else(nothing_to_commit)?,
        Err(Undone { halted: Halted::Said(recorded), stay }) => {
            let stay: String = stay.iter().map(|line| format!("{line}\n")).collect();
            return Ok(Recorded { stderr: format!("{}{stay}", recorded.stderr), ..recorded });
        }
        Err(Undone { halted: Halted::Refused(refusal), stay }) => return Err(and_what_stays(&refusal, &stay)),
    };
    held.follow(&[]).map_err(git_refusal)?;
    Ok(recorded)
}

fn nothing_to_commit() -> Refusal {
    Refusal::new(RefusalCode::NothingToCommit, "nothing to commit — none of the given paths changed")
}

pub fn failed() -> Refusal {
    Refusal::new(RefusalCode::GateFailed, "commit failed (pre-commit gate?) — fix and rerun `pinax commit`")
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;
    use crate::ports::{Judged, MemoryHold, MemoryIndex};

    fn path(p: &str) -> RelPath {
        RelPath::new(p).expect("a path")
    }

    fn run(held: &MemoryHold<MemoryStore>, files: &MemoryStore, request: &Request) -> Result<Recorded, Refusal> {
        let judge: Judge<'_> = &|_| Judged { is_right: true, said: String::new() };
        commit(request, &Store { files, writer: files, generated: &[], judge }, held)
    }

    #[test]
    fn the_log_entry_goes_into_both_copies_of_the_log() {
        let files = MemoryStore::new().with(path("log.md"), "# Log\n\n- 2026-01-14 — theirs\n- 2026-01-01 — old\n");
        let held = MemoryHold::of(MemoryIndex::new(&[("log.md", "# Log\n\n- 2026-01-01 — old\n")], files.clone()));
        let request = Request { log: Some("- 2026-01-15 — mine".into()), ..Request::default() };
        run(&held, &files, &request).expect("committed");
        assert_eq!(held.index.indexed("log.md").as_deref(), Some("# Log\n\n- 2026-01-15 — mine\n- 2026-01-01 — old\n"));
        assert_eq!(
            files.read_text(&path("log.md")).as_deref(),
            Ok("# Log\n\n- 2026-01-15 — mine\n- 2026-01-14 — theirs\n- 2026-01-01 — old\n")
        );
        assert_eq!(*held.index.commits.borrow(), ["log"]);
    }

    #[test]
    fn a_commit_refused_leaves_everything_and_says_what_the_gate_said() {
        let files = MemoryStore::new().with(path("projects/a.md"), "a").with(path("log.md"), "# Log\n");
        let held = MemoryHold::of(MemoryIndex::new(&[], files.clone()).refused_by_the_gate("error: no\n"));
        let log = Some("- 2026-01-15 — x".into());
        let request = Request { log, paths: vec![path("projects/a.md")], ..Request::default() };
        let recorded = run(&held, &files, &request).expect("told");
        assert_eq!((recorded.ok, recorded.stderr.as_str()), (false, "error: no\n"));
        assert_eq!(files.read_text(&path("log.md")).as_deref(), Ok("# Log\n"), "the working log as it was");
        assert!(held.index.commits.borrow().is_empty());
        let held = MemoryHold::of(MemoryIndex::new(&[], files.clone()));
        let message = Some("my own words".into());
        let recorded = run(&held, &files, &Request { message, ..request }).expect("told");
        assert!(!recorded.ok && recorded.stderr.starts_with("error: commit messages are generated"), "{recorded:?}");
        assert!(held.index.commits.borrow().is_empty());
    }

    #[test]
    fn the_message_names_no_page_and_a_mechanical_one_is_marked() {
        let files = MemoryStore::new().with(path("projects/pat-doe.md"), "p").with(path("index.md"), "i");
        let held = MemoryHold::of(MemoryIndex::new(&[], files.clone()));
        run(
            &held,
            &files,
            &Request { paths: vec![path("projects/pat-doe.md"), path("index.md")], ..Request::default() },
        )
        .expect("committed");
        assert_eq!(*held.index.commits.borrow(), ["projects: 1 file"]);
        let files = MemoryStore::new().with(path("log.md"), "l");
        let held = MemoryHold::of(MemoryIndex::new(&[], files.clone()));
        let request = Request {
            message: Some(" pinax rotate-log: 2 entries\n".into()),
            paths: vec![path("log.md")],
            ..Request::default()
        };
        run(&held, &files, &request).expect("committed");
        assert_eq!(*held.index.commits.borrow(), ["pinax rotate-log: 2 entries\n\nPinax-Mechanical: true"]);
    }

    #[test]
    fn nothing_to_commit_is_refused() {
        let files = MemoryStore::new().with(path("a.md"), "a");
        let held = MemoryHold::of(MemoryIndex::new(&[("a.md", "a")], files.clone()));
        let refused = run(&held, &files, &Request { paths: vec![path("a.md")], ..Request::default() });
        assert_eq!(refused.map_err(|r| r.code()), Err(RefusalCode::NothingToCommit));
        assert!(held.index.commits.borrow().is_empty());
    }
}
