//! The store's repository: what the crypt state asks of it (encryption's RepoProbe) and a path as HEAD and the index
//! hold it (the kernel's Revisions). git's output is parsed here, once, into those types.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use pinax_encryption::ports::{Checkout, Entry, FileMode, ObjectId, RepoProbe};
use pinax_exec::run::RunOutcome;
use pinax_exec::tool::Tool;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{Revision, RevisionError, Revisions};

use pinax_gate::ports::StagedTreeError;

use crate::cmd::Git;
use crate::staged::Snapshot;

/// The repository at a store's path, reached through the git `tool` names.
#[derive(Debug)]
pub struct Repo {
    pub(crate) git: Git,
    /// The index a commit hook was given (its GIT_INDEX_FILE, absolute), which the staged reads keep when it is the
    /// store's own.
    pub(crate) hook_index: Option<(PathBuf, PathBuf)>,
    /// The staged tree's snapshot, listed once a run.
    pub(crate) snapshot: OnceLock<Result<Snapshot, StagedTreeError>>,
    /// The repository's git directory (`rev-parse --absolute-git-dir`), asked once a run: none when git cannot say.
    pub(crate) git_dir: OnceLock<Option<PathBuf>>,
    /// The variables a push and a rebase run with, as the composition root gives them.
    pub(crate) remote_env: Vec<(std::ffi::OsString, std::ffi::OsString)>,
}

/// The store's git config key that opts it in to commits under the fixed clock (the test seam's).
pub const FIXED_CLOCK_COMMITS: &str = "pinax.fixedClockCommits";

/// The git verbs that record a commit (brain's `GIT_COMMIT_VERBS`), each refused under the fixed clock unless the
/// store opts in (the test seam's).
pub const COMMIT_VERBS: [&str; 8] = ["commit", "commit-tree", "merge", "cherry-pick", "revert", "rebase", "pull", "am"];

impl Repo {
    /// The repository at `store`, which git (found as `tool` says) is run on.
    pub fn new(tool: Tool, store: PathBuf) -> Repo {
        Repo {
            git: Git::new(tool, store),
            hook_index: None,
            snapshot: OnceLock::new(),
            git_dir: OnceLock::new(),
            remote_env: Vec::new(),
        }
    }

    /// The variables git reads to find a repository (`git rev-parse --local-env-vars`, asked once a run): what another
    /// program that runs git on the store (git-crypt) must not pass down either.
    pub fn local_vars(&self) -> Vec<std::ffi::OsString> {
        self.git.local_vars().to_vec()
    }

    /// Whether the store opts in to commits under the fixed clock (`git config pinax.fixedClockCommits true`, in its
    /// own config, never a global one): what only a test store does.
    pub fn fixed_clock_commits(&self) -> bool {
        self.git.fixed_clock_commits()
    }

    /// The same repository, every git verb that records a commit refused with `refusal` (the fixed clock is in force;
    /// its text as the composition root words it) unless the store opts in to fixed-clock commits.
    pub fn with_fixed_clock(mut self, refusal: Option<String>) -> Repo {
        self.git = self.git.with_fixed_clock(refusal);
        self
    }

    /// The output of a git command that must exit 0, or why it did not.
    fn output<I, S>(&self, args: I) -> Result<Vec<u8>, RevisionError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<std::ffi::OsStr>,
    {
        let out = self.git.run(args);
        let why = out.detail().map(str::to_owned);
        out.ok().ok_or_else(|| RevisionError(why.unwrap_or_default()))
    }

    /// A blob's bytes, by its id.
    fn blob(&self, id: &str) -> Result<Vec<u8>, RevisionError> {
        self.output(["cat-file", "blob", id])
    }
}

/// The top level of the working tree `cwd` is in (`git rev-parse --show-toplevel`, run there with the caller's
/// environment, as git runs a hook: from the top of its working tree, its repository's variables set); none when
/// `cwd` is in none, or git cannot say.
pub fn toplevel(tool: &Tool, cwd: &Path) -> Option<PathBuf> {
    let out = pinax_exec::run::Command::new(tool.program())
        .args(["rev-parse", "--show-toplevel"])
        .current_dir(cwd)
        .run()
        .ok()?;
    let top = String::from_utf8_lossy(&out).trim_end_matches('\n').to_owned();
    (!top.is_empty()).then(|| PathBuf::from(top))
}

/// One entry of `git ls-tree -z` (`<mode> SP <type> SP <id> TAB <path>`) or `git ls-files -s -z`
/// (`<mode> SP <id> SP <stage> TAB <path>`): its three words and its path.
pub(crate) fn entries(bytes: &[u8]) -> impl Iterator<Item = ([&str; 3], &str)> {
    bytes.split(|b| *b == 0).filter_map(|record| {
        let record = std::str::from_utf8(record).ok()?;
        let (meta, path) = record.split_once('\t')?;
        let mut words = meta.split(' ');
        Some(([words.next()?, words.next()?, words.next()?], path))
    })
}

impl Revisions for Repo {
    fn at_head(&self, path: &RelPath) -> Result<Revision, RevisionError> {
        let listing = self.output(["ls-tree", "-z", "HEAD", "--", path.as_str()])?;
        let Some(([_, kind, id], _)) = entries(&listing).find(|(_, p)| *p == path.as_str()) else {
            return Ok(Revision::Missing);
        };
        match kind {
            "blob" => self.blob(id).map(Revision::Blob),
            _ => Ok(Revision::Tree),
        }
    }

    fn in_index(&self, path: &RelPath) -> Result<Option<Vec<u8>>, RevisionError> {
        let listing = self.output(["ls-files", "-s", "-z", "--", path.as_str()])?;
        match entries(&listing).find(|([_, _, stage], p)| *stage == "0" && *p == path.as_str()) {
            Some(([_, id, _], _)) => self.blob(id).map(Some),
            None => Ok(None),
        }
    }
}

impl RepoProbe for Repo {
    fn checkout(&self) -> Checkout {
        if !self.git.store().join(".git").exists() {
            return Checkout::NotARepository;
        }
        let out = self.git.run(["rev-parse", "--absolute-git-dir"]);
        if out.did_not_run() {
            let detail = out.detail().unwrap_or_default().to_owned();
            return Checkout::GitDoesNotRun { detail, remedy: self.git.tool().remedy() };
        }
        let gitdir = out.ok().map(|b| String::from_utf8_lossy(&b).trim().to_owned()).filter(|d| !d.is_empty());
        match gitdir {
            Some(dir) => Checkout::Repository { has_key: Path::new(&dir).join("git-crypt/keys/default").is_file() },
            None => Checkout::NoGitDir,
        }
    }

    fn crypt_config(&self) -> BTreeMap<String, String> {
        let out = self.git.run(["config", "-z", "--get-regexp", r"^(filter|diff)\.git-crypt\."]);
        let RunOutcome::Ok(out) = out else {
            return BTreeMap::new();
        };
        // Each record is `<key>\n<value>`, or `<key>` alone for a key set without a value; later scopes win, as
        // they do in git.
        String::from_utf8_lossy(&out.stdout)
            .split('\0')
            .filter_map(|record| {
                let (key, value) = record.split_once('\n').unwrap_or((record, ""));
                (!key.is_empty()).then(|| (key.to_lowercase(), value.to_owned()))
            })
            .collect()
    }

    fn is_executable(&self, path: &Path) -> bool {
        pinax_exec::tool::is_executable(path)
    }

    fn tracked_files(&self) -> Vec<RelPath> {
        let Some(listing) = self.git.run(["ls-files", "-z"]).ok() else {
            return Vec::new();
        };
        // A path that is not UTF-8 or not a store path names no page and holds no sign Pinax reads.
        listing
            .split(|b| *b == 0)
            .filter_map(|p| std::str::from_utf8(p).ok())
            .filter_map(|p| RelPath::new(p).ok())
            .collect()
    }

    fn git_dir(&self) -> Option<PathBuf> {
        self.git_dir
            .get_or_init(|| {
                let out = self.git.run(["rev-parse", "--absolute-git-dir"]).ok()?;
                let dir = String::from_utf8_lossy(&out).trim_end_matches('\n').to_owned();
                (!dir.is_empty()).then(|| PathBuf::from(dir))
            })
            .clone()
    }

    fn common_dir(&self) -> Option<PathBuf> {
        let out = self.git.run(["rev-parse", "--path-format=absolute", "--git-common-dir"]).ok()?;
        let dir = String::from_utf8_lossy(&out).trim_end_matches('\n').to_owned();
        (!dir.is_empty()).then(|| PathBuf::from(dir))
    }

    fn lock_dir(&self) -> Option<PathBuf> {
        let dotgit = self.git.store().join(".git");
        match std::fs::symlink_metadata(&dotgit) {
            Ok(meta) if meta.is_dir() => Some(dotgit),
            Ok(_) => self.git_dir(),
            Err(_) => None,
        }
    }

    fn has_head(&self) -> bool {
        self.git.run(["rev-parse", "--verify", "-q", "HEAD^{commit}"]).ok().is_some()
    }

    fn blobs_at_head(&self) -> Vec<Entry> {
        let Some(listing) = self.git.run(["ls-tree", "-r", "-z", "HEAD"]).ok() else {
            return Vec::new();
        };
        entries(&listing)
            .filter(|([_, kind, _], _)| *kind == "blob")
            .filter_map(|([mode, _, id], path)| entry(path, mode, id))
            .collect()
    }

    fn blobs_in_index(&self) -> Vec<Entry> {
        let Some(listing) = self.git.run(["ls-files", "-s", "-z"]).ok() else {
            return Vec::new();
        };
        entries(&listing)
            .filter(|([_, _, stage], _)| *stage == "0")
            .filter_map(|([mode, id, _], path)| entry(path, mode, id))
            .collect()
    }

    fn stat_dirty(&self) -> Vec<RelPath> {
        let Some(listing) = self.git.run(["--no-optional-locks", "diff-files", "--name-only", "-z"]).ok() else {
            return Vec::new();
        };
        listing
            .split(|b| *b == 0)
            .filter_map(|p| std::str::from_utf8(p).ok())
            .filter_map(|p| RelPath::new(p).ok())
            .collect()
    }

    fn hash_files(&self, paths: &[RelPath], cleaned: bool) -> Option<Vec<ObjectId>> {
        if paths.is_empty() {
            return Some(Vec::new());
        }
        // --stdin-paths reads a path a line: a path with a line break in it cannot be named.
        if paths.iter().any(|p| p.as_str().contains('\n')) {
            return None;
        }
        let input: String = paths.iter().map(|p| format!("{p}\n")).collect();
        let args: &[&str] =
            if cleaned { &["hash-object", "--stdin-paths"] } else { &["hash-object", "--no-filters", "--stdin-paths"] };
        let out = self.git.run_with_input(args, input.into_bytes()).ok()?;
        let ids: Option<Vec<ObjectId>> = String::from_utf8_lossy(&out).lines().map(ObjectId::parse).collect();
        ids.filter(|ids| ids.len() == paths.len())
    }

    fn re_add(&self, paths: &[RelPath]) -> Result<(), String> {
        let input: Vec<u8> = paths.iter().flat_map(|p| p.as_str().bytes().chain([0])).collect();
        changed(self.git.run_with_input(&["update-index", "-q", "-z", "--stdin"], input))
    }

    fn restore_entries(&self, entries: &[Entry]) -> Result<(), String> {
        let input: Vec<u8> =
            entries.iter().flat_map(|e| format!("{} {}\t{}\0", e.mode, e.id, e.path).into_bytes()).collect();
        changed(self.git.run_with_input(&["update-index", "-z", "--index-info"], input))
    }
    fn blob(&self, id: &ObjectId) -> Option<Vec<u8>> {
        Repo::blob(self, id.as_str()).ok()
    }

    fn set_config(&self, key: &str, value: &str) -> Result<(), String> {
        changed(self.git.run(["config", "--local", key, value]))
    }

    fn is_true(&self, key: &str) -> bool {
        // git reads the boolean (true, yes, on, 1, a key without a value…), in every scope it reads.
        self.git.run(["config", "--type=bool", "--get", key]).ok().is_some_and(|out| out.trim_ascii() == b"true")
    }

    fn check_out_head(&self) -> Result<(), String> {
        changed(self.git.run(["checkout", "-q", "-f", "HEAD", "--", "."]))
    }
}

/// An entry of a listing, when its path is a store path.
fn entry(path: &str, mode: &str, id: &str) -> Option<Entry> {
    Some(Entry { path: RelPath::new(path).ok()?, mode: FileMode::parse(mode)?, id: ObjectId::parse(id)? })
}

/// What a git command that changes the repository came to: nothing when it exits 0, else why (its stderr, else its
/// detail).
fn changed(out: RunOutcome) -> Result<(), String> {
    match out {
        RunOutcome::Ok(_) => Ok(()),
        RunOutcome::Unavailable(failure) if !failure.stderr.trim().is_empty() => Err(failure.stderr.trim().to_owned()),
        other => Err(other.detail().unwrap_or("git failed").to_owned()),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::process::Command;

    use super::*;

    /// `git <args>` in `dir`, in an environment of its own: only PATH kept (to find git), no global or system
    /// configuration, and none of the caller's variables, so a GIT_DIR or GIT_INDEX_FILE the caller exports never
    /// moves the test's writes onto another repository.
    pub(crate) fn git(dir: &Path, args: &[&str]) {
        let mut c = Command::new("git");
        c.env_clear().env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", "/dev/null").env("HOME", dir);
        if let Some(path) = std::env::var_os("PATH") {
            c.env("PATH", path);
        }
        let ok = c
            .args(["-c", "user.name=t", "-c", "user.email=t@pinax.invalid", "-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(dir)
            .status()
            .expect("git runs")
            .success();
        assert!(ok, "git {args:?}");
    }

    /// A repository in a temporary directory, with `files` committed.
    pub(crate) fn repo(files: &[(&str, &str)]) -> (tempfile::TempDir, Repo) {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let git = |args: &[&str]| git(dir.path(), args);
        git(&["init", "-q"]);
        for (rel, text) in files {
            let p = dir.path().join(rel);
            std::fs::create_dir_all(p.parent().expect("a parent")).expect("directories");
            std::fs::write(p, text).expect("written");
        }
        if !files.is_empty() {
            git(&["add", "-A"]);
            git(&["commit", "-q", "-m", "x"]);
        }
        let repo = Repo::new(Tool::find("git", "PINAX_GIT", None, None), dir.path().to_path_buf());
        (dir, repo)
    }

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a store path")
    }

    #[test]
    fn head_and_the_index_hold_a_path() {
        let (dir, repo) = repo(&[(".gitattributes", "* x\n"), (".git-crypt/a", "k\n"), ("tab\tname.md", "t\n")]);
        assert_eq!(repo.at_head(&path(".gitattributes")), Ok(Revision::Blob(b"* x\n".to_vec())));
        assert_eq!(repo.at_head(&path(".git-crypt")), Ok(Revision::Tree));
        assert_eq!(repo.at_head(&path("none.md")), Ok(Revision::Missing));
        assert_eq!(repo.at_head(&path("tab\tname.md")), Ok(Revision::Blob(b"t\n".to_vec())));
        assert_eq!(repo.at_head(&path("*")), Ok(Revision::Missing), "a path is literal, never a pattern");
        std::fs::write(dir.path().join(".gitattributes"), "* y\n").expect("written");
        git(dir.path(), &["add", ".gitattributes"]);
        assert_eq!(repo.in_index(&path(".gitattributes")), Ok(Some(b"* y\n".to_vec())));
        assert_eq!(repo.at_head(&path(".gitattributes")), Ok(Revision::Blob(b"* x\n".to_vec())));
        assert_eq!(repo.in_index(&path("none.md")), Ok(None));
        let tracked = repo.tracked_files();
        assert!(tracked.contains(&path(".git-crypt/a")) && tracked.contains(&path("tab\tname.md")), "{tracked:?}");
    }

    #[test]
    fn a_repository_with_no_commit_has_no_head() {
        let (_dir, repo) = repo(&[]);
        assert!(repo.at_head(&path(".gitattributes")).is_err());
        assert_eq!(repo.checkout(), Checkout::Repository { has_key: false });
    }

    #[test]
    fn the_checkout_and_the_filter_config() {
        let (dir, repo) = repo(&[("a.md", "a\n")]);
        let set = |k: &str, v: &str| git(dir.path(), &["config", k, v]);
        set("filter.git-crypt.Clean", "/x clean");
        set("diff.git-crypt.textconv", "/x diff");
        set("filter.other.clean", "cat");
        let config = repo.crypt_config();
        assert_eq!(config.get("filter.git-crypt.clean").map(String::as_str), Some("/x clean"));
        assert_eq!(config.get("diff.git-crypt.textconv").map(String::as_str), Some("/x diff"));
        assert!(!config.contains_key("filter.other.clean"));
        std::fs::create_dir_all(dir.path().join(".git/git-crypt/keys")).expect("directories");
        std::fs::write(dir.path().join(".git/git-crypt/keys/default"), "k").expect("key");
        assert_eq!(repo.checkout(), Checkout::Repository { has_key: true });
        let none = Repo::new(Tool::find("git", "PINAX_GIT", None, None), dir.path().join("sub"));
        assert_eq!(none.checkout(), Checkout::NotARepository);
        let broken =
            Repo::new(Tool::find("git", "PINAX_GIT", Some("/nonexistent/git".as_ref()), None), dir.path().into());
        assert!(matches!(broken.checkout(), Checkout::GitDoesNotRun { .. }));
    }
}
