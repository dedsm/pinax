use pinax_capture::log;
use pinax_kernel::message::{self, has_mechanical_trailer, is_mechanical, mechanical};
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles, StoreWriter, log_path};
use pinax_links::generated::GeneratedFile;

use crate::ports::{Index, Recorded};
use crate::writeset::{WriteSet, checked_blob, generated_files, git_refusal};

#[derive(Clone, Debug, Default)]
pub struct Request {
    pub message: Option<String>,
    pub log: Option<String>,
    pub paths: Vec<RelPath>,
}

pub struct Store<'a> {
    pub index: &'a dyn Index,
    pub files: &'a dyn StoreFiles,
    pub writer: &'a dyn StoreWriter,
    pub generated: &'a [&'a dyn GeneratedFile],
    pub encrypted: &'a dyn Fn(&RelPath) -> bool,
}

// D-042
pub fn commit(request: &Request, store: &Store<'_>) -> Result<Recorded, Refusal> {
    let mut paths = request.paths.clone();
    paths.sort();
    paths.dedup();
    let entry = request.log.as_deref();
    let log = log_path();
    if entry.is_some() && paths.contains(&log) {
        return Err(Refusal::new(RefusalCode::BadValue, "pass log.md OR --log, not both"));
    }
    let generated = generated_files(store.generated);
    let set = WriteSet::claim(&paths, &generated, store.files, store.index)?;
    let (set, working) = match entry {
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
            let blob =
                checked_blob(&log, &log::insert(staged.as_deref(), entry), (store.encrypted)(&log), store.index)?;
            (set.with_log(blob), Some(log::insert(working.as_deref(), entry)))
        }
        None => (set, None),
    };
    set.stage(store.index)?;
    if let Some(working) = &working {
        store
            .writer
            .write(&log, working.as_bytes())
            .map_err(|e| Refusal::new(RefusalCode::BadValue, format!("{log}: cannot be written ({e})")))?;
    }
    if !store.index.has_staged().map_err(git_refusal)? {
        return Err(nothing_to_commit());
    }
    let text = match request.message.as_deref().filter(|m| !m.is_empty()) {
        Some(given) if is_mechanical(given) && !has_mechanical_trailer(given) => mechanical(given.trim()),
        Some(given) => given.to_owned(),
        None => {
            let names = store.index.staged(false).map_err(git_refusal)?;
            let content: Vec<&str> =
                names.iter().map(String::as_str).filter(|n| !generated.iter().any(|g| g.as_str() == *n)).collect();
            let named = if content.is_empty() { names.iter().map(String::as_str).collect() } else { content };
            let with_log = working.is_some() || named.contains(&log.as_str());
            message::generated(named.into_iter().filter(|n| *n != log.as_str()), with_log)
                .ok_or_else(nothing_to_commit)?
        }
    };
    store.index.commit(&text).map_err(git_refusal)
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
    use crate::ports::MemoryIndex;

    fn path(p: &str) -> RelPath {
        RelPath::new(p).expect("a path")
    }

    fn run(index: &MemoryIndex<MemoryStore>, files: &MemoryStore, request: &Request) -> Result<Recorded, Refusal> {
        let encrypted = |p: &RelPath| !p.as_str().starts_with("plain/");
        commit(request, &Store { index, files, writer: files, generated: &[], encrypted: &encrypted })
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
