use std::io::Write;
use std::path::Path;

use pinax_config::scaffold::{self, STORE_FILE};
use pinax_encryption::fixed::{GITATTRIBUTES, GITIGNORE, KEY_COPY};
use pinax_encryption::state::CryptState;
use pinax_kernel::manual_table::ManualTable;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::StoreWriter;

use crate::manual::{self, MissingTable};
use crate::ports::{Place, RepoSetup};
use crate::stamp;
use crate::version::{CLI_VERSION, STAMP, SYNCED, record};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key<'a> {
    Given(&'a str),
    Signing,
    Password,
    None,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenedBy {
    Gpg(String),
    Password,
    KeyAlone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    GitInit,
    GitCryptInit,
    AddGpgUser,
}

impl Step {
    fn name(self) -> &'static str {
        match self {
            Step::GitInit => "git init",
            Step::GitCryptInit => "git-crypt init",
            Step::AddGpgUser => "git-crypt add-gpg-user",
        }
    }

    fn code(self) -> RefusalCode {
        match self {
            Step::GitInit => RefusalCode::NotARepository,
            Step::GitCryptInit => RefusalCode::StorePlain,
            Step::AddGpgUser => RefusalCode::KeyUnavailable,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotAdded {
    NoGpg(String),
    Refused(String),
}

pub struct Owners<'a> {
    pub git_crypt: &'a dyn Fn() -> Result<(), Refusal>,
    pub crypt_init: &'a dyn Fn() -> Result<(), String>,
    pub add_gpg_user: &'a dyn Fn(&str) -> Result<(), NotAdded>,
    pub choose_password: &'a dyn Fn(&mut dyn Write) -> Result<String, Refusal>,
    pub keep_password: &'a dyn Fn(&str) -> Result<(), Refusal>,
    pub filter: &'a dyn Fn() -> Result<(), Refusal>,
    pub normalize: &'a dyn Fn() -> Result<(), Refusal>,
    pub hooks: &'a dyn Fn() -> Result<Vec<String>, Refusal>,
    pub state: &'a dyn Fn() -> CryptState,
}

pub fn make(
    dest: &Path,
    key: Key<'_>,
    setup: &dyn RepoSetup,
    writer: &dyn StoreWriter,
    contributed: &[&dyn ManualTable],
    owners: &Owners<'_>,
    notes: &mut dyn Write,
) -> Result<OpenedBy, Refusal> {
    let place = setup.place();
    if place == Place::Taken {
        return Err(taken(dest));
    }
    if let Some(why) = setup.without_git() {
        return Err(Refusal::new(Step::GitInit.code(), why));
    }
    (owners.git_crypt)()?;
    let files =
        files(contributed).map_err(|missing| Refusal::new(RefusalCode::BadValue, format!("the manual: {missing}")))?;
    let password = (key == Key::Password).then(|| (owners.choose_password)(notes)).transpose()?;
    let before = setup.before();
    setup.create(place).map_err(|why| failed(Step::GitInit, &why))?;
    let made = steps(key, password.as_deref(), setup, writer, &files, owners, notes);
    if made.is_err() {
        setup.remove(&before);
    }
    made
}

fn steps(
    key: Key<'_>,
    password: Option<&str>,
    setup: &dyn RepoSetup,
    writer: &dyn StoreWriter,
    files: &[(RelPath, Vec<u8>)],
    owners: &Owners<'_>,
    notes: &mut dyn Write,
) -> Result<OpenedBy, Refusal> {
    let key = match key {
        Key::Given(key) => Some(key.to_owned()),
        Key::Signing => Some(setup.gpg_signing_key().ok_or_else(no_key)?),
        Key::Password | Key::None => None,
    };
    for (path, bytes) in files {
        writer.write(path, bytes).map_err(|why| unwritten(path, &why.to_string()))?;
    }
    (owners.crypt_init)().map_err(|why| failed(Step::GitCryptInit, &why))?;
    if let Some(key) = &key {
        let _ = writeln!(notes, "{}", encrypting_to(key));
        (owners.add_gpg_user)(key).map_err(|why| match why {
            NotAdded::NoGpg(why) => Refusal::new(Step::AddGpgUser.code(), why),
            NotAdded::Refused(why) => failed(Step::AddGpgUser, &why),
        })?;
    }
    if let Some(password) = password {
        (owners.keep_password)(password)?;
    }
    (owners.filter)()?;
    (owners.normalize)()?;
    stamp::write(writer).map_err(|why| unwritten(&STAMP, &why.to_string()))?;
    let problems = (owners.hooks)()?;
    if !problems.is_empty() {
        return Err(hooks_unverified(&problems));
    }
    match (owners.state)() {
        CryptState::Unlocked => Ok(match key {
            Some(key) => OpenedBy::Gpg(key),
            None if password.is_some() => OpenedBy::Password,
            None => OpenedBy::KeyAlone,
        }),
        state => Err(not_unlocked(&state)),
    }
}

pub fn files(contributed: &[&dyn ManualTable]) -> Result<Vec<(RelPath, Vec<u8>)>, MissingTable> {
    let mut files = manual::render(contributed)?;
    files.push((RelPath::from_static(".gitattributes"), GITATTRIBUTES.as_bytes().to_vec()));
    files.push((RelPath::from_static(".gitignore"), GITIGNORE.as_bytes().to_vec()));
    files.push((STORE_FILE, scaffold::text().into_bytes()));
    files.push((SYNCED, record().into_bytes()));
    Ok(files)
}

fn taken(dest: &Path) -> Refusal {
    Refusal::new(
        RefusalCode::BadValue,
        format!("{} exists and is not empty — init only creates a new store", dest.display()),
    )
}

fn no_key() -> Refusal {
    Refusal::new(
        RefusalCode::MissingArgument,
        "no GPG key: pass --gpg-key, --password to open the store with a password, or --no-gpg for a symmetric key you export yourself (git-crypt export-key)",
    )
}

fn failed(step: Step, why: &str) -> Refusal {
    Refusal::new(step.code(), format!("{} failed: {}", step.name(), why.trim()))
}

pub fn unwritten(path: &RelPath, why: &str) -> Refusal {
    cannot_be(path, "written", why)
}

pub(crate) fn cannot_be(path: &RelPath, what: &str, why: impl std::fmt::Display) -> Refusal {
    Refusal::new(RefusalCode::BadValue, format!("{path}: cannot be {what} ({why})"))
}

fn hooks_unverified(problems: &[String]) -> Refusal {
    Refusal::new(RefusalCode::GateFailed, format!("the hooks do not verify: {}", problems.join("; ")))
}

fn not_unlocked(state: &CryptState) -> Refusal {
    Refusal::new(
        RefusalCode::StoreLocked,
        format!("the new store is {} ({}), not unlocked", state.name(), state.detail()),
    )
}

fn encrypting_to(key: &str) -> String {
    format!("encrypting to {key}")
}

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

pub fn opened_by(dest: &Path, way: &OpenedBy) -> String {
    match way {
        OpenedBy::Gpg(key) => format!("The GPG key {key} opens this store: if you lose that key, you lose the store."),
        OpenedBy::Password => {
            "The password opens this store on any computer.\nNobody can set it again for who forgets \
                               it: keep it in a password manager, or on paper."
                .to_owned()
        }
        OpenedBy::KeyAlone => format!(
            "The key is in this store alone: without a copy of it, nobody can open the store on another computer. \
             Write it to a file:\n  git -C {} crypt export-key ~/{KEY_COPY}\nPut that file where you keep your \
             secrets, off this computer, then delete it here.",
            quote(dest)
        ),
    }
}

pub(crate) fn pinax_for(dest: &Path, bare: Option<&Path>) -> String {
    if bare == Some(dest) { "pinax".to_owned() } else { format!("PINAX_DIR={} pinax", quote(dest)) }
}

pub(crate) fn quote(path: &Path) -> String {
    let text = path.to_string_lossy();
    shlex::try_quote(&text).map_or_else(|_| text.to_string(), |q| q.into_owned())
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use pinax_encryption::state::{Cause, Locked, Ways};
    use pinax_kernel::store::MemoryStore;
    use pinax_kernel::store::StoreFiles;

    use super::*;
    use crate::ports::{Account, Before, Fetch, Known};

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
        fn before(&self) -> Before {
            Before { is_there: self.place == Place::Empty, missing_above: Vec::new() }
        }
        fn without_git(&self) -> Option<String> {
            None
        }
        fn create(&self, _place: Place) -> Result<(), String> {
            self.did("create");
            self.create.clone()
        }
        fn clone(&self, _url: &str, _from: &Path, _place: Place) -> Result<(), String> {
            unreachable!("init never clones")
        }
        fn fetch(&self, _: &str, _: &Path, _: Place, _: Box<dyn FnOnce() + Send>) -> Box<dyn Fetch> {
            unreachable!("nothing is fetched")
        }
        fn gpg_signing_key(&self) -> Option<String> {
            self.signing_key.map(str::to_owned)
        }
        fn who_commits(&self) -> Known {
            unreachable!("a terminal is not told who commits")
        }
        fn account(&self) -> Result<Account, String> {
            unreachable!("a terminal is not told who commits")
        }
        fn keep_who_commits(&self, _: &Known) -> Result<(), String> {
            unreachable!("a terminal is not told who commits")
        }
        fn remove(&self, before: &Before) {
            self.did(format!("remove existed={}", before.is_there));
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

    fn run(ground: &Ground, key: Key<'_>, failing: &str, store: &MemoryStore) -> (Result<OpenedBy, Refusal>, String) {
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
                    true => Err(NotAdded::Refused("gpg: error\n".to_owned())),
                    false => Ok(()),
                }
            },
            choose_password: &|_| {
                step("choose a password");
                Ok("nine herons".to_owned())
            },
            keep_password: &|password| {
                ground.did(format!("keep {password}"));
                Ok(())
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
                true => CryptState::Locked(Locked { cause: Cause::NoKey(Ways::default()), hooks: true }),
                false => CryptState::Unlocked,
            },
        };
        let mut notes = Vec::new();
        let made = make(Path::new("/s"), key, ground, store, &[&Empty("config"), &Empty("verbs")], &owners, &mut notes);
        (made, String::from_utf8(notes).expect("UTF-8 notes"))
    }

    #[test]
    fn init_runs_each_step_in_order_and_leaves_the_store_stamped() {
        let ground = Ground::free();
        let store = MemoryStore::new();
        let (made, notes) = run(&ground, Key::Given("ABCD"), "", &store);
        assert_eq!(made, Ok(OpenedBy::Gpg("ABCD".to_owned())));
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
        assert_eq!(store.read_raw(&STAMP).expect("the stamp"), b"24\n");
        assert!(store.read_raw(&RelPath::from_static("AGENTS.md")).is_ok());
    }

    #[test]
    fn without_a_key_git_crypt_is_not_asked_to_encrypt_to_one() {
        let ground = Ground::free();
        let (made, notes) = run(&ground, Key::None, "", &MemoryStore::new());
        assert_eq!(made, Ok(OpenedBy::KeyAlone));
        assert_eq!(notes, "");
        assert!(!ground.done().iter().any(|d| d.starts_with("add-gpg-user")));
    }

    #[test]
    fn the_signing_key_is_the_key_when_none_is_given_and_none_refuses_after_undoing_the_repository() {
        let ground = Ground { signing_key: Some("SIGN"), ..Ground::free() };
        assert_eq!(run(&ground, Key::Signing, "", &MemoryStore::new()).0, Ok(OpenedBy::Gpg("SIGN".to_owned())));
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
        assert!(line.starts_with("initialised /s/my store (branch main, v24, encrypted, hooks installed);"));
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
