use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use nix::errno::Errno;
use pinax_encryption::ports::{Checkout, Entry, FileMode, NoGit, NotCheckedOut, ObjectId, RepoProbe};
use pinax_exec::run::{RunOutcome, Stopper};
use pinax_exec::tool::Tool;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{Revision, RevisionError, Revisions, WorkingCopies};

use pinax_gate::ports::StagedTreeError;

use crate::cmd::{Git, LAYOUT, Refused};
use crate::draft::Draft;
use crate::listing::{entries, staged_paths, store_paths};
use crate::staged::Snapshot;

#[derive(Debug)]
pub struct Repo {
    pub(crate) git: Git,
    pub(crate) hook_index: Option<(PathBuf, PathBuf)>,
    pub(crate) snapshot: Mutex<Option<Result<Arc<Snapshot>, StagedTreeError>>>,
    pub(crate) git_dir: OnceLock<PathBuf>,
    pub(crate) own_index: OnceLock<Option<PathBuf>>,
    pub(crate) remote_env: Vec<(std::ffi::OsString, std::ffi::OsString)>,
    pub(crate) stopper: Option<Stopper>,
    pub(crate) draft: Option<Draft>,
    pub(crate) path: Option<std::ffi::OsString>,
}

pub(crate) const HEAD_TREE: [&str; 4] = ["ls-tree", "-r", "-z", "HEAD"];

pub(crate) const LISTING: [&str; 3] = ["ls-files", "-s", "-z"];

pub(crate) const KEY: &str = "git-crypt/keys/default";

pub(crate) const CONFIG_READ: [&str; 5] = [
    "config",
    "-z",
    "--show-scope",
    "--get-regexp",
    r"^(filter|diff)\.git-crypt\.|^attr\.tree$|^remote\.origin\.url$|^pinax\.fixedclockcommits$",
];
const CRYPT_READ: [&str; 5] = ["config", "-z", "--show-scope", "--get-regexp", r"^(filter|diff)\.git-crypt\."];

// D-067
pub(crate) const MOVES: [&str; 7] =
    ["--no-optional-locks", "diff-index", "HEAD", "--raw", "-z", "--no-renames", "--abbrev=40"];

pub(crate) struct Layout {
    pub(crate) git_dir: PathBuf,
    pub(crate) shallow: bool,
    pub(crate) hooks: String,
    pub(crate) info_attributes: String,
    pub(crate) info_exclude: String,
    pub(crate) fetch_head: String,
    pub(crate) common_dir: PathBuf,
    pub(crate) head: Option<String>,
}

pub const FIXED_CLOCK_COMMITS: &str = "pinax.fixedClockCommits";

pub const COMMIT_VERBS: [&str; 8] = ["commit", "commit-tree", "merge", "cherry-pick", "revert", "rebase", "pull", "am"];

impl Repo {
    pub fn new(tool: Tool, store: PathBuf) -> Repo {
        Repo {
            git: Git::new(tool, store),
            hook_index: None,
            snapshot: Mutex::default(),
            git_dir: OnceLock::new(),
            own_index: OnceLock::new(),
            remote_env: Vec::new(),
            stopper: None,
            draft: None,
            path: None,
        }
    }

    pub fn with_path(self, path: Option<std::ffi::OsString>) -> Repo {
        Repo { path, ..self }
    }

    pub fn with_copies(self, copies: std::sync::Arc<dyn WorkingCopies>) -> Repo {
        Repo { git: self.git.with_copies(copies), ..self }
    }

    pub fn local_vars(&self) -> Vec<std::ffi::OsString> {
        self.git.local_vars().to_vec()
    }

    pub fn forget(&self) {
        self.git.forget();
        self.git.forget_the_copies();
        self.reads_the_index_again();
    }

    pub fn reads_the_files_again(&self) {
        self.git.forget_the_copies();
    }

    pub fn remembering_nothing(&self) -> Repo {
        Repo {
            git: self.git.remembering_nothing(),
            hook_index: self.hook_index.clone(),
            snapshot: Mutex::default(),
            git_dir: OnceLock::new(),
            own_index: OnceLock::new(),
            remote_env: self.remote_env.clone(),
            stopper: None,
            path: self.path.clone(),
            draft: None,
        }
    }

    pub fn as_it_stands(&self, listed: &[RelPath]) {
        let is_there = self.git.store().join(".git").exists();
        match is_there.then(|| self.git_directory()) {
            Some(Ok(dir)) => self.git.as_it_stands(dir, Some(listed)),
            _ => self.git.forget(),
        }
        self.reads_the_index_again();
    }

    pub fn beside(&self) -> Repo {
        Repo { git: self.git.clone(), ..self.remembering_nothing() }
    }

    pub fn fixed_clock_commits(&self) -> bool {
        self.git.fixed_clock_commits()
    }

    pub fn at_folder(&self, folder: PathBuf) -> Repo {
        Repo {
            git: self.git.at_folder(folder),
            remote_env: self.remote_env.clone(),
            path: self.path.clone(),
            ..Repo::new(self.git.tool().clone(), PathBuf::new())
        }
    }

    pub fn with_fixed_clock(mut self, refusal: Option<String>) -> Repo {
        self.git = self.git.with_fixed_clock(refusal);
        self
    }

    fn output<I, S>(&self, args: I) -> Result<Vec<u8>, RevisionError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<std::ffi::OsStr>,
    {
        let out = self.git.run(args);
        let why = out.detail().map(str::to_owned);
        out.ok().ok_or_else(|| RevisionError(why.unwrap_or_default()))
    }

    fn blob(&self, id: &str) -> Result<Vec<u8>, RevisionError> {
        self.output(["cat-file", "blob", id])
    }

    pub(crate) fn git_directory(&self) -> Result<&Path, RunOutcome> {
        match self.git_dir.get() {
            Some(dir) => Ok(dir),
            None => {
                let dir = self.layout(None)?.git_dir;
                Ok(self.git_dir.get_or_init(|| dir))
            }
        }
    }

    pub(crate) fn layout(&self, within: Option<std::time::Duration>) -> Result<Layout, RunOutcome> {
        let out = self.git.run_for(LAYOUT, within);
        let said = match &out {
            RunOutcome::Ok(said) => &said.stdout,
            RunOutcome::Unavailable(failure) if failure.exit == Some(1) => &failure.stdout,
            _ => return Err(out),
        };
        let text = String::from_utf8_lossy(said).into_owned();
        let mut lines: Vec<&str> = text.lines().collect();
        let head = match out {
            RunOutcome::Ok(_) => lines.pop().map(str::to_owned),
            _ => None,
        };
        let [git_dir, shallow, hooks, info_attributes, info_exclude, fetch_head, common_dir] = lines[..] else {
            return Err(out);
        };
        if git_dir.is_empty() || common_dir.is_empty() {
            return Err(out);
        }
        let head = self.git.tip(Path::new(git_dir)).map(|tip| tip.id).or(head);
        Ok(Layout {
            git_dir: PathBuf::from(git_dir),
            shallow: shallow == "true",
            hooks: hooks.to_owned(),
            info_attributes: info_attributes.to_owned(),
            info_exclude: info_exclude.to_owned(),
            fetch_head: fetch_head.to_owned(),
            common_dir: PathBuf::from(common_dir),
            head,
        })
    }
}

pub fn toplevel(tool: &Tool, cwd: &Path) -> Option<PathBuf> {
    let out = pinax_exec::run::Command::new(tool.program())
        .args(["rev-parse", "--show-toplevel"])
        .current_dir(cwd)
        .run()
        .ok()?;
    let top = String::from_utf8_lossy(&out).trim_end_matches('\n').to_owned();
    (!top.is_empty()).then(|| PathBuf::from(top))
}

impl Revisions for Repo {
    fn at_head(&self, path: &RelPath) -> Result<Revision, RevisionError> {
        let listing = self.output(HEAD_TREE)?;
        let under = format!("{path}/");
        let mut found = Revision::Missing;
        for ([_, kind, id], p) in entries(&listing) {
            if p == path.as_str() {
                return match kind {
                    "blob" => self.blob(id).map(Revision::Blob),
                    _ => Ok(Revision::Tree),
                };
            }
            if p.starts_with(&under) {
                found = Revision::Tree;
            }
        }
        Ok(found)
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
        match self.git_directory() {
            Ok(dir) => Checkout::Repository { has_key: dir.join(KEY).is_file() },
            Err(out) if out.did_not_run() => {
                if let Some(missing) = self.missing_git() {
                    return Checkout::NoGit(NoGit {
                        detail: missing.detail(),
                        remedy: missing.remedy(),
                        refusal: missing.to_string(),
                    });
                }
                let detail = out.detail().unwrap_or_default().to_owned();
                Checkout::GitDoesNotRun { detail, remedy: self.git.tool().remedy() }
            }
            Err(_) => Checkout::NoGitDir,
        }
    }

    fn crypt_config(&self) -> BTreeMap<String, String> {
        let out = match self.config_read() {
            RunOutcome::Ok(out) => out,
            RunOutcome::Unavailable(f) if f.exit == Some(1) && f.stderr.trim().is_empty() => return BTreeMap::new(),
            _ => match self.git.run(CRYPT_READ) {
                RunOutcome::Ok(out) => out,
                _ => return BTreeMap::new(),
            },
        };
        let mut config = config_records(&out.stdout);
        config.retain(|key, _| key.starts_with("filter.git-crypt.") || key.starts_with("diff.git-crypt."));
        config
    }

    fn is_executable(&self, path: &Path) -> bool {
        pinax_exec::tool::is_executable(path)
    }

    fn tracked_files(&self) -> Vec<RelPath> {
        let Some(listing) = self.git.run(["ls-files", "-s", "-z"]).ok() else {
            return Vec::new();
        };
        let paths = staged_paths(&listing).filter_map(|p| std::str::from_utf8(p).ok());
        paths.filter_map(|p| RelPath::new(p).ok()).collect()
    }

    fn git_dir(&self) -> Option<PathBuf> {
        self.git_directory().ok().map(Path::to_path_buf)
    }

    fn common_dir(&self) -> Option<PathBuf> {
        self.layout(None).ok().map(|l| l.common_dir)
    }

    fn lock_dir(&self) -> Option<PathBuf> {
        let dotgit = self.git.store().join(".git");
        match std::fs::symlink_metadata(&dotgit) {
            Ok(meta) if meta.is_dir() => Some(dotgit),
            Ok(_) => RepoProbe::git_dir(self),
            Err(_) => None,
        }
    }

    fn has_head(&self) -> bool {
        self.layout(None).is_ok_and(|layout| layout.head.is_some())
    }

    fn blobs_at_head(&self) -> Vec<Entry> {
        let Some(listing) = self.git.run(HEAD_TREE).ok() else {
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
        let Some(listing) = self.git.run(crate::staged::DIFFERING).ok() else {
            return Vec::new();
        };
        store_paths(&listing).collect()
    }

    fn hash_files(&self, paths: &[RelPath], cleaned: bool) -> Option<Vec<ObjectId>> {
        if paths.is_empty() {
            return Some(Vec::new());
        }
        if paths.iter().any(|p| p.as_str().contains('\n')) {
            return None;
        }
        let input: String = paths.iter().map(|p| format!("{p}\n")).collect();
        let args: &[&str] =
            // D-042
            if cleaned { &["hash-object", "--stdin-paths"] } else { &["hash-object", "--no-filters", "--stdin-paths"] };
        let out = self.git.run_with_input(args, input.into_bytes()).ok()?;
        let ids: Option<Vec<ObjectId>> = String::from_utf8_lossy(&out).lines().map(ObjectId::parse).collect();
        ids.filter(|ids| ids.len() == paths.len())
    }

    fn check_out_from_index(&self, paths: &[RelPath]) -> Result<(), NotCheckedOut> {
        let input: Vec<u8> = paths.iter().flat_map(|p| p.as_str().bytes().chain([0])).collect();
        self.wrote_the_files(&["checkout-index", "-f", "-u", "-z", "--stdin"], input)
    }

    fn blob(&self, id: &ObjectId) -> Option<Vec<u8>> {
        Repo::blob(self, id.as_str()).ok()
    }

    fn set_config(&self, key: &str, value: &str) -> Result<(), String> {
        changed(self.git.run(["config", "--local", key, value]))
    }

    fn is_true(&self, key: &str) -> bool {
        let lower = key.to_lowercase();
        if lower.starts_with("filter.git-crypt.") || lower.starts_with("diff.git-crypt.") {
            match self.crypt_config().get(&lower).map(String::as_str) {
                None => return false,
                Some("true") => return true,
                Some("false") => return false,
                Some(_) => {}
            }
        }
        self.git.run(["config", "--type=bool", "--get", key]).ok().is_some_and(|out| out.trim_ascii() == b"true")
    }

    fn check_out_head(&self) -> Result<(), NotCheckedOut> {
        self.wrote_the_files(&["checkout", "-q", "-f", "HEAD", "--", "."], Vec::new())
    }

    fn began_with(&self, path: &RelPath) -> bool {
        let first = self.git.run(["rev-list", "--max-parents=0", "HEAD"]).ok().unwrap_or_default();
        String::from_utf8_lossy(&first).lines().any(|commit| {
            let held = self.git.run(["ls-tree", "--name-only", commit, "--", path.as_str()]).ok();
            held.is_some_and(|names| !names.is_empty())
        })
    }
}

impl Repo {
    pub(crate) fn config_read(&self) -> RunOutcome {
        self.git.run(CONFIG_READ)
    }

    // D-042
    fn wrote_the_files(&self, args: &[&str], input: Vec<u8>) -> Result<(), NotCheckedOut> {
        let ran = match self.git.command(args) {
            Ok(command) => changed(command.env("LC_ALL", "C").stdin(input).run()),
            Err(Refused(why)) => Err(why),
        };
        ran.map_err(|says| NotCheckedOut { reason: reason_in(&says), says })
    }
}

const REASONS: [Errno; 12] = [
    Errno::EACCES,
    Errno::EPERM,
    Errno::EEXIST,
    Errno::ENOSPC,
    Errno::EDQUOT,
    Errno::EROFS,
    Errno::EIO,
    Errno::ENOTDIR,
    Errno::EISDIR,
    Errno::ENAMETOOLONG,
    Errno::EMFILE,
    Errno::ENFILE,
];

const ITS_LOCK: &str = "index.lock";

const NOT_FILTERED: &str = "smudge filter git-crypt failed";

fn reason_in(says: &str) -> Option<String> {
    let known = REASONS.map(|reason| {
        let said = std::io::Error::from(reason).to_string();
        said.split(" (os error").next().unwrap_or_default().to_owned()
    });
    says.lines().find_map(|line| {
        let (what, why) = line.trim_end().trim_end_matches('.').rsplit_once(": ")?;
        let is_its_lock = what.ends_with(&format!("{ITS_LOCK}'"));
        (why == NOT_FILTERED || known.iter().any(|known| known == why)).then(|| match is_its_lock {
            true => format!("{ITS_LOCK}: {why}"),
            false => why.to_owned(),
        })
    })
}

pub(crate) fn records(said: &[u8]) -> Vec<(String, String, Option<String>)> {
    let said = String::from_utf8_lossy(said);
    let fields: Vec<&str> = said.split('\0').collect();
    let record = |pair: &[&str]| {
        let [scope, record] = pair else { return None };
        let (key, value) = record.split_once('\n').map_or((*record, None), |(key, value)| (key, Some(value)));
        Some(((*scope).to_owned(), key.to_lowercase(), value.map(str::to_owned)))
    };
    fields.chunks(2).filter_map(record).collect()
}

pub(crate) fn config_records(said: &[u8]) -> BTreeMap<String, String> {
    records(said).into_iter().map(|(_, key, value)| (key, value.unwrap_or_default())).collect()
}

fn entry(path: &str, mode: &str, id: &str) -> Option<Entry> {
    Some(Entry { path: RelPath::new(path).ok()?, mode: FileMode::parse(mode)?, id: ObjectId::parse(id)? })
}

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

    #[test]
    fn why_git_wrote_no_file_is_the_system_s_reason_and_never_a_path() {
        let of = |says: &str| reason_in(says);
        let denied = Some("Permission denied".to_owned());
        assert_eq!(of("error: unable to create file projects/ferry.md: Permission denied"), denied);
        assert_eq!(of("fatal: cannot create directory at 'tasks/open': Permission denied"), denied);
        assert_eq!(of("warning: unable to access 'projects/a.old/.gitattributes': Permission denied"), denied);
        let taken =
            "fatal: Unable to create '/s/.git/index.lock': File exists.\n\nAnother git process seems to be running";
        assert_eq!(of(taken), Some("index.lock: File exists".to_owned()));
        assert_eq!(of("fatal: projects/ferry.md: smudge filter git-crypt failed"), Some(NOT_FILTERED.to_owned()));
        assert_eq!(of("fatal: projects/ferry.md: a reason of git's own"), None);
        assert_eq!(of("git: not found"), None);
    }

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

    #[test]
    fn a_filter_key_is_true_as_git_reads_it() {
        let (dir, repo) = repo(&[("a.md", "a\n")]);
        let key = "filter.git-crypt.required";
        assert!(!repo.is_true(key), "unset");
        for (value, read) in
            [("true", true), ("false", false), ("yes", true), ("off", false), ("2", true), ("x", false)]
        {
            git(dir.path(), &["config", key, value]);
            repo.forget();
            assert_eq!(repo.is_true(key), read, "{value}");
        }
        git(dir.path(), &["config", "--unset", key]);
        let mut config = std::fs::OpenOptions::new().append(true).open(dir.path().join(".git/config")).expect("open");
        std::io::Write::write_all(&mut config, b"[filter \"git-crypt\"]\n\trequired\n").expect("written");
        repo.forget();
        assert!(repo.is_true("filter.git-crypt.Required"), "a key without a value");
    }
}
