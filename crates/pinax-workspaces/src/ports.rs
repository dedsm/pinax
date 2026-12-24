use std::path::PathBuf;

pub trait DirProbe {
    fn toplevel(&self) -> Option<PathBuf>;

    fn remotes(&self) -> Vec<(String, String)>;

    fn root_commits(&self) -> Vec<String>;
}
