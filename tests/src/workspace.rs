use std::fs;
use std::path::{Path, PathBuf};

use crate::{Sandbox, SetUp};

pub const WORKSPACES: &str = "# Workspaces

Which repositories and directories this pinax tracks, ignores, or will ask about
later — see `.agents/rules/workspaces.md`. Tracked ones are not listed here: a
page claims a workspace in its `repos:` frontmatter (`pinax track <page>`), and
`pinax where --all` prints every claim. The two sections below are written by
`pinax ignore` and `pinax snooze`; keep them last and edit them only through the CLI.

## Ignored

_(none)_

## Snoozed

_(none)_
";

impl Sandbox {
    pub fn workspaces_store(&self) {
        self.clean_store();
        self.write("workspaces.md", WORKSPACES);
    }

    #[track_caller]
    pub fn home_dir(&self, rel: &str) -> PathBuf {
        let dir = self.home().join(rel);
        fs::create_dir_all(&dir).set_up(&format!("making {}", dir.display()));
        dir
    }

    #[track_caller]
    pub fn repo_at(&self, rel: &str, remotes: &[(&str, &str)]) -> PathBuf {
        let dir = self.home_dir(rel);
        self.git_init_at(&dir);
        fs::write(dir.join("README.md"), "# repo\n").set_up("a file to commit");
        self.commit_all_at(&dir, "first");
        for (name, url) in remotes {
            self.git_in(&dir, &["remote", "add", name, url]).set_up();
        }
        dir
    }

    #[track_caller]
    pub fn root_commit(&self, dir: &Path) -> String {
        let run = self.git_in(dir, &["rev-list", "--max-parents=0", "HEAD"]).set_up();
        run.stdout.trim().chars().take(12).collect()
    }
}

#[track_caller]
pub fn resolved(path: &Path) -> String {
    fs::canonicalize(path).set_up(&format!("resolving {}", path.display())).display().to_string()
}
