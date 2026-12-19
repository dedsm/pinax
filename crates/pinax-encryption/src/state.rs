//! The store's crypt state: a total decision, taken in a fixed order (brain.py's `_crypt_state`, `_filter_problem`,
//! `_head_signs_encryption`, `_names_the_filter` and `_ciphertext_files`).
//!
//! `Unlocked` when this checkout has the key and the filter can run (the only state that is written, committed or
//! pushed); else `Locked` on any sign of encryption (the key, a `filter=git-crypt` line in HEAD's or the working
//! `.gitattributes`, a `.git-crypt/` entry in HEAD, a tracked working file that is still ciphertext); else `Plain`
//! (never encrypted: read, never written). A directory that is no git repository at all is `Off`. Filter keys alone
//! decide nothing, and the `.gitattributes` bytes are the gate's (G4), not the state's.

use std::fmt;
use std::path::{Path, PathBuf};

use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{CRYPT_HEADER, Revision, Revisions, StoreFiles, is_ciphertext};

use crate::fixed::{CRYPT_DIR, is_plaintext_path};
use crate::ports::{Checkout, RepoProbe};

/// The store's encryption state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CryptState {
    /// Not a git repository at all.
    Off,
    /// A repository with no sign of encryption: read, never written.
    Plain,
    /// Encrypted, and not readable or writable here, for the reason it holds.
    Locked(Locked),
    /// The key is here and the filter can run.
    Unlocked,
}

/// Why a store is locked, and whether its hooks check passed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Locked {
    pub cause: Cause,
    /// Whether the hooks check passes (only judged when locked): the remedy installs them first when it does not.
    pub hooks: bool,
}

/// What a locked state rests on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cause {
    /// No key on this checkout: an unlock (with the GPG key) fixes it.
    NoKey,
    /// The key is here but the filter cannot run: re-pointing it fixes it.
    Filter(FilterProblem),
    /// git ran and could not say where the repository is.
    NoGitDir {
        /// The store, which the remedy names.
        store: PathBuf,
    },
    /// git did not run.
    GitDoesNotRun { detail: String, remedy: String },
}

/// Why the git-crypt filter cannot run (brain's `_filter_problem`): each of the three keys must name an existing
/// executable by absolute path with git-crypt's verb, and `filter.git-crypt.required` must be true.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FilterProblem {
    /// The key is not set (or set to nothing).
    NotSet { key: &'static str },
    /// The value cannot be split into words (an unbalanced quote).
    Unreadable { key: &'static str, value: String },
    /// The value is not `<absolute path> <verb>`.
    NotGitCrypt { key: &'static str, verb: &'static str, value: String },
    /// The program it names is not an executable file.
    MissingProgram { key: &'static str, program: String },
    /// `filter.git-crypt.required` is not true.
    NotRequired,
}

/// What fixes a state, when something does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Remedy {
    /// A plain store: start an encrypted one and move the content.
    Init,
    /// `pinax encrypt --unlock`, after installing the hooks when `hooks_first`.
    Unlock { hooks_first: bool },
    /// `pinax encrypt --repoint`, after installing the hooks when `hooks_first`.
    Repoint { hooks_first: bool },
    /// Look at the repository with git itself.
    CheckRepository { store: PathBuf },
    /// Get a git that runs: the text says how, from where git was found.
    Git(String),
}

/// The filter's keys, each with the verb git-crypt's command takes there.
pub(crate) const FILTER_KEYS: [(&str, &str); 3] =
    [("filter.git-crypt.clean", "clean"), ("filter.git-crypt.smudge", "smudge"), ("diff.git-crypt.textconv", "diff")];

/// The key that makes git refuse to run without the filter.
pub(crate) const REQUIRED_KEY: &str = "filter.git-crypt.required";

/// The working and HEAD file whose lines may name the filter.
const GITATTRIBUTES: RelPath = RelPath::from_static(".gitattributes");

/// The state of the store at `store`, from its repository (`probe`), its HEAD (`revisions`) and its working files
/// (`files`). The hooks check is not judged here: `Locked::hooks` is true until its owner sets it (`with_hooks`).
pub fn crypt_state(
    store: &Path,
    probe: &dyn RepoProbe,
    revisions: &dyn Revisions,
    files: &dyn StoreFiles,
) -> CryptState {
    let has_key = match probe.checkout() {
        Checkout::NotARepository => return CryptState::Off,
        Checkout::GitDoesNotRun { detail, remedy } => return locked(Cause::GitDoesNotRun { detail, remedy }),
        Checkout::NoGitDir => return locked(Cause::NoGitDir { store: store.to_path_buf() }),
        Checkout::Repository { has_key } => has_key,
    };
    let problem = if has_key { filter_problem(probe) } else { None };
    match problem {
        None if has_key => CryptState::Unlocked,
        Some(problem) => locked(Cause::Filter(problem)),
        None if signs_of_encryption(probe, revisions, files) => locked(Cause::NoKey),
        None => CryptState::Plain,
    }
}

fn locked(cause: Cause) -> CryptState {
    CryptState::Locked(Locked { cause, hooks: true })
}

/// Why the filter cannot run, or `None` when it can.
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
    let required = config.get(REQUIRED_KEY).map(|v| v.trim().to_lowercase()).unwrap_or_default();
    if matches!(required.as_str(), "true" | "yes" | "on" | "1") { None } else { Some(FilterProblem::NotRequired) }
}

/// Whether anything but the key says the store is encrypted: the working `.gitattributes`, HEAD's, a `.git-crypt/`
/// entry in HEAD, or a tracked working file that is still ciphertext. Whatever cannot be read is no sign.
fn signs_of_encryption(probe: &dyn RepoProbe, revisions: &dyn Revisions, files: &dyn StoreFiles) -> bool {
    let working = files.read_bytes(&GITATTRIBUTES).is_ok_and(|b| names_the_filter(&String::from_utf8_lossy(&b)));
    working || head_signs_encryption(revisions) || has_ciphertext_file(probe, files)
}

/// HEAD's `.gitattributes` names the filter, or HEAD holds a `.git-crypt` entry.
fn head_signs_encryption(revisions: &dyn Revisions) -> bool {
    let crypt_dir = RelPath::from_static(CRYPT_DIR);
    if matches!(revisions.at_head(&crypt_dir), Ok(Revision::Tree | Revision::Blob(_))) {
        return true;
    }
    matches!(revisions.at_head(&GITATTRIBUTES), Ok(Revision::Blob(b)) if names_the_filter(&String::from_utf8_lossy(&b)))
}

/// A line holds `filter=git-crypt` as a word of its own.
fn names_the_filter(text: &str) -> bool {
    text.lines().any(|line| line.split_whitespace().any(|word| word == "filter=git-crypt"))
}

/// A tracked file that is not plaintext by rule still starts with git-crypt's header in the working tree (its first
/// ten bytes read, a regular file only).
fn has_ciphertext_file(probe: &dyn RepoProbe, files: &dyn StoreFiles) -> bool {
    probe
        .tracked_files()
        .iter()
        .filter(|p| !is_plaintext_path(p))
        .any(|p| files.read_prefix(p, CRYPT_HEADER.len()).is_ok_and(|bytes| is_ciphertext(&bytes)))
}

impl CryptState {
    /// Its published name: `off`, `plain`, `locked` or `unlocked`.
    pub fn name(&self) -> &'static str {
        match self {
            CryptState::Off => "off",
            CryptState::Plain => "plain",
            CryptState::Locked(_) => "locked",
            CryptState::Unlocked => "unlocked",
        }
    }

    /// What it rests on: the name itself for plain and unlocked, the reason otherwise.
    pub fn detail(&self) -> String {
        match self {
            CryptState::Off => "not a git repository".to_owned(),
            CryptState::Plain | CryptState::Unlocked => self.name().to_owned(),
            CryptState::Locked(l) => match &l.cause {
                Cause::NoKey => "no key on this checkout".to_owned(),
                Cause::Filter(problem) => format!("the git-crypt filter cannot run ({problem})"),
                Cause::NoGitDir { .. } => "git cannot say where the repository is".to_owned(),
                Cause::GitDoesNotRun { detail, .. } => format!("git does not run ({detail})"),
            },
        }
    }

    /// What fixes it, when it needs fixing (plain and locked).
    pub fn remedy(&self) -> Option<Remedy> {
        match self {
            CryptState::Off | CryptState::Unlocked => None,
            CryptState::Plain => Some(Remedy::Init),
            CryptState::Locked(l) => Some(match &l.cause {
                Cause::NoKey => Remedy::Unlock { hooks_first: !l.hooks },
                Cause::Filter(_) => Remedy::Repoint { hooks_first: !l.hooks },
                Cause::NoGitDir { store } => Remedy::CheckRepository { store: store.clone() },
                Cause::GitDoesNotRun { remedy, .. } => Remedy::Git(remedy.clone()),
            }),
        }
    }

    /// What a locked or plain store says when it refuses a command, naming its remedy (brain's `_state_message`); the
    /// contracts' StoreHead gives a plain store's as its remedy.
    pub fn message(&self) -> Option<String> {
        let remedy = self.remedy()?;
        match self {
            CryptState::Plain => Some(format!("this store is not encrypted: {remedy}")),
            CryptState::Locked(locked) => Some(match (&locked.cause, remedy.run()) {
                (_, Some(run)) => format!("store is locked (git-crypt): run {run}"),
                (Cause::NoGitDir { .. } | Cause::GitDoesNotRun { .. }, None) => {
                    format!("cannot tell whether the store is locked ({}): {remedy}", self.detail())
                }
                (_, None) => format!("store is locked (git-crypt): {remedy}"),
            }),
            CryptState::Off | CryptState::Unlocked => None,
        }
    }

    /// Whether the hooks check passes: false only for a locked store whose check failed.
    pub fn hooks(&self) -> bool {
        match self {
            CryptState::Locked(l) => l.hooks,
            _ => true,
        }
    }

    /// Locked for want of the key, not a broken filter: what an unlock fixes.
    pub fn needs_key(&self) -> bool {
        matches!(self, CryptState::Locked(Locked { cause: Cause::NoKey, .. }))
    }

    /// The same state, its hooks check as `hooks` says (judged by the hooks' owner; a locked store's remedy then
    /// installs them first).
    pub fn with_hooks(self, hooks: bool) -> CryptState {
        match self {
            CryptState::Locked(l) => CryptState::Locked(Locked { hooks, ..l }),
            other => other,
        }
    }
}

impl Remedy {
    /// What to run, as a locked store's message names it after `run `: the hooks' install first when it must come
    /// first, then the command, each quoted, then its note. None for a remedy that runs no command of Pinax's.
    pub fn run(&self) -> Option<String> {
        let (command, note, hooks_first) = self.command()?;
        let first = if hooks_first { format!("`{HOOKS_INSTALL}` first, then ") } else { String::new() };
        Some(format!("{first}`{command}`{note}"))
    }

    /// The pinax command it runs, when it is one, its note, and whether the hooks go in first.
    pub(crate) fn command(&self) -> Option<(&'static str, &'static str, bool)> {
        match self {
            Remedy::Unlock { hooks_first } => Some((UNLOCK_COMMAND, " (needs your GPG key)", *hooks_first)),
            Remedy::Repoint { hooks_first } => Some((REPOINT_COMMAND, "", *hooks_first)),
            _ => None,
        }
    }
}

/// The command that unlocks a store: what a file still ciphertext names (the gate's findings, its refusals).
pub const UNLOCK_COMMAND: &str = "pinax encrypt --unlock";

/// The command that points a store's filters back at Pinax: what a locked store whose filters moved names.
pub const REPOINT_COMMAND: &str = "pinax encrypt --repoint";

/// The command that installs the hooks, which a remedy runs first when the hooks check failed.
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
            FilterProblem::Unreadable { key, value } => write!(f, "{key} cannot be read: {}", py_repr(value)),
            FilterProblem::NotGitCrypt { key, verb, value } => {
                write!(f, "{key} is not `<absolute git-crypt> {verb}`: {}", py_repr(value))
            }
            FilterProblem::MissingProgram { key, program } => write!(f, "{key} names a missing program: {program}"),
            FilterProblem::NotRequired => write!(f, "{REQUIRED_KEY} is not true"),
        }
    }
}

/// `text` as Python's `repr` writes a string, as brain's messages quote a value: in single quotes, or double ones
/// when it holds a single quote and no double one; the backslash, the quote, and the control characters escaped.
/// No crate writes Python's repr, and it is a dozen lines (D-003).
fn py_repr(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') { '"' } else { '\'' };
    let mut out = String::with_capacity(text.len() + 2);
    out.push(quote);
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || c as u32 == 0x7f => out.push_str(&format!("\\x{:02x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push(quote);
    out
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

    /// A repository with the key and a filter that runs.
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
            assert_eq!(st.remedy(), Some(Remedy::Unlock { hooks_first: false }), "{why}");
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
        for yes in ["true", " Yes ", "on", "1", "TRUE"] {
            let repo = unlocked().with_config("filter.git-crypt.required", yes);
            assert_eq!(state(&repo, &MemoryRevisions::new(), &MemoryStore::new()), CryptState::Unlocked, "{yes:?}");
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
            Some("pinax hooks --install first, then pinax encrypt --unlock (needs your GPG key)")
        );
        assert!(CryptState::Unlocked.with_hooks(false).hooks(), "only a locked store judges its hooks");
    }

    #[test]
    fn python_repr() {
        assert_eq!(py_repr("cat"), "'cat'");
        assert_eq!(py_repr("it's"), "\"it's\"");
        assert_eq!(py_repr("'\""), "'\\'\"'");
        assert_eq!(py_repr("a\\b\n\t\x01é"), "'a\\\\b\\n\\t\\x01é'");
    }
}
