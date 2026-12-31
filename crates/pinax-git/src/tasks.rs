use std::borrow::Cow;
use std::path::Path;

use pinax_encryption::ports::RepoProbe;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::StoreFiles;
use pinax_tasks::ports::{Folder, LastChange, Place, TASKS, Tasks};
use pinax_tasks::task::{Remedy, Unread};

use crate::repo::Repo;

// D-098
pub struct StoreTasks<'a> {
    pub repo: &'a Repo,
    pub files: &'a dyn StoreFiles,
    pub listed: &'a dyn Fn() -> Vec<RelPath>,
}

pub fn reason(said: &str) -> String {
    let mut lines = said.lines().map(str::trim).filter(|line| !line.is_empty());
    let reasons = ["error: ", "fatal: "];
    let named = lines.clone().find_map(|line| reasons.iter().find_map(|mark| line.strip_prefix(mark)));
    named.or_else(|| lines.next()).unwrap_or("git did not say why").trim_end_matches([':', '.']).to_owned()
}

pub(crate) fn told(repo: &Repo) -> String {
    let store = repo.git.store();
    quoted(&store.canonicalize().unwrap_or_else(|_| store.to_path_buf()))
}

fn quoted(path: &Path) -> String {
    let text = path.to_string_lossy();
    shlex::try_quote(&text).map_or_else(|_| text.to_string(), Cow::into_owned)
}

impl Tasks for StoreTasks<'_> {
    fn ids(&self, folder: Folder) -> Result<Vec<String>, Unread> {
        let of_the_folder = |path: RelPath| {
            let place = Place::parse(path.as_str().strip_prefix(TASKS)?.strip_prefix('/')?)?;
            (place.folder == folder).then_some(place.id)
        };
        Ok((self.listed)().into_iter().filter_map(of_the_folder).collect())
    }

    fn text(&self, place: &Place) -> Result<String, Unread> {
        self.files
            .read_text(&place.path())
            .map_err(|why| Unread { why: format!("{place}: {why}"), remedy: Some(Remedy::Says(self.put_back(place))) })
    }

    fn put_back(&self, place: &Place) -> String {
        format!("git -C {} checkout -- {}", told(self.repo), quoted(Path::new(place.path().as_str())))
    }

    fn last_change(&self, place: &Place) -> Result<LastChange, Unread> {
        if !RepoProbe::has_head(self.repo) {
            return Ok(LastChange(0));
        }
        let out = self.repo.asked(&["rev-list", "--count", "HEAD", "--", place.path().as_str()]);
        let changes = out.map_err(|why| Unread { why, remedy: None })?;
        changes.parse().map(LastChange).map_err(|_| Unread { why: format!("git counted {changes:?}"), remedy: None })
    }
}
