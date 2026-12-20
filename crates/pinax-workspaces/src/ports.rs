//! The port Workspaces reaches git through: what git says of the repository a folder is in. The git adapter
//! implements it; the domain's tests hold an in-memory probe.

use std::path::PathBuf;

/// What git says of the repository one folder is in (brain's `_git` calls in `workspace_of`), each asked only when the
/// identity needs it. A folder in no repository, or one git cannot say anything of, answers none.
pub trait DirProbe {
    /// The top level of the working tree the folder is in, links resolved; for a bare repository (whose worktrees may
    /// live inside it), its git directory. None when the folder is in no repository.
    fn toplevel(&self) -> Option<PathBuf>;

    /// Each remote of the repository, by name, with its URL as git reads it.
    fn remotes(&self) -> Vec<(String, String)>;

    /// The root commits HEAD reaches (none before the first commit).
    fn root_commits(&self) -> Vec<String>;
}
