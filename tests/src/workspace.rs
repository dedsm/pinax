//! Workspaces: the directories a session starts in, made under the sandbox's home (git repositories with the remotes
//! a test names, or plain folders), and a store that keeps workspaces (its workspaces.md as `pinax init` writes it).
//! A path a run prints is the directory as pinax names it, its links resolved (`resolved`): the sandbox is reached
//! through a link (see the crate's doc), so the path a test built is not the one pinax prints.

use std::fs;
use std::path::{Path, PathBuf};

use crate::{Sandbox, SetUp};

/// workspaces.md as `pinax init` writes it: the scaffold's prose, then its two empty sections.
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
    /// Makes the store's path a store `check` finds clean that keeps workspaces: the stamp, PERSONAL.md and
    /// workspaces.md (`WORKSPACES`), so `contexts.workspaces = auto` is on.
    pub fn workspaces_store(&self) {
        self.clean_store();
        self.write("workspaces.md", WORKSPACES);
    }

    /// Makes the folder `~/<rel>` (and its parents) under the sandbox's home; its path.
    #[track_caller]
    pub fn home_dir(&self, rel: &str) -> PathBuf {
        let dir = self.home().join(rel);
        fs::create_dir_all(&dir).set_up(&format!("making {}", dir.display()));
        dir
    }

    /// Makes `~/<rel>` a git repository with one commit and each of `remotes` (name, URL) added; its path.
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

    /// The first 12 hex digits of the root commit of the repository at `dir`: its identity without a remote
    /// (`git:<root[:12]>`).
    #[track_caller]
    pub fn root_commit(&self, dir: &Path) -> String {
        let run = self.git_in(dir, &["rev-list", "--max-parents=0", "HEAD"]).set_up();
        run.stdout.trim().chars().take(12).collect()
    }
}

/// `path` as pinax prints it: every link in it resolved.
#[track_caller]
pub fn resolved(path: &Path) -> String {
    fs::canonicalize(path).set_up(&format!("resolving {}", path.display())).display().to_string()
}
