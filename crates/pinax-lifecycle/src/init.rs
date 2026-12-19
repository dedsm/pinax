//! A new store (brain.py's `cmd_init`, 12808–12880): what it holds before its first commit, how it is made, and
//! what `pinax init` says. The store is the scaffold (`manual`, the manual's tables in place), the fixed
//! `.gitattributes` and `.gitignore` (the Encryption context's bytes) and `pinax.toml`, the scaffold `config
//! --defaults` prints. `make` runs init in brain's order and undoes it whole when a step fails: the place and the
//! repository through this context's RepoSetup, the files and the stamp through the store writer, and the steps other
//! contexts own (git-crypt, the filter, normalize, the hooks, the store's state) through `Owners`, which the
//! composition root wires to each owner, as an unlock takes its hooks step.

use std::io::Write;
use std::path::Path;

use pinax_config::scaffold::{self, STORE_FILE};
use pinax_encryption::fixed::{GITATTRIBUTES, GITIGNORE};
use pinax_encryption::state::CryptState;
use pinax_kernel::manual_table::ManualTable;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::StoreWriter;

use crate::manual::{self, MissingTable};
use crate::ports::{Place, RepoSetup};
use crate::stamp;
use crate::version::{CLI_VERSION, STAMP};

/// The key the store's key is encrypted to: the one given (`--gpg-key`), git's user.signingkey (the default), or
/// none (`--no-gpg`: a symmetric key the owner exports).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key<'a> {
    /// `--gpg-key K`, passed to git-crypt as given.
    Given(&'a str),
    /// Neither flag: git's user.signingkey, as the new repository reads it.
    Signing,
    /// `--no-gpg`.
    None,
}

/// A step of the making run by an outside program, whose failure init reports with what the program said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// `git init`: the repository.
    GitInit,
    /// `git-crypt init`: the store's key.
    GitCryptInit,
    /// `git-crypt add-gpg-user`: the key encrypted to a GPG key.
    AddGpgUser,
}

impl Step {
    /// The step as init names it.
    fn name(self) -> &'static str {
        match self {
            Step::GitInit => "git init",
            Step::GitCryptInit => "git-crypt init",
            Step::AddGpgUser => "git-crypt add-gpg-user",
        }
    }

    /// The refusal its failure is.
    fn code(self) -> RefusalCode {
        match self {
            Step::GitInit => RefusalCode::NotARepository,
            Step::GitCryptInit => RefusalCode::StorePlain,
            Step::AddGpgUser => RefusalCode::KeyUnavailable,
        }
    }
}

/// The steps of init that other contexts own, each run in the new store; the composition root wires each to its
/// owner. A step that refuses says so in its owner's words.
pub struct Owners<'a> {
    /// git-crypt is found, before anything is made (the Encryption context's GitCrypt).
    pub git_crypt: &'a dyn Fn() -> Result<(), Refusal>,
    /// `git-crypt init`: what it said when it failed.
    pub crypt_init: &'a dyn Fn() -> Result<(), String>,
    /// `git-crypt add-gpg-user` for the key: what it said when it failed.
    pub add_gpg_user: &'a dyn Fn(&str) -> Result<(), String>,
    /// The filter pointed at git-crypt and required, as an unlock sets it.
    pub filter: &'a dyn Fn() -> Result<(), Refusal>,
    /// The scaffold's pages normalized from the clock, silently (the Pages context's normalize).
    pub normalize: &'a dyn Fn() -> Result<(), Refusal>,
    /// The hooks installed and their problems, none when they verify (the Commits context's).
    pub hooks: &'a dyn Fn() -> Result<Vec<String>, Refusal>,
    /// The store's encryption state once made.
    pub state: &'a dyn Fn() -> CryptState,
}

/// Makes the store `setup` reaches at `dest`, encrypted to `key`, its manual's tables this context's and those
/// `contributed`; `encrypting to` said on `notes`. Refused before anything is made when the place is taken or git-crypt
/// is not found; once something is made, a step that fails removes it all, and its refusal is returned.
pub fn make(
    dest: &Path,
    key: Key<'_>,
    setup: &dyn RepoSetup,
    writer: &dyn StoreWriter,
    contributed: &[&dyn ManualTable],
    owners: &Owners<'_>,
    notes: &mut dyn Write,
) -> Result<(), Refusal> {
    let place = setup.place();
    if place == Place::Taken {
        return Err(taken(dest));
    }
    (owners.git_crypt)()?;
    let files =
        files(contributed).map_err(|missing| Refusal::new(RefusalCode::BadValue, format!("the manual: {missing}")))?;
    // A place that changed since it was looked at is left as it is: create undoes only its own work.
    setup.create(place).map_err(|why| failed(Step::GitInit, &why))?;
    let made = steps(key, setup, writer, &files, owners, notes);
    if made.is_err() {
        setup.remove(place == Place::Empty);
    }
    made
}

/// The making in the new repository, step by step in brain's order; the first step that fails stops it.
fn steps(
    key: Key<'_>,
    setup: &dyn RepoSetup,
    writer: &dyn StoreWriter,
    files: &[(RelPath, Vec<u8>)],
    owners: &Owners<'_>,
    notes: &mut dyn Write,
) -> Result<(), Refusal> {
    let key = match key {
        Key::Given(key) => Some(key.to_owned()),
        Key::Signing => Some(setup.signing_key().ok_or_else(no_key)?),
        Key::None => None,
    };
    for (path, bytes) in files {
        writer.write(path, bytes).map_err(|why| unwritten(path, &why.to_string()))?;
    }
    (owners.crypt_init)().map_err(|why| failed(Step::GitCryptInit, &why))?;
    if let Some(key) = key {
        // A note that cannot be written changes nothing about the run.
        let _ = writeln!(notes, "{}", encrypting_to(&key));
        (owners.add_gpg_user)(&key).map_err(|why| failed(Step::AddGpgUser, &why))?;
    }
    (owners.filter)()?;
    (owners.normalize)()?;
    stamp::write(writer).map_err(|why| unwritten(&STAMP, &why.to_string()))?;
    let problems = (owners.hooks)()?;
    if !problems.is_empty() {
        return Err(hooks_unverified(&problems));
    }
    match (owners.state)() {
        CryptState::Unlocked => Ok(()),
        state => Err(not_unlocked(&state)),
    }
}

/// Every file of a new store, by its path: the scaffold with the manual's tables (this context's and those
/// `contributed`), the fixed files and `pinax.toml`.
pub fn files(contributed: &[&dyn ManualTable]) -> Result<Vec<(RelPath, Vec<u8>)>, MissingTable> {
    let mut files = manual::render(contributed)?;
    files.push((RelPath::from_static(".gitattributes"), GITATTRIBUTES.as_bytes().to_vec()));
    files.push((RelPath::from_static(".gitignore"), GITIGNORE.as_bytes().to_vec()));
    files.push((STORE_FILE, scaffold::text().into_bytes()));
    Ok(files)
}

/// The place is taken: something is there that is not an empty directory.
fn taken(dest: &Path) -> Refusal {
    Refusal::new(
        RefusalCode::BadValue,
        format!("{} exists and is not empty — init only creates a new store", dest.display()),
    )
}

/// Neither `--gpg-key` nor git's user.signingkey names a key, and `--no-gpg` was not given.
fn no_key() -> Refusal {
    Refusal::new(
        RefusalCode::MissingArgument,
        "no GPG key: pass --gpg-key, or --no-gpg for a symmetric key you export yourself (git-crypt export-key)",
    )
}

/// A step of the making that failed, and what its program said.
fn failed(step: Step, why: &str) -> Refusal {
    Refusal::new(step.code(), format!("{} failed: {}", step.name(), why.trim()))
}

/// A file of the new store that could not be written.
pub fn unwritten(path: &RelPath, why: &str) -> Refusal {
    Refusal::new(RefusalCode::BadValue, format!("{path}: cannot be written ({why})"))
}

/// The hooks were installed but do not verify: each problem.
fn hooks_unverified(problems: &[String]) -> Refusal {
    Refusal::new(RefusalCode::GateFailed, format!("the hooks do not verify: {}", problems.join("; ")))
}

/// The new store is not unlocked once made.
fn not_unlocked(state: &CryptState) -> Refusal {
    Refusal::new(
        RefusalCode::StoreLocked,
        format!("the new store is {} ({}), not unlocked", state.name(), state.detail()),
    )
}

/// What init says on stderr before git-crypt encrypts the store's key to `key`.
fn encrypting_to(key: &str) -> String {
    format!("encrypting to {key}")
}

/// What init prints once the store at `dest` is made: where, and the first commit, which names the store
/// (`PINAX_DIR=<dest>`) unless it is `bare`, the store a bare `pinax` reaches.
pub fn initialised(dest: &Path, bare: Option<&Path>) -> String {
    let quoted = quote(dest);
    let pinax = pinax_for(dest, bare);
    format!(
        "initialised {} (branch main, v{CLI_VERSION}, encrypted, hooks installed); nothing is committed yet. First \
         commit:\n  git -C {quoted} ls-files -z --cached --others --exclude-standard | {pinax} commit \
         --paths-from-stdin",
        dest.display()
    )
}

/// `pinax` as a printed next step runs it on the store at `dest`: bare when `dest` is `bare`, the store a bare `pinax`
/// reaches, else `PINAX_DIR=<dest> pinax`, the path quoted as a shell reads it (brain.py's `_brain_for`).
pub(crate) fn pinax_for(dest: &Path, bare: Option<&Path>) -> String {
    if bare == Some(dest) { "pinax".to_owned() } else { format!("PINAX_DIR={} pinax", quote(dest)) }
}

/// `path` as a shell reads it (Python's `shlex.quote`).
fn quote(path: &Path) -> String {
    let text = path.to_string_lossy();
    shlex::try_quote(&text).map_or_else(|_| text.to_string(), |q| q.into_owned())
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use pinax_encryption::state::{Cause, Locked};
    use pinax_kernel::store::MemoryStore;
    use pinax_kernel::store::StoreFiles;

    use super::*;

    /// A place in memory, and what init did to it.
    struct Ground {
        place: Place,
        create: Result<(), String>,
        signing_key: Option<&'static str>,
        done: RefCell<Vec<String>>,
    }

    impl Ground {
        fn free() -> Ground {
            Ground { place: Place::Free, create: Ok(()), signing_key: None, done: RefCell::default() }
        }
        fn did(&self, what: impl Into<String>) {
            self.done.borrow_mut().push(what.into());
        }
        fn done(&self) -> Vec<String> {
            self.done.borrow().clone()
        }
    }

    impl RepoSetup for Ground {
        fn place(&self) -> Place {
            self.place
        }
        fn create(&self, _place: Place) -> Result<(), String> {
            self.did("create");
            self.create.clone()
        }
        fn clone(&self, _url: &str, _from: &Path, _place: Place) -> Result<(), String> {
            unreachable!("init never clones")
        }
        fn signing_key(&self) -> Option<String> {
            self.signing_key.map(str::to_owned)
        }
        fn remove(&self, existed: bool) {
            self.did(format!("remove existed={existed}"));
        }
    }

    struct Empty(&'static str);
    impl ManualTable for Empty {
        fn name(&self) -> &'static str {
            self.0
        }
        fn table(&self) -> pinax_kernel::manual_table::Table {
            pinax_kernel::manual_table::Table::new(&["x"])
        }
    }

    /// Runs `make` with each owner's step recorded on the ground, the step named by `failing` refusing (git-crypt not
    /// found, a refused key, the hooks not verifying, the store not unlocked).
    fn run(ground: &Ground, key: Key<'_>, failing: &str, store: &MemoryStore) -> (Result<(), Refusal>, String) {
        let step = |name: &'static str| {
            ground.did(name);
            name == failing
        };
        let owners = Owners {
            git_crypt: &|| match step("git-crypt found") {
                true => Err(Refusal::new(RefusalCode::StorePlain, "git-crypt not found")),
                false => Ok(()),
            },
            crypt_init: &|| match step("git-crypt init") {
                true => Err("no\n".to_owned()),
                false => Ok(()),
            },
            add_gpg_user: &|key| {
                ground.did(format!("add-gpg-user {key}"));
                match failing == "add-gpg-user" {
                    true => Err("gpg: error\n".to_owned()),
                    false => Ok(()),
                }
            },
            filter: &|| {
                step("filter");
                Ok(())
            },
            normalize: &|| {
                step("normalize");
                Ok(())
            },
            hooks: &|| match step("hooks") {
                true => Ok(vec!["pre-commit is missing".to_owned()]),
                false => Ok(vec![]),
            },
            state: &|| match step("state") {
                true => CryptState::Locked(Locked { cause: Cause::NoKey, hooks: true }),
                false => CryptState::Unlocked,
            },
        };
        let mut notes = Vec::new();
        let made = make(Path::new("/s"), key, ground, store, &[&Empty("config"), &Empty("verbs")], &owners, &mut notes);
        (made, String::from_utf8(notes).expect("UTF-8 notes"))
    }

    #[test]
    fn init_runs_each_step_in_brain_s_order_and_leaves_the_store_stamped() {
        let ground = Ground::free();
        let store = MemoryStore::new();
        let (made, notes) = run(&ground, Key::Given("ABCD"), "", &store);
        assert_eq!(made, Ok(()));
        assert_eq!(notes, "encrypting to ABCD\n");
        assert_eq!(
            ground.done(),
            [
                "git-crypt found",
                "create",
                "git-crypt init",
                "add-gpg-user ABCD",
                "filter",
                "normalize",
                "hooks",
                "state"
            ]
        );
        assert_eq!(store.read_raw(&STAMP).expect("the stamp"), b"23\n");
        assert!(store.read_raw(&RelPath::from_static("AGENTS.md")).is_ok());
    }

    #[test]
    fn without_a_key_git_crypt_is_not_asked_to_encrypt_to_one() {
        let ground = Ground::free();
        let (made, notes) = run(&ground, Key::None, "", &MemoryStore::new());
        assert_eq!(made, Ok(()));
        assert_eq!(notes, "");
        assert!(!ground.done().iter().any(|d| d.starts_with("add-gpg-user")));
    }

    #[test]
    fn the_signing_key_is_the_key_when_none_is_given_and_none_refuses_after_undoing_the_repository() {
        let ground = Ground { signing_key: Some("SIGN"), ..Ground::free() };
        run(&ground, Key::Signing, "", &MemoryStore::new()).0.expect("made");
        assert!(ground.done().contains(&"add-gpg-user SIGN".to_owned()));

        let ground = Ground::free();
        let refusal = run(&ground, Key::Signing, "", &MemoryStore::new()).0.expect_err("no key");
        assert_eq!(refusal.code(), RefusalCode::MissingArgument);
        assert_eq!(ground.done(), ["git-crypt found", "create", "remove existed=false"]);
    }

    #[test]
    fn a_place_that_is_taken_or_no_git_crypt_refuses_before_anything_is_made() {
        let ground = Ground { place: Place::Taken, ..Ground::free() };
        let refusal = run(&ground, Key::None, "", &MemoryStore::new()).0.expect_err("taken");
        assert_eq!(refusal.to_string(), "/s exists and is not empty — init only creates a new store");
        assert_eq!(ground.done(), Vec::<String>::new());

        let ground = Ground::free();
        run(&ground, Key::None, "git-crypt found", &MemoryStore::new()).0.expect_err("no git-crypt");
        assert_eq!(ground.done(), ["git-crypt found"]);
    }

    #[test]
    fn each_failing_step_is_its_refusal_and_removes_what_init_made() {
        for (failing, code, says) in [
            ("git-crypt init", RefusalCode::StorePlain, "git-crypt init failed: no"),
            ("add-gpg-user", RefusalCode::KeyUnavailable, "git-crypt add-gpg-user failed: gpg: error"),
            ("hooks", RefusalCode::GateFailed, "the hooks do not verify: pre-commit is missing"),
            ("state", RefusalCode::StoreLocked, "the new store is locked"),
        ] {
            let ground = Ground { place: Place::Empty, ..Ground::free() };
            let refusal = run(&ground, Key::Given("K"), failing, &MemoryStore::new()).0.expect_err(failing);
            assert_eq!(refusal.code(), code, "{failing}");
            assert!(refusal.to_string().starts_with(says), "{failing}: {refusal}");
            assert_eq!(ground.done().last().map(String::as_str), Some("remove existed=true"), "{failing}");
        }
    }

    #[test]
    fn a_repository_git_cannot_make_is_git_init_s_failure_and_init_removes_nothing_itself() {
        let ground = Ground { create: Err("fatal: cannot mkdir".to_owned()), ..Ground::free() };
        let refusal = run(&ground, Key::None, "", &MemoryStore::new()).0.expect_err("git init");
        assert_eq!(refusal.code(), RefusalCode::NotARepository);
        assert_eq!(refusal.to_string(), "git init failed: fatal: cannot mkdir");
        assert_eq!(ground.done(), ["git-crypt found", "create"]);
    }

    #[test]
    fn the_first_commit_names_the_store_unless_a_bare_pinax_reaches_it() {
        let dest = Path::new("/s/my store");
        let line = initialised(dest, Some(dest));
        assert!(line.starts_with("initialised /s/my store (branch main, v23, encrypted, hooks installed);"));
        assert!(line.ends_with(
            "git -C '/s/my store' ls-files -z --cached --others --exclude-standard | pinax commit --paths-from-stdin"
        ));
        assert!(initialised(dest, Some(Path::new("/other"))).contains("| PINAX_DIR='/s/my store' pinax commit"));
        assert!(initialised(dest, None).contains("| PINAX_DIR='/s/my store' pinax commit"));
    }

    #[test]
    fn a_new_store_holds_the_fixed_files_and_the_scaffold_s_settings() {
        let files = files(&[&Empty("config"), &Empty("verbs")]).expect("the files");
        let get = |p: &str| files.iter().find(|(path, _)| path.as_str() == p).map(|(_, b)| b.clone());
        assert_eq!(get(".gitattributes"), Some(GITATTRIBUTES.as_bytes().to_vec()));
        assert_eq!(get(".gitignore"), Some(GITIGNORE.as_bytes().to_vec()));
        assert_eq!(get("pinax.toml"), Some(scaffold::text().into_bytes()));
    }
}
