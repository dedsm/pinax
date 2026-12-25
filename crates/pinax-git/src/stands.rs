use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use pinax_kernel::relpath::RelPath;
use walkdir::WalkDir;

use crate::draft::id_of;

pub(crate) type At = Option<[i64; 6]>;

pub(crate) type Stood = Arc<BTreeMap<RelPath, At>>;

pub(crate) const MODIFIED: usize = 2;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Stands {
    pub(crate) setup: Vec<Option<String>>,
    pub(crate) head: BTreeMap<PathBuf, At>,
    remote: BTreeMap<PathBuf, At>,
    index: At,
    files: Option<Stood>,
}

pub(crate) fn at(file: &Path) -> At {
    let meta = fs::metadata(file).ok()?;
    let id = i64::try_from(meta.ino()).unwrap_or_default();
    let size = i64::try_from(meta.size()).unwrap_or_default();
    Some([id, size, meta.mtime(), meta.mtime_nsec(), meta.ctime(), meta.ctime_nsec()])
}

fn of_the_person() -> Vec<PathBuf> {
    let home = std::env::home_dir().unwrap_or_default();
    let config = std::env::var_os("XDG_CONFIG_HOME").map_or_else(|| home.join(".config"), PathBuf::from);
    let named = std::env::var_os("GIT_CONFIG_GLOBAL").map(PathBuf::from);
    named.into_iter().chain([home.join(".gitconfig"), config.join("git/config")]).collect()
}

impl Stands {
    pub(crate) fn with(self, store: &Path, listed: &[RelPath]) -> Stands {
        Stands { files: Some(stood(store, listed)), ..self }
    }

    pub(crate) fn files(&self) -> Option<Stood> {
        self.files.clone()
    }

    pub(crate) fn knows_the_files(&self) -> bool {
        self.files.is_some()
    }

    pub(crate) fn has_the_files_of(&self, other: &Stands) -> bool {
        self.files == other.files
    }

    pub(crate) fn has_the_remote_of(&self, other: &Stands) -> bool {
        self.remote == other.remote
    }

    pub(crate) fn with_the_files_of(self, store: &Path, other: Option<&Stands>) -> Stands {
        let known = other.and_then(|other| other.files.as_ref());
        let listed: Vec<RelPath> = known.map(|files| files.keys().cloned().collect()).unwrap_or_default();
        self.with(store, &listed)
    }

    pub(crate) fn has_the_index_of(&self, other: &Stands) -> bool {
        self.index == other.index
    }

    pub(crate) fn of(git_dir: &Path, store: &Path) -> Stands {
        let own = ["config", "config.worktree", "commondir", "shallow", "info/attributes", crate::repo::KEY];
        let setup =
            own.iter().map(|name| git_dir.join(name)).chain([store.join(".gitattributes")]).chain(of_the_person());
        let common = common_dir(git_dir);
        let under = |refs: &str| {
            let walked = WalkDir::new(common.join(refs)).into_iter().filter_map(Result::ok);
            walked.map(|entry| entry.into_path()).map(|file| (file.clone(), at(&file))).collect::<BTreeMap<_, _>>()
        };
        let mut head = under("refs/heads");
        head.extend([git_dir.join("HEAD"), common.join("packed-refs")].map(|file| (file.clone(), at(&file))));
        Stands {
            setup: setup.map(|file| Some(id_of(&fs::read(file).ok()?))).collect(),
            head,
            remote: under("refs/remotes"),
            index: at(&git_dir.join("index")),
            files: None,
        }
    }
}

pub(crate) fn stood(store: &Path, listed: &[RelPath]) -> Stood {
    Arc::new(listed.iter().map(|path| (path.clone(), at(&store.join(path.as_str())))).collect())
}

fn common_dir(git_dir: &Path) -> PathBuf {
    fs::read_to_string(git_dir.join("commondir"))
        .map_or_else(|_| git_dir.to_path_buf(), |common| git_dir.join(common.trim_end()))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Tip {
    pub(crate) branch: Option<String>,
    pub(crate) id: String,
}

fn is_id(text: &str) -> bool {
    matches!(text.len(), 40 | 64) && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

// D-067
pub(crate) fn tip(git_dir: &Path) -> Option<Tip> {
    let read = |file: PathBuf| Some(fs::read_to_string(file).ok()?.trim_end().to_owned());
    let head = read(git_dir.join("HEAD"))?;
    let Some(branch) = head.strip_prefix("ref: refs/heads/") else {
        return is_id(&head).then_some(Tip { branch: None, id: head });
    };
    let id = read(common_dir(git_dir).join("refs/heads").join(branch)).filter(|id| is_id(id))?;
    Some(Tip { branch: Some(branch.to_owned()), id })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::tests::{git, repo};

    #[test]
    fn the_tip_read_is_the_one_git_names_and_one_no_file_holds_is_asked_of_git() {
        let (dir, repo) = repo(&[("a.md", "a\n")]);
        let at = dir.path().join(".git");
        let asked = |args: &[&str]| {
            repo.forget();
            let out = repo.git.run(args).ok().expect("an answer");
            String::from_utf8(out).expect("text").trim().to_owned()
        };
        let named = || asked(&["rev-parse", "HEAD"]);
        let branch = asked(&["symbolic-ref", "--short", "HEAD"]);
        assert_eq!(tip(&at), Some(Tip { branch: Some(branch), id: named() }));
        git(dir.path(), &["checkout", "-q", "--detach"]);
        assert_eq!(tip(&at), Some(Tip { branch: None, id: named() }));
        git(dir.path(), &["checkout", "-q", "-b", "a/b"]);
        assert_eq!(tip(&at), Some(Tip { branch: Some("a/b".to_owned()), id: named() }));
        git(dir.path(), &["pack-refs", "--all"]);
        assert_eq!(tip(&at), None);
        git(dir.path(), &["checkout", "-q", "--orphan", "none"]);
        assert_eq!(tip(&at), None);
    }
}
