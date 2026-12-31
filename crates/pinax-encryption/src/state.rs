use std::fmt;
use std::path::{Path, PathBuf};

use pinax_kernel::py::repr;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{CRYPT_HEADER, Revision, Revisions, StoreFiles, is_ciphertext};

use crate::fixed::{CRYPT_DIR, PASSWORD_FILE, is_plaintext_path};
use crate::keys::recipients;
use crate::ports::{Checkout, NoGit, RepoProbe};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CryptState {
    Off,
    Plain,
    Locked(Locked),
    Unlocked,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Locked {
    pub cause: Cause,
    pub hooks: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cause {
    NoKey(Ways),
    Filter(FilterProblem),
    NoGitDir { store: PathBuf },
    GitDoesNotRun { detail: String, remedy: String },
    NoGit(NoGit),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ways {
    pub gpg: bool,
    pub password: bool,
}

impl Ways {
    pub fn of(probe: &dyn RepoProbe, files: &dyn StoreFiles) -> Ways {
        Ways { gpg: !recipients(probe).is_empty(), password: files.read_prefix(&PASSWORD_FILE, 0).is_ok() }
    }

    pub fn names(self) -> Vec<&'static str> {
        self.told([(self.gpg, "gpg"), (self.password, "password")], "key-file")
    }

    pub fn words(self) -> Vec<&'static str> {
        self.told([(self.gpg, "a GPG key"), (self.password, "a password")], "a key file alone")
    }

    fn told(self, ways: [(bool, &'static str); 2], neither: &'static str) -> Vec<&'static str> {
        let found: Vec<&str> = ways.into_iter().filter_map(|(is, way)| is.then_some(way)).collect();
        if found.is_empty() { vec![neither] } else { found }
    }

    pub fn note(self) -> &'static str {
        match (self.gpg, self.password) {
            (true, false) => " (needs your GPG key)",
            (false, true) => " in a terminal (needs its password)",
            (true, true) => " in a terminal (needs your GPG key or its password)",
            (false, false) => " (needs its key file: --key-file <file>)",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FilterProblem {
    NotSet { key: &'static str },
    Unreadable { key: &'static str, value: String },
    NotGitCrypt { key: &'static str, verb: &'static str, value: String },
    MissingProgram { key: &'static str, program: String },
    NotRequired,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Remedy {
    Init,
    Unlock { hooks_first: bool, ways: Ways },
    Repoint { hooks_first: bool },
    CheckRepository { store: PathBuf },
    Git(String),
}

pub(crate) const FILTER_KEYS: [(&str, &str); 3] =
    [("filter.git-crypt.clean", "clean"), ("filter.git-crypt.smudge", "smudge"), ("diff.git-crypt.textconv", "diff")];

pub(crate) const REQUIRED_KEY: &str = "filter.git-crypt.required";

const GITATTRIBUTES: RelPath = RelPath::from_static(".gitattributes");

pub fn crypt_state(
    store: &Path,
    probe: &dyn RepoProbe,
    revisions: &dyn Revisions,
    files: &dyn StoreFiles,
) -> CryptState {
    let has_key = match probe.checkout() {
        Checkout::NotARepository => return CryptState::Off,
        Checkout::GitDoesNotRun { detail, remedy } => return locked(Cause::GitDoesNotRun { detail, remedy }),
        Checkout::NoGit(no_git) => return locked(Cause::NoGit(no_git)),
        Checkout::NoGitDir => return locked(Cause::NoGitDir { store: store.to_path_buf() }),
        Checkout::Repository { has_key } => has_key,
    };
    let problem = if has_key { filter_problem(probe) } else { None };
    match problem {
        None if has_key => CryptState::Unlocked,
        Some(problem) => locked(Cause::Filter(problem)),
        None if signs_of_encryption(probe, revisions, files) => locked(Cause::NoKey(Ways::of(probe, files))),
        None => CryptState::Plain,
    }
}

fn locked(cause: Cause) -> CryptState {
    CryptState::Locked(Locked { cause, hooks: true })
}

fn filter_problem(probe: &dyn RepoProbe) -> Option<FilterProblem> {
    let config = probe.crypt_config();
    for (key, verb) in FILTER_KEYS {
        let Some(value) = config.get(key).filter(|v| !v.is_empty()) else {
            return Some(FilterProblem::NotSet { key });
        };
        let Some(words) = shlex::split(value) else {
            return Some(FilterProblem::Unreadable { key, value: value.clone() });
        };
        let [program, said] = words.as_slice() else {
            return Some(FilterProblem::NotGitCrypt { key, verb, value: value.clone() });
        };
        if said != verb || !Path::new(program).is_absolute() {
            return Some(FilterProblem::NotGitCrypt { key, verb, value: value.clone() });
        }
        if !probe.is_executable(Path::new(program)) {
            return Some(FilterProblem::MissingProgram { key, program: program.clone() });
        }
    }
    if probe.is_true(REQUIRED_KEY) { None } else { Some(FilterProblem::NotRequired) }
}

fn signs_of_encryption(probe: &dyn RepoProbe, revisions: &dyn Revisions, files: &dyn StoreFiles) -> bool {
    let working = files.read_bytes(&GITATTRIBUTES).is_ok_and(|b| names_the_filter(&String::from_utf8_lossy(&b)));
    working || head_signs_encryption(revisions) || has_ciphertext_file(probe, files)
}

fn head_signs_encryption(revisions: &dyn Revisions) -> bool {
    let crypt_dir = RelPath::from_static(CRYPT_DIR);
    if matches!(revisions.at_head(&crypt_dir), Ok(Revision::Tree | Revision::Blob(_))) {
        return true;
    }
    matches!(revisions.at_head(&GITATTRIBUTES), Ok(Revision::Blob(b)) if names_the_filter(&String::from_utf8_lossy(&b)))
}

fn names_the_filter(text: &str) -> bool {
    text.lines().any(|line| line.split_whitespace().any(|word| word == "filter=git-crypt"))
}

fn has_ciphertext_file(probe: &dyn RepoProbe, files: &dyn StoreFiles) -> bool {
    probe
        .tracked_files()
        .iter()
        .filter(|p| !is_plaintext_path(p))
        .any(|p| files.read_prefix(p, CRYPT_HEADER.len()).is_ok_and(|bytes| is_ciphertext(&bytes)))
}

impl CryptState {
    pub fn name(&self) -> &'static str {
        match self {
            CryptState::Off => "off",
            CryptState::Plain => "plain",
            CryptState::Locked(_) => "locked",
            CryptState::Unlocked => "unlocked",
        }
    }

    pub fn detail(&self) -> String {
        match self {
            CryptState::Off => "not a git repository".to_owned(),
            CryptState::Plain | CryptState::Unlocked => self.name().to_owned(),
            CryptState::Locked(l) => match &l.cause {
                Cause::NoKey(_) => "no key on this checkout".to_owned(),
                Cause::Filter(problem) => format!("the git-crypt filter cannot run ({problem})"),
                Cause::NoGitDir { .. } => "git cannot say where the repository is".to_owned(),
                Cause::GitDoesNotRun { detail, .. } => format!("git does not run ({detail})"),
                Cause::NoGit(no_git) => no_git.detail.clone(),
            },
        }
    }

    pub fn remedy(&self) -> Option<Remedy> {
        match self {
            CryptState::Off | CryptState::Unlocked => None,
            CryptState::Plain => Some(Remedy::Init),
            CryptState::Locked(l) => Some(match &l.cause {
                Cause::NoKey(ways) => Remedy::Unlock { hooks_first: !l.hooks, ways: *ways },
                Cause::Filter(_) => Remedy::Repoint { hooks_first: !l.hooks },
                Cause::NoGitDir { store } => Remedy::CheckRepository { store: store.clone() },
                Cause::GitDoesNotRun { remedy, .. } | Cause::NoGit(NoGit { remedy, .. }) => Remedy::Git(remedy.clone()),
            }),
        }
    }

    pub fn message(&self) -> Option<String> {
        let remedy = self.remedy()?;
        match self {
            CryptState::Plain => Some(format!("this store is not encrypted: {remedy}")),
            CryptState::Locked(locked) => Some(match (&locked.cause, remedy.run()) {
                (_, Some(run)) => format!("store is locked (git-crypt): run {run}"),
                (Cause::NoGitDir { .. } | Cause::GitDoesNotRun { .. }, None) => {
                    format!("cannot tell whether the store is locked ({}): {remedy}", self.detail())
                }
                (Cause::NoGit(no_git), None) => no_git.refusal.clone(),
                (_, None) => format!("store is locked (git-crypt): {remedy}"),
            }),
            CryptState::Off | CryptState::Unlocked => None,
        }
    }

    pub fn hooks(&self) -> bool {
        match self {
            CryptState::Locked(l) => l.hooks,
            _ => true,
        }
    }

    pub fn missing_program(&self) -> Option<&str> {
        match self {
            CryptState::Locked(Locked {
                cause: Cause::Filter(FilterProblem::MissingProgram { program, .. }), ..
            }) => Some(program),
            _ => None,
        }
    }

    pub fn opens_with(&self, probe: &dyn RepoProbe, files: &dyn StoreFiles) -> Option<Ways> {
        match self {
            CryptState::Locked(Locked { cause: Cause::NoKey(ways), .. }) => Some(*ways),
            CryptState::Unlocked | CryptState::Locked(Locked { cause: Cause::Filter(_), .. }) => {
                Some(Ways::of(probe, files))
            }
            CryptState::Off | CryptState::Plain | CryptState::Locked(_) => None,
        }
    }

    pub fn needs_key(&self) -> bool {
        matches!(self, CryptState::Locked(Locked { cause: Cause::NoKey(_), .. }))
    }

    pub fn with_hooks(self, hooks: bool) -> CryptState {
        match self {
            CryptState::Locked(l) => CryptState::Locked(Locked { hooks, ..l }),
            other => other,
        }
    }
}

impl Remedy {
    pub fn run(&self) -> Option<String> {
        let (command, note, hooks_first) = self.command()?;
        let first = if hooks_first { format!("`{HOOKS_INSTALL}` first, then ") } else { String::new() };
        Some(format!("{first}`{command}`{note}"))
    }

    pub fn typed(&self) -> Vec<&'static str> {
        let command = self.command();
        let hooks = command.filter(|(_, _, hooks_first)| *hooks_first).map(|_| HOOKS_INSTALL);
        hooks.into_iter().chain(command.map(|(command, ..)| command)).collect()
    }

    fn command(&self) -> Option<(&'static str, &'static str, bool)> {
        match self {
            Remedy::Unlock { hooks_first, ways } => Some((UNLOCK_COMMAND, ways.note(), *hooks_first)),
            Remedy::Repoint { hooks_first } => Some((REPOINT_COMMAND, "", *hooks_first)),
            _ => None,
        }
    }
}

pub const UNLOCK_COMMAND: &str = "pinax encrypt --unlock";

pub const REPOINT_COMMAND: &str = "pinax encrypt --repoint";

pub(crate) const HOOKS_INSTALL: &str = "pinax hooks --install";

impl fmt::Display for Remedy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some((command, note, hooks_first)) = self.command() {
            if hooks_first {
                write!(f, "{HOOKS_INSTALL} first, then ")?;
            }
            return write!(f, "{command}{note}");
        }
        match self {
            Remedy::Init => f.write_str("create an encrypted store with `pinax init` and copy its content in"),
            Remedy::CheckRepository { store } => write!(f, "check the repository: git -C {} status", store.display()),
            Remedy::Git(text) => f.write_str(text),
            Remedy::Unlock { .. } | Remedy::Repoint { .. } => Ok(()),
        }
    }
}

impl fmt::Display for FilterProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FilterProblem::NotSet { key } => write!(f, "{key} is not set"),
            FilterProblem::Unreadable { key, value } => write!(f, "{key} cannot be read: {}", repr(value)),
            FilterProblem::NotGitCrypt { key, verb, value } => {
                write!(f, "{key} is not `<absolute git-crypt> {verb}`: {}", repr(value))
            }
            FilterProblem::MissingProgram { key, program } => write!(f, "{key} names a missing program: {program}"),
            FilterProblem::NotRequired => write!(f, "{REQUIRED_KEY} is not true"),
        }
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::{MemoryRevisions, MemoryStore};

    use super::*;
    use crate::ports::MemoryRepo;

    const GC: &str = "/nix/store/x-git-crypt/bin/git-crypt";

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a store path")
    }

    fn unlocked() -> MemoryRepo {
        MemoryRepo::new(Checkout::Repository { has_key: true })
            .with_config("filter.git-crypt.clean", &format!("\"{GC}\" clean"))
            .with_config("filter.git-crypt.smudge", &format!("{GC} smudge"))
            .with_config("diff.git-crypt.textconv", &format!("{GC} diff"))
            .with_config("filter.git-crypt.required", "true")
            .with_executable(GC)
    }

    fn no_key() -> MemoryRepo {
        MemoryRepo::new(Checkout::Repository { has_key: false })
    }

    fn state(repo: &MemoryRepo, revs: &MemoryRevisions, files: &MemoryStore) -> CryptState {
        crypt_state(Path::new("/s"), repo, revs, files)
    }

    fn cipher() -> Vec<u8> {
        let mut c = CRYPT_HEADER.to_vec();
        c.extend_from_slice(b"\x01rest");
        c
    }

    #[test]
    fn no_repository_is_off() {
        let st = state(&MemoryRepo::new(Checkout::NotARepository), &MemoryRevisions::new(), &MemoryStore::new());
        assert_eq!((st.name(), st.detail(), st.remedy()), ("off", "not a git repository".to_owned(), None));
    }

    #[test]
    fn the_key_and_a_filter_that_runs_is_unlocked() {
        let st = state(&unlocked(), &MemoryRevisions::without_head(), &MemoryStore::new());
        assert_eq!((st.name(), st.detail(), st.remedy(), st.hooks()), ("unlocked", "unlocked".to_owned(), None, true));
    }

    #[test]
    fn no_sign_is_plain() {
        let files = MemoryStore::new().with(path(".gitattributes"), "*.md filter=git-cryptx\n");
        let st = state(&no_key().tracking(path("a.md")), &MemoryRevisions::without_head(), &files);
        assert_eq!(st, CryptState::Plain);
        assert_eq!(st.detail(), "plain");
        assert_eq!(
            st.remedy().map(|r| r.to_string()).as_deref(),
            Some("create an encrypted store with `pinax init` and copy its content in")
        );
    }

    #[test]
    fn each_sign_alone_locks_a_store_without_its_key() {
        let none = MemoryRevisions::new();
        let names = "x filter=git-crypt diff=git-crypt\n";
        let cases: [(&str, MemoryRepo, MemoryRevisions, MemoryStore); 4] = [
            ("working", no_key(), none.clone(), MemoryStore::new().with(path(".gitattributes"), names)),
            (
                "HEAD's .gitattributes",
                no_key(),
                MemoryRevisions::new().with_head(path(".gitattributes"), Revision::Blob(names.into())),
                MemoryStore::new(),
            ),
            (
                "HEAD's .git-crypt",
                no_key(),
                MemoryRevisions::new().with_head(path(".git-crypt"), Revision::Tree),
                MemoryStore::new(),
            ),
            (
                "a ciphertext file",
                no_key().tracking(path("a.md")),
                none,
                MemoryStore::new().with(path("a.md"), cipher()),
            ),
        ];
        for (why, repo, revs, files) in cases {
            let st = state(&repo, &revs, &files);
            assert_eq!(st.detail(), "no key on this checkout", "{why}");
            assert_eq!(st.remedy(), Some(Remedy::Unlock { hooks_first: false, ways: Ways::default() }), "{why}");
            assert!(st.needs_key(), "{why}");
        }
    }

    #[test]
    fn plaintext_paths_and_untracked_files_are_no_sign() {
        let files = MemoryStore::new()
            .with(path(".gitignore"), cipher())
            .with(path(".git-crypt/k.gpg"), cipher())
            .with(path("untracked.md"), cipher())
            .with(path(".gitattributes"), cipher());
        let repo = no_key().tracking(path(".gitignore")).tracking(path(".git-crypt/k.gpg"));
        assert_eq!(state(&repo, &MemoryRevisions::without_head(), &files), CryptState::Plain);
    }

    #[test]
    fn each_filter_problem_with_its_detail() {
        let cases = [
            (unlocked().without_config("filter.git-crypt.clean"), "filter.git-crypt.clean is not set"),
            (unlocked().with_config("filter.git-crypt.clean", ""), "filter.git-crypt.clean is not set"),
            (
                unlocked().with_config("filter.git-crypt.clean", "cat"),
                "filter.git-crypt.clean is not `<absolute git-crypt> clean`: 'cat'",
            ),
            (
                unlocked().with_config("filter.git-crypt.smudge", &format!("{GC} clean")),
                "filter.git-crypt.smudge is not `<absolute git-crypt> smudge`: '/nix/store/x-git-crypt/bin/git-crypt clean'",
            ),
            (
                unlocked().with_config("filter.git-crypt.clean", "git-crypt clean"),
                "filter.git-crypt.clean is not `<absolute git-crypt> clean`: 'git-crypt clean'",
            ),
            (
                unlocked().with_config("filter.git-crypt.clean", "\"/x clean"),
                "filter.git-crypt.clean cannot be read: '\"/x clean'",
            ),
            (
                unlocked().with_config("diff.git-crypt.textconv", "/nonexistent/git-crypt diff"),
                "diff.git-crypt.textconv names a missing program: /nonexistent/git-crypt",
            ),
            (unlocked().without_config("filter.git-crypt.required"), "filter.git-crypt.required is not true"),
            (unlocked().with_config("filter.git-crypt.required", "false"), "filter.git-crypt.required is not true"),
        ];
        for (repo, detail) in cases {
            let st = state(&repo, &MemoryRevisions::new(), &MemoryStore::new());
            assert_eq!(st.detail(), format!("the git-crypt filter cannot run ({detail})"));
            assert_eq!(st.remedy().map(|r| r.to_string()).as_deref(), Some("pinax encrypt --repoint"));
            assert!(!st.needs_key());
        }
    }

    #[test]
    fn git_that_cannot_place_the_repository_or_does_not_run() {
        let st = state(&MemoryRepo::new(Checkout::NoGitDir), &MemoryRevisions::new(), &MemoryStore::new());
        assert_eq!(
            (st.name(), st.detail(), st.remedy().map(|r| r.to_string())),
            (
                "locked",
                "git cannot say where the repository is".to_owned(),
                Some("check the repository: git -C /s status".to_owned())
            )
        );
        let repo =
            MemoryRepo::new(Checkout::GitDoesNotRun { detail: "/x/git: not found".into(), remedy: "fix git".into() });
        let st = state(&repo, &MemoryRevisions::new(), &MemoryStore::new());
        assert_eq!(st.detail(), "git does not run (/x/git: not found)");
        assert_eq!(st.remedy(), Some(Remedy::Git("fix git".into())));
    }

    #[test]
    fn a_failed_hooks_check_installs_the_hooks_first() {
        let files = MemoryStore::new().with(path(".gitattributes"), "* filter=git-crypt\n");
        let st = state(&no_key(), &MemoryRevisions::new(), &files).with_hooks(false);
        assert!(!st.hooks());
        assert_eq!(
            st.remedy().map(|r| r.to_string()).as_deref(),
            Some("pinax hooks --install first, then pinax encrypt --unlock (needs its key file: --key-file <file>)")
        );
        assert!(CryptState::Unlocked.with_hooks(false).hooks(), "only a locked store judges its hooks");
    }
}
