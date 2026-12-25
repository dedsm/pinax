use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use pinax_commits::ports::{HeldIndex, HoldError, HoldIndex, Index, IndexError, Recorded, Stands, Unfinished};
use pinax_kernel::relpath::RelPath;
use tempfile::TempPath;

use crate::listing::entries;
use crate::repo::Repo;

const BEGUN: [(&str, Unfinished); 5] = [
    ("MERGE_HEAD", Unfinished::Merge),
    ("CHERRY_PICK_HEAD", Unfinished::CherryPick),
    ("REVERT_HEAD", Unfinished::Revert),
    ("rebase-merge", Unfinished::Rebase),
    ("rebase-apply", Unfinished::Rebase),
];

struct Held {
    lock: TempPath,
    index: PathBuf,
    real: Repo,
    commit: Repo,
    before: Vec<(String, String)>,
    _commit_index: TempPath,
}

fn failed(what: &Path) -> impl Fn(io::Error) -> String {
    move |why| format!("{}: {why}", what.display())
}

fn copied(index: &Path, dir: &Path) -> Result<TempPath, String> {
    let to = tempfile::Builder::new().prefix("pinax-index-").tempfile_in(dir).map_err(failed(dir))?.into_temp_path();
    fs::copy(index, &to).map_err(failed(index))?;
    Ok(to)
}

fn listed(listing: &[u8]) -> Vec<(String, String)> {
    entries(listing).map(|([mode, _, id], path)| (path.to_owned(), format!("{mode},{id}"))).collect()
}

fn entry<'e>(entries: &'e [(String, String)], path: &RelPath) -> Option<&'e str> {
    entries.iter().find(|(at, _)| at == path.as_str()).map(|(_, entry)| entry.as_str())
}

impl Repo {
    fn over(&self, index: Option<PathBuf>) -> Repo {
        let own_index = OnceLock::new();
        let _ = own_index.set(index);
        Repo { own_index, hook_index: None, ..self.remembering_nothing() }
    }

    fn at_head(&self) -> Result<Vec<(String, String)>, IndexError> {
        self.index_output(crate::repo::HEAD_TREE).map(|listing| listed(&listing))
    }

    fn in_the_index(&self, path: &RelPath) -> Result<Vec<String>, IndexError> {
        let listing = self.index_output(["ls-files", "-s", "-z", "--", path.as_str()])?;
        let own = entries(&listing).filter(|(_, at)| *at == path.as_str());
        Ok(own
            .map(|([mode, id, stage], _)| if stage == "0" { format!("{mode},{id}") } else { stage.to_owned() })
            .collect())
    }
}

impl HoldIndex for Repo {
    // D-055
    fn hold(&self) -> Result<Box<dyn HeldIndex + '_>, HoldError> {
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
        if let Some((_, what)) = BEGUN.iter().find(|(name, _)| dir.join(name).exists()) {
            return Err(HoldError::Unfinished(*what));
        }
        let commit_index = copied(&index, dir).map_err(HoldError::Git)?;
        let commit = self.over(Some(commit_index.to_path_buf()));
        commit.index_output(["read-tree", "--reset", "HEAD"]).map_err(git)?;
        let before = commit.at_head().map_err(git)?;
        let held = Held { lock, index, real: self.over(None), commit, before, _commit_index: commit_index };
        Ok(Box::new(held))
    }
}

impl HeldIndex for Held {
    fn of_the_commit(&self) -> &dyn Index {
        &self.commit
    }

    fn stands(&self, path: &RelPath) -> Result<Stands, IndexError> {
        let staged = self.real.in_the_index(path)?;
        Ok(match entry(&self.before, path) {
            None if staged.is_empty() => Stands::Unknown,
            Some(head) if staged == [head] => Stands::Committed,
            _ => Stands::Staged,
        })
    }

    fn commit(&self, message: &str, told: (&str, &str)) -> Result<Recorded, IndexError> {
        self.commit.recorded(message, &[told])
    }

    fn is_committed(&self, path: &RelPath, id: Option<&str>) -> Result<bool, IndexError> {
        let now = self.commit.at_head()?;
        let held = entry(&now, path).and_then(|entry| entry.split_once(',')).map(|(_, id)| id);
        Ok(held == id)
    }

    fn follow(self: Box<Self>, paths: &[RelPath]) -> Result<(), IndexError> {
        let Held { lock, index, real, commit, before, _commit_index } = *self;
        let dir = index.parent().unwrap_or(&index);
        let next = copied(&index, dir).map_err(IndexError::Git)?;
        let now = commit.at_head()?;
        let moved = real.over(Some(next.to_path_buf()));
        for path in paths {
            let (was, is) = (entry(&before, path), entry(&now, path));
            if was == is || real.in_the_index(path)?.iter().map(String::as_str).ne(was) {
                continue;
            }
            match is {
                Some(entry) => {
                    moved.index_output(["update-index", "--add", "--cacheinfo", &format!("{entry},{path}")])?
                }
                None => moved.index_output(["update-index", "--force-remove", "--", path.as_str()])?,
            };
        }
        let written = || -> io::Result<()> {
            let mut to = File::create(&lock)?;
            io::copy(&mut File::open(&next)?, &mut to)?;
            to.set_permissions(fs::metadata(&index)?.permissions())?;
            to.sync_all()?;
            lock.persist(&index)?;
            Ok(())
        };
        written().map_err(|why| IndexError::Git(failed(&index)(why)))
    }
}

#[cfg(test)]
mod tests {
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
        let commit = held.of_the_commit();
        let blob = commit.hash(at, text).expect("hashed");
        commit.place(at, &blob.id).expect("placed");
    }

    #[test]
    fn a_commit_apart_holds_what_was_placed_and_leaves_the_rest_of_the_index() {
        let (dir, repo) = committing(&[("a.md", "a\n"), ("b.md", "b\n"), ("index.md", "i\n")]);
        fs::write(dir.path().join("b.md"), "staged\n").expect("written");
        fs::write(dir.path().join("new.md"), "new\n").expect("written");
        git(dir.path(), &["add", "b.md", "new.md"]);
        let held = repo.hold().unwrap_or_else(|why| panic!("{why:?}"));
        assert!(matches!(repo.hold(), Err(HoldError::Taken)), "held once at a time");
        let stands = ["a.md", "b.md", "new.md", "none.md"].map(|at| held.stands(&path(at)).expect("told"));
        assert_eq!(stands, [Stands::Committed, Stands::Staged, Stands::Staged, Stands::Unknown]);
        placed(held.as_ref(), &path("a.md"), "A\n");
        placed(held.as_ref(), &path("index.md"), "I\n");
        let placed = held.of_the_commit().hash(&path("a.md"), "A\n").expect("hashed").id;
        assert_eq!(held.is_committed(&path("a.md"), Some(&placed)), Ok(false));
        assert!(held.commit("store: 1 file", ("PINAX_HOOK_PUSH", "defer")).expect("ran").ok);
        assert_eq!(held.is_committed(&path("a.md"), Some(&placed)), Ok(true));
        assert_eq!(held.is_committed(&path("b.md"), Some(&placed)), Ok(false));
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
        let held = repo.hold().unwrap_or_else(|why| panic!("{why:?}"));
        placed(held.as_ref(), &path("a.md"), "A\n");
        drop(held);
        fs::write(dir.path().join(".git/REVERT_HEAD"), "x").expect("written");
        assert!(matches!(repo.hold(), Err(HoldError::Unfinished(Unfinished::Revert))));
        assert_eq!(fs::read(dir.path().join(".git/index")).expect("an index"), before);
        assert_eq!(left_behind(dir.path()), Vec::<String>::new());
    }

    #[test]
    fn a_file_added_and_one_removed_are_in_the_commit_and_the_index_follows() {
        let (dir, repo) = committing(&[("a.md", "a\n")]);
        let held = repo.hold().unwrap_or_else(|why| panic!("{why:?}"));
        placed(held.as_ref(), &path("b.md"), "b\n");
        assert_eq!(held.is_committed(&path("a.md"), None), Ok(false));
        held.of_the_commit().remove(&path("a.md")).expect("removed");
        assert!(held.commit("store: 2 files", ("PINAX_HOOK_PUSH", "defer")).expect("ran").ok);
        assert_eq!(held.is_committed(&path("a.md"), None), Ok(true));
        held.follow(&[path("a.md"), path("b.md")]).expect("followed");
        let repo = repo.remembering_nothing();
        assert_eq!(Index::listed(&repo), Ok(vec![path("b.md")]));
        assert_eq!(Index::staged(&repo, false), Ok(Vec::new()));
        assert_eq!(left_behind(dir.path()), Vec::<String>::new());
    }

    #[test]
    fn a_file_s_mode_is_kept() {
        let (dir, repo) = committing(&[("a.md", "a\n")]);
        git(dir.path(), &["update-index", "--chmod=+x", "a.md"]);
        git(dir.path(), &["commit", "-q", "-m", "x"]);
        let held = repo.hold().unwrap_or_else(|why| panic!("{why:?}"));
        placed(held.as_ref(), &path("a.md"), "A\n");
        assert!(held.commit("store: 1 file", ("PINAX_HOOK_PUSH", "defer")).expect("ran").ok);
        held.follow(&[path("a.md")]).expect("followed");
        assert!(repo.remembering_nothing().in_the_index(&path("a.md")).expect("read")[0].starts_with("100755,"));
    }
}
