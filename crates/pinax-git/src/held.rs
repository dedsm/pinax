use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime};

use pinax_commits::ports::{
    HeldIndex, HoldError, HoldIndex, Holds, Index, IndexError, Judge, Judged, Recorded, Stands, Unfinished,
};
use pinax_encryption::ports::RepoProbe;
use pinax_kernel::relpath::RelPath;
use tempfile::TempPath;

use crate::draft::{Draft, of_info};
use crate::index::unlisted;
use crate::repo::Repo;
use crate::staged::Snapshot;

const A_WHILE: Duration = Duration::from_secs(60);

const BEGUN: [(&str, Unfinished); 5] = [
    ("MERGE_HEAD", Unfinished::Merge),
    ("CHERRY_PICK_HEAD", Unfinished::CherryPick),
    ("REVERT_HEAD", Unfinished::Revert),
    ("rebase-merge", Unfinished::Rebase),
    ("rebase-apply", Unfinished::Rebase),
];

struct Held<'a> {
    of: &'a Repo,
    lock: TempPath,
    index: PathBuf,
    real: Repo,
    commit: Repo,
    before: Arc<Snapshot>,
    is_whole: bool,
    copy: TempPath,
}

fn failed(what: &Path) -> impl Fn(io::Error) -> String {
    move |why| format!("{}: {why}", what.display())
}

fn copied(index: &Path, dir: &Path) -> Result<TempPath, String> {
    let to = tempfile::Builder::new().prefix("pinax-index-").tempfile_in(dir).map_err(failed(dir))?.into_temp_path();
    let copy = || {
        fs::copy(index, &to)?;
        File::open(&to)?.set_modified(fs::metadata(index)?.modified()?)
    };
    match copy() {
        Err(why) if why.kind() == ErrorKind::NotFound => fs::remove_file(&to).map_err(failed(&to))?,
        copied => copied.map_err(failed(index))?,
    }
    Ok(to)
}

fn moves(index: &Path, dates: SystemTime) -> io::Result<()> {
    File::open(index)?.set_modified(dates)
}

impl Repo {
    fn over(&self, index: Option<PathBuf>) -> Repo {
        let own_index = OnceLock::new();
        let _ = own_index.set(index);
        Repo { own_index, hook_index: None, draft: None, ..self.beside() }
    }
}

impl HoldIndex for Repo {
    // D-055
    fn hold(&self, holds: Holds) -> Result<Box<dyn HeldIndex + '_>, HoldError> {
        let git = |why: IndexError| HoldError::Git(why.to_string());
        let dir = self.git_directory().map_err(|out| HoldError::Git(out.detail().unwrap_or_default().to_owned()))?;
        let index = dir.join("index");
        let lock = dir.join("index.lock");
        match OpenOptions::new().write(true).create_new(true).open(&lock) {
            Ok(_) => {}
            Err(why) if why.kind() == ErrorKind::AlreadyExists => return Err(HoldError::Taken),
            Err(why) => return Err(HoldError::Git(failed(&lock)(why))),
        }
        let lock = TempPath::try_from_path(lock).map_err(|why| HoldError::Git(why.to_string()))?;
        let is_of_the_last_commit = holds == Holds::TheLastCommit;
        if is_of_the_last_commit && let Some((_, what)) = BEGUN.iter().find(|(name, _)| dir.join(name).exists()) {
            return Err(HoldError::Unfinished(*what));
        }
        self.git.as_it_stands(dir, None);
        let real = self.over(None);
        let before = real.snapshot().map_err(unlisted).map_err(git)?;
        real.reads_what_is_clean(&before, &[]).map_err(unlisted).map_err(git)?;
        let copy = copied(&index, dir).map_err(HoldError::Git)?;
        let mut commit = self.over(Some(copy.to_path_buf()));
        let is_whole = !is_of_the_last_commit || before.staged().is_empty();
        if is_whole {
            let same = before.over(&copy);
            commit.snapshot = Mutex::new(Some(Ok(Arc::new(same))));
        } else {
            let last: &[&str] = if RepoProbe::has_head(self) { &["--reset", "HEAD"] } else { &["--empty"] };
            commit.staging([&["read-tree"], last].concat(), Vec::new()).map_err(git)?;
        }
        commit.draft = Some(Draft::default());
        Ok(Box::new(Held { of: self, lock, index, real, commit, before, is_whole, copy }))
    }
}

impl HeldIndex for Held<'_> {
    fn of_the_commit(&self) -> &dyn Index {
        &self.commit
    }

    fn stands(&self, path: &RelPath) -> Result<Stands, IndexError> {
        let path = path.as_str();
        Ok(match (self.before.entry(path), self.before.head_entry(path)) {
            _ if self.before.unmerged.contains(path) => Stands::Staged,
            (None, None) => Stands::Unknown,
            (staged, head) if staged == head => Stands::Committed,
            _ => Stands::Staged,
        })
    }

    fn judged(&self, judge: Judge<'_>) -> Judged {
        judge(&self.commit)
    }

    // D-067
    fn commit(&self, message: &str) -> Result<Recorded, IndexError> {
        self.commit.settles()?;
        let failed = |why| IndexError::Git(failed(&self.copy)(why));
        let written = fs::metadata(&self.copy).and_then(|copy| copy.modified()).map_err(failed)?;
        moves(&self.copy, written + A_WHILE).map_err(failed)?;
        let recorded = self.commit.recorded(message);
        moves(&self.copy, written).map_err(failed)?;
        recorded
    }

    fn follow(self: Box<Self>, paths: &[RelPath]) -> Result<(), IndexError> {
        let Held { of, lock, index, real, commit, before, is_whole, copy } = *self;
        let next = if is_whole {
            copy
        } else {
            let next = copied(&index, index.parent().unwrap_or(&index)).map_err(IndexError::Git)?;
            let now = commit.snapshot().map_err(unlisted)?;
            let is_theirs =
                |path: &str| before.entry(path) != before.head_entry(path) || before.unmerged.contains(path);
            let moved = paths.iter().filter(|path| !is_theirs(path.as_str()));
            let moved = moved.filter(|path| now.entry(path.as_str()) != before.entry(path.as_str()));
            let entries: String = moved.map(|path| of_info(now.entry(path.as_str()), path)).collect();
            real.over(Some(next.to_path_buf()))
                .staging(["update-index", "-z", "--index-info"], entries.into_bytes())?;
            next
        };
        let written = || -> io::Result<()> {
            let mut to = File::create(&lock)?;
            io::copy(&mut File::open(&next)?, &mut to)?;
            if let Ok(index) = fs::metadata(&index) {
                to.set_permissions(index.permissions())?;
            }
            to.sync_all()?;
            to.set_modified(fs::metadata(&next)?.modified()?)?;
            lock.persist(&index)?;
            Ok(())
        };
        let written = written().map_err(|why| IndexError::Git(failed(&index)(why)));
        real.git.staged_elsewhere();
        of.reads_the_index_again();
        written
    }
}

#[cfg(test)]
mod tests {
    use pinax_gate::ports::StagedTree;

    use super::*;
    use crate::repo::tests::{git, repo};

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn committing(files: &[(&str, &str)]) -> (tempfile::TempDir, Repo) {
        let (dir, repo) = repo(files);
        for (key, value) in [("user.name", "t"), ("user.email", "t@pinax.invalid"), ("commit.gpgsign", "false")] {
            git(dir.path(), &["config", key, value]);
        }
        (dir, repo)
    }

    fn left_behind(dir: &Path) -> Vec<String> {
        let names = fs::read_dir(dir.join(".git")).expect("a directory").flatten().map(|entry| entry.file_name());
        names
            .filter_map(|name| name.into_string().ok())
            .filter(|name| name.contains("index") && name != "index")
            .collect()
    }

    fn placed(held: &dyn HeldIndex, at: &RelPath, text: &str) {
        held.of_the_commit().place(&[(at.clone(), text.to_owned())]).expect("placed");
    }

    #[test]
    fn a_commit_apart_holds_what_was_placed_and_leaves_the_rest_of_the_index() {
        let (dir, repo) = committing(&[("a.md", "a\n"), ("b.md", "b\n"), ("index.md", "i\n")]);
        fs::write(dir.path().join("b.md"), "staged\n").expect("written");
        fs::write(dir.path().join("new.md"), "new\n").expect("written");
        git(dir.path(), &["add", "b.md", "new.md"]);
        let held = repo.hold(Holds::TheLastCommit).unwrap_or_else(|why| panic!("{why:?}"));
        assert!(matches!(repo.hold(Holds::TheLastCommit), Err(HoldError::Taken)), "held once at a time");
        let stands = ["a.md", "b.md", "new.md", "none.md"].map(|at| held.stands(&path(at)).expect("told"));
        assert_eq!(stands, [Stands::Committed, Stands::Staged, Stands::Staged, Stands::Unknown]);
        placed(held.as_ref(), &path("a.md"), "A\n");
        placed(held.as_ref(), &path("index.md"), "I\n");
        assert!(held.commit("store: 1 file").expect("ran").ok);
        held.follow(&[path("a.md"), path("index.md"), path("b.md")]).expect("followed");
        let repo = repo.remembering_nothing();
        assert_eq!(Index::staged(&repo, false), Ok(vec!["b.md".to_owned(), "new.md".to_owned()]));
        assert_eq!(repo.staged_text(&path("a.md")), Ok(Some("A\n".to_owned())));
        assert_eq!(repo.staged_text(&path("b.md")), Ok(Some("staged\n".to_owned())));
        assert_eq!(left_behind(dir.path()), Vec::<String>::new());
    }

    #[test]
    fn an_index_let_go_is_as_it_was_and_one_that_cannot_be_held_is_left() {
        let (dir, repo) = committing(&[("a.md", "a\n")]);
        let before = fs::read(dir.path().join(".git/index")).expect("an index");
        let held = repo.hold(Holds::TheLastCommit).unwrap_or_else(|why| panic!("{why:?}"));
        placed(held.as_ref(), &path("a.md"), "A\n");
        drop(held);
        fs::write(dir.path().join(".git/REVERT_HEAD"), "x").expect("written");
        assert!(matches!(repo.hold(Holds::TheLastCommit), Err(HoldError::Unfinished(Unfinished::Revert))));
        assert_eq!(fs::read(dir.path().join(".git/index")).expect("an index"), before);
        assert_eq!(left_behind(dir.path()), Vec::<String>::new());
    }

    #[test]
    fn a_file_added_and_one_removed_are_in_the_commit_and_the_index_follows() {
        let (dir, repo) = committing(&[("a.md", "a\n")]);
        let held = repo.hold(Holds::TheLastCommit).unwrap_or_else(|why| panic!("{why:?}"));
        assert_eq!(StagedTree::head_ids(&repo).expect("read").into_keys().collect::<Vec<_>>(), [path("a.md")]);
        placed(held.as_ref(), &path("b.md"), "b\n");
        held.of_the_commit().remove(&path("a.md")).expect("removed");
        assert!(held.commit("store: 2 files").expect("ran").ok);
        held.follow(&[path("a.md"), path("b.md")]).expect("followed");
        assert_eq!(StagedTree::head_ids(&repo).expect("read").into_keys().collect::<Vec<_>>(), [path("b.md")]);
        assert_eq!(Index::listed(&repo), Ok(vec![path("b.md")]));
        assert_eq!(Index::staged(&repo, false), Ok(Vec::new()));
        assert_eq!(left_behind(dir.path()), Vec::<String>::new());
    }

    #[test]
    fn a_file_s_mode_is_kept() {
        let (dir, repo) = committing(&[("a.md", "a\n")]);
        git(dir.path(), &["update-index", "--chmod=+x", "a.md"]);
        git(dir.path(), &["commit", "-q", "-m", "x"]);
        let held = repo.hold(Holds::TheLastCommit).unwrap_or_else(|why| panic!("{why:?}"));
        placed(held.as_ref(), &path("a.md"), "A\n");
        assert!(held.commit("store: 1 file").expect("ran").ok);
        held.follow(&[path("a.md")]).expect("followed");
        assert!(
            repo.remembering_nothing()
                .snapshot()
                .expect("read")
                .entry("a.md")
                .is_some_and(|(mode, _)| mode == "100755")
        );
    }
}
