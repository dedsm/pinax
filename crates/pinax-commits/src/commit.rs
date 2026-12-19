//! `pinax commit` (brain.py 12301–12372, `cmd_commit`): exactly the paths given, with the session's log entry, under
//! a message that names no page.
//!
//! In brain's order: log.md and `--log` together are refused; every path is classified (a typo refuses before
//! anything is staged); another session's staged change refuses the commit and stays staged; the log entry's staged
//! blob is written and checked for ciphertext; the paths are staged; then the entry is staged into the index's log.md
//! and written into the working one, so other sessions' uncommitted entries stay out of the commit; a commit that
//! changes nothing is refused; and the commit is recorded with the message given (a mechanical subject gaining the
//! trailer) or the one generated from what is staged. Unlike brain, the log's blob is written and checked before any
//! path is staged and before the working log.md is written, so every refusal leaves HEAD, the index and the working
//! tree as they were.

use pinax_capture::log;
use pinax_kernel::message::{self, has_mechanical_trailer, is_mechanical, mechanical};
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles, StoreWriter};

use crate::ports::{Index, Recorded};
use crate::writeset::{self, generated_files, git_refusal};

/// What a commit is asked for.
#[derive(Clone, Debug, Default)]
pub struct Request {
    /// The message given (`-m`); none or empty means the generated one.
    pub message: Option<String>,
    /// The session's log entry (`--log`), as log.md holds it (`- <today> — E`, the Capture context's `log::entry`).
    pub log: Option<String>,
    /// The paths the session wrote or moved, from the store's root.
    pub paths: Vec<RelPath>,
}

/// The store a commit is made in.
pub struct Store<'a> {
    /// Its index and HEAD.
    pub index: &'a dyn Index,
    /// Its working tree.
    pub files: &'a dyn StoreFiles,
    /// The writing of its working tree.
    pub writer: &'a dyn StoreWriter,
    /// Whether a path must be stored encrypted: the clean filter's blob for it must be ciphertext.
    pub encrypted: &'a dyn Fn(&RelPath) -> bool,
}

/// The log's path.
fn log_path() -> RelPath {
    log::path()
}

/// Commits `request` in `store`: git's own account of the commit, whether it recorded it or not, or the refusal that
/// stopped it before git was asked.
pub fn commit(request: &Request, store: &Store<'_>) -> Result<Recorded, Refusal> {
    let mut paths = request.paths.clone();
    paths.sort();
    paths.dedup();
    let entry = request.log.as_deref();
    let log = log_path();
    if entry.is_some() && paths.contains(&log) {
        return Err(Refusal::new(RefusalCode::BadValue, "pass log.md OR --log, not both"));
    }
    let todo = writeset::stageable(&paths, store.files, store.index)?;
    let staged = store.index.staged(true).map_err(git_refusal)?;
    let foreign = writeset::foreign(&staged, &paths);
    if !foreign.is_empty() {
        return Err(writeset::foreign_refusal(&foreign));
    }
    // The log entry, into both copies of log.md: its staged blob is written and checked before anything is staged.
    let logged = match &entry {
        Some(entry) => {
            let staged = store
                .index
                .staged_text(&log)
                .map_err(|e| Refusal::new(RefusalCode::BadValue, format!("cannot read the staged log.md: {e}")))?;
            let working = match store.files.read_text(&log) {
                Ok(text) => Some(text),
                Err(ReadError::Missing) => None,
                Err(e) => return Err(Refusal::new(RefusalCode::BadValue, format!("{log}: cannot be read ({e})"))),
            };
            let id =
                writeset::blob(&log, &log::insert(staged.as_deref(), entry), (store.encrypted)(&log), store.index)?;
            Some((id, log::insert(working.as_deref(), entry)))
        }
        None => None,
    };
    writeset::add(&todo, store.index)?;
    if let Some((id, working)) = &logged {
        writeset::place(&log, id, store.index)?;
        store
            .writer
            .write(&log, working.as_bytes())
            .map_err(|e| Refusal::new(RefusalCode::BadValue, format!("{log}: cannot be written ({e})")))?;
    }
    // Whether anything is staged is a question about blobs: a textconv would compare decrypted text, and one that
    // drops or mangles a file would hide a real change.
    if !store.index.has_staged().map_err(git_refusal)? {
        return Err(nothing_to_commit());
    }
    let text = match request.message.as_deref().filter(|m| !m.is_empty()) {
        // `pinax rotate-log` prints a `pinax commit -m "pinax rotate-log: …"`: a mechanical commit, which the
        // activity clock must skip.
        Some(given) if is_mechanical(given) && !has_mechanical_trailer(given) => mechanical(given.trim()),
        Some(given) => given.to_owned(),
        None => {
            let names = store.index.staged(false).map_err(git_refusal)?;
            // The generated files are regenerated by the hook, not content: they count only when nothing else does.
            let generated = generated_files();
            let content: Vec<&str> =
                names.iter().map(String::as_str).filter(|n| !generated.iter().any(|g| g.as_str() == *n)).collect();
            let named = if content.is_empty() { names.iter().map(String::as_str).collect() } else { content };
            message::generated(named, logged.is_some()).ok_or_else(nothing_to_commit)?
        }
    };
    store.index.commit(&text).map_err(git_refusal)
}

/// The refusal of a commit that would change nothing.
fn nothing_to_commit() -> Refusal {
    Refusal::new(RefusalCode::NothingToCommit, "nothing to commit — none of the given paths changed")
}

/// The refusal of a commit git did not record: its output says why (the pre-commit gate's findings, most often).
pub fn failed() -> Refusal {
    Refusal::new(RefusalCode::GateFailed, "commit failed (pre-commit gate?) — fix and rerun `pinax commit`")
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;
    use crate::ports::MemoryIndex;

    fn path(p: &str) -> RelPath {
        RelPath::new(p).expect("a path")
    }

    fn run(index: &MemoryIndex<MemoryStore>, files: &MemoryStore, request: &Request) -> Result<Recorded, Refusal> {
        let encrypted = |p: &RelPath| !p.as_str().starts_with("plain/");
        commit(request, &Store { index, files, writer: files, encrypted: &encrypted })
    }

    #[test]
    fn the_log_entry_goes_into_both_copies_of_the_log() {
        let files = MemoryStore::new().with(path("log.md"), "# Log\n\n- 2026-01-14 — theirs\n- 2026-01-01 — old\n");
        let index = MemoryIndex::new(&[("log.md", "# Log\n\n- 2026-01-01 — old\n")], files.clone());
        let request = Request { log: Some("- 2026-01-15 — mine".into()), ..Request::default() };
        run(&index, &files, &request).expect("committed");
        assert_eq!(index.indexed("log.md").as_deref(), Some("# Log\n\n- 2026-01-15 — mine\n- 2026-01-01 — old\n"));
        assert_eq!(
            files.read_text(&path("log.md")).as_deref(),
            Ok("# Log\n\n- 2026-01-15 — mine\n- 2026-01-14 — theirs\n- 2026-01-01 — old\n")
        );
        assert_eq!(*index.commits.borrow(), ["log"]);
    }

    #[test]
    fn a_log_entry_refused_as_plaintext_leaves_everything() {
        let files = MemoryStore::new().with(path("projects/a.md"), "a").with(path("log.md"), "# Log\n");
        let index = MemoryIndex::new(&[], files.clone()).with_plain_filter();
        let request =
            Request {
                log: Some("- 2026-01-15 — x".into()), paths: vec![path("projects/a.md")], ..Request::default()
            };
        assert_eq!(run(&index, &files, &request).map_err(|r| r.code()), Err(RefusalCode::PlaintextStaged));
        assert_eq!((index.indexed("projects/a.md"), index.indexed("log.md")), (None, None), "nothing staged");
        assert_eq!(files.read_text(&path("log.md")).as_deref(), Ok("# Log\n"), "the working log as it was");
        assert!(index.commits.borrow().is_empty());
    }

    #[test]
    fn the_message_names_no_page_and_a_mechanical_one_is_marked() {
        let files = MemoryStore::new().with(path("projects/pat-doe.md"), "p").with(path("index.md"), "i");
        let index = MemoryIndex::new(&[], files.clone());
        run(
            &index,
            &files,
            &Request { paths: vec![path("projects/pat-doe.md"), path("index.md")], ..Request::default() },
        )
        .expect("committed");
        assert_eq!(*index.commits.borrow(), ["projects: 1 file"]);
        let files = MemoryStore::new().with(path("log.md"), "l");
        let index = MemoryIndex::new(&[], files.clone());
        let request = Request {
            message: Some(" pinax rotate-log: 2 entries\n".into()),
            paths: vec![path("log.md")],
            ..Request::default()
        };
        run(&index, &files, &request).expect("committed");
        assert_eq!(*index.commits.borrow(), ["pinax rotate-log: 2 entries\n\nPinax-Mechanical: true"]);
    }

    #[test]
    fn nothing_to_commit_is_refused() {
        let files = MemoryStore::new().with(path("a.md"), "a");
        let index = MemoryIndex::new(&[("a.md", "a")], files.clone());
        let refused = run(&index, &files, &Request { paths: vec![path("a.md")], ..Request::default() });
        assert_eq!(refused.map_err(|r| r.code()), Err(RefusalCode::NothingToCommit));
        assert!(index.commits.borrow().is_empty());
    }
}
