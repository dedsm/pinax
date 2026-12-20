//! What git says of the repository a folder is in (workspaces' DirProbe; brain.py `_git` calls in `workspace_of`,
//! 13410–13450).

use std::path::{Path, PathBuf};
use std::time::Duration;

use pinax_exec::tool::Tool;
use pinax_workspaces::ports::DirProbe;

use crate::cmd::Git;
use crate::repo::Repo;

// brain's `_git`: 5 s.
const LIMIT: Duration = Duration::from_secs(5);

/// git, run in one folder, which need be no store.
pub struct Probe {
    git: Git,
}

impl Probe {
    /// The probe of `dir`, git found as `tool` says.
    pub fn new(tool: Tool, dir: &Path) -> Probe {
        Probe { git: Git::new(tool, dir.to_path_buf()) }
    }

    fn said(&self, args: &[&str]) -> Option<String> {
        let out = self.git.run_for(args, Some(LIMIT)).ok()?;
        Some(String::from_utf8_lossy(&out).trim_end_matches('\n').to_owned())
    }
}

impl Repo {
    /// The probe of the folder `dir`, git found as the store's is.
    pub fn probe(&self, dir: &Path) -> Probe {
        Probe::new(self.git.tool().clone(), dir)
    }
}

impl DirProbe for Probe {
    fn toplevel(&self) -> Option<PathBuf> {
        if let Some(top) = self.said(&["rev-parse", "--show-toplevel"]).filter(|t| !t.is_empty()) {
            return Some(PathBuf::from(top));
        }
        // A bare repository with its worktrees inside it has no top level, but it is still that repository: it is
        // known by its git directory, so its remotes are read.
        let said = self.said(&["rev-parse", "--is-bare-repository", "--absolute-git-dir"])?;
        match said.split_once('\n') {
            Some(("true", dir)) if !dir.is_empty() => Some(PathBuf::from(dir)),
            _ => None,
        }
    }

    fn remotes(&self) -> Vec<(String, String)> {
        remotes(&self.said(&["remote", "-v"]).unwrap_or_default())
    }

    fn root_commits(&self) -> Vec<String> {
        let said = self.said(&["rev-list", "--max-parents=0", "HEAD"]).unwrap_or_default();
        said.split_whitespace().map(str::to_owned).collect()
    }
}

fn remotes(listing: &str) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    for line in listing.lines() {
        let Some((name, rest)) = line.split_once('\t') else { continue };
        let Some(url) = rest.strip_suffix(" (fetch)") else { continue };
        if !found.iter().any(|(n, _)| n == name) {
            found.push((name.to_owned(), url.to_owned()));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_remote_with_its_fetch_url() {
        let listing =
            "origin\thttps://e.com/a b (fetch)\norigin\tgit@e.com:a (push)\nup\t/srv/r (fetch)\nup\t/srv/r (push)\n";
        assert_eq!(
            remotes(listing),
            [("origin".to_owned(), "https://e.com/a b".to_owned()), ("up".to_owned(), "/srv/r".to_owned())]
        );
        assert_eq!(remotes(""), Vec::<(String, String)>::new());
    }
}
