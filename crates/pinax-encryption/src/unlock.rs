use std::collections::BTreeMap;
use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{CRYPT_HEADER, Revisions, StoreFiles, StoreWriter, is_ciphertext};

use crate::filters::{quoted, set_filter};
use crate::fixed::{PASSWORD_FILE, is_plaintext_path};
use crate::keys::{NotByGpg, is_key, key_path, key_that_opens, recipient_key, sample};
use crate::password::StorePassword;
use crate::ports::{Entry, GitCrypt, Held, KeyHere, Keyring, LetGo, NotCheckedOut, NotOpened, RepoProbe};
use crate::state::{CryptState, UNLOCK_COMMAND, Ways, crypt_state};

pub const UNLOCK_WAIT: Duration = Duration::from_secs(120);

const TAKEN_ELSEWHERE: &str =
    "Another command on this computer is opening it, or waits for what opens it. Let that one end, or stop it.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    UsingKeyOf(PathBuf),
    Replacing(PathBuf),
    Decrypted(RelPath),
    NoGpgKey(String),
    NotThePassword,
}

impl Said {
    pub fn on_stderr(&self) -> bool {
        matches!(self, Said::Replacing(_) | Said::NoGpgKey(_) | Said::NotThePassword)
    }
}

impl fmt::Display for Said {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Said::UsingKeyOf(main) => write!(f, "using the key of {}", main.display()),
            Said::Replacing(key) => write!(f, "replacing {}: it does not decrypt this store", key.display()),
            Said::Decrypted(path) => write!(f, "decrypted {path}"),
            Said::NoGpgKey(why) => f.write_str(why),
            Said::NotThePassword => f.write_str("That is not the store's password."),
        }
    }
}

pub struct Unlock<'a> {
    pub store: &'a Path,
    pub repo: &'a dyn RepoProbe,
    pub revisions: &'a dyn Revisions,
    pub files: &'a dyn StoreFiles,
    pub writer: &'a dyn StoreWriter,
    pub gitcrypt: &'a dyn GitCrypt,
    pub keyring: &'a dyn Keyring,
    pub password: StorePassword<'a>,
}

pub enum KeyFrom<'k> {
    Elsewhere,
    File(&'k Path),
    Given(Vec<u8>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpensHere {
    pub password: bool,
    pub gpg: Option<KeyHere>,
    pub key_file: bool,
}

pub enum Opener<'k> {
    Password(&'k str),
    Gpg,
    KeyFile(Vec<u8>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotOpenedHere {
    Wrong,
    NotByItsGpgKey(Refusal),
    Refused(Refusal),
    Halted(Stopped),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stopped {
    pub why: Refusal,
    pub naming_no_page: String,
}

enum Broke {
    NotItsKey(Refusal),
    Before(Refusal),
    Midway(Stopped),
}

impl Broke {
    fn why(self) -> Refusal {
        match self {
            Broke::NotItsKey(why) | Broke::Before(why) | Broke::Midway(Stopped { why, .. }) => why,
        }
    }
}

pub struct InProgress(LetGo);

impl InProgress {
    pub fn say(&self, notes: &mut dyn Write) {
        note(notes, "another command is unlocking the store: waiting for it to finish");
    }

    pub fn wait(self) -> Result<(), Refusal> {
        (self.0)(UNLOCK_WAIT).map_err(|_| {
            Refusal::new(
                RefusalCode::UnlockInProgress,
                format!(
                    "another command is still unlocking this store (waited {} s): let it finish, then run this again",
                    UNLOCK_WAIT.as_secs()
                ),
            )
        })
    }
}

fn locked(message: String) -> Refusal {
    Refusal::new(RefusalCode::StoreLocked, message)
}

fn key_unavailable(message: String) -> Refusal {
    Refusal::new(RefusalCode::KeyUnavailable, message)
}

const NOT_TOLD: &str =
    "what git says of it can name a page. Run pinax encrypt --unlock in a terminal. It goes on from here, and says it.";

impl Stopped {
    fn naming_none(why: Refusal) -> Stopped {
        Stopped { naming_no_page: why.message().to_owned(), why }
    }

    // D-076
    fn by_git(what: &str, NotCheckedOut { says, reason }: NotCheckedOut) -> Stopped {
        let reason = reason.unwrap_or_else(|| NOT_TOLD.to_owned());
        Stopped { why: locked(format!("{what}: {says}")), naming_no_page: format!("{what}: {reason}") }
    }
}

fn note(notes: &mut dyn Write, text: &str) {
    let _ = writeln!(notes, "pinax: {text}");
}

impl Unlock<'_> {
    pub fn state(&self) -> CryptState {
        crypt_state(self.store, self.repo, self.revisions, self.files)
    }

    pub fn take_turn(&self, notes: &mut dyn Write) -> Result<Held, Refusal> {
        let mut waiting = || note(notes, "another command is unlocking the store: waiting for it");
        self.turn_within(UNLOCK_WAIT, &mut waiting).ok_or_else(|| {
            Refusal::new(
                RefusalCode::UnlockInProgress,
                format!(
                    "another command is asking for this store's PIN or password (waited {} s): answer or cancel it, then \
                     run `{UNLOCK_COMMAND}`",
                    UNLOCK_WAIT.as_secs()
                ),
            )
        })
    }

    fn turn_within(&self, wait: Duration, waiting: &mut dyn FnMut()) -> Option<Held> {
        match self.repo.lock_dir() {
            Some(dir) => self.gitcrypt.lock(&dir, wait, waiting).ok(),
            None => Some(Held::new(false, None)),
        }
    }

    pub fn in_progress(&self) -> Option<InProgress> {
        let let_go = self.gitcrypt.held_elsewhere(&self.repo.lock_dir()?)?;
        (!self.state().needs_key()).then_some(InProgress(let_go))
    }

    // D-103
    pub fn opens_here(&self) -> Option<OpensHere> {
        if !self.state().needs_key() {
            return None;
        }
        let Ways { gpg: has_gpg, password } = Ways::of(self.repo, self.files);
        let gpg = key_that_opens(self.repo, self.keyring);
        let key_file = !password || !self.repo.began_with(&PASSWORD_FILE);
        let is_here = password || gpg.is_some() || !has_gpg;
        is_here.then_some(OpensHere { password, gpg, key_file })
    }

    // D-103
    pub fn open_with(
        &self,
        with: Opener<'_>,
        install_hooks: &mut dyn FnMut() -> Result<(), Refusal>,
    ) -> Result<(), NotOpenedHere> {
        let _held = self
            .turn_within(Duration::ZERO, &mut || {})
            .ok_or_else(|| NotOpenedHere::Refused(Refusal::new(RefusalCode::UnlockInProgress, TAKEN_ELSEWHERE)))?;
        let (is_a_file, is_gpg) = (matches!(with, Opener::KeyFile(_)), matches!(with, Opener::Gpg));
        let key = match with {
            Opener::KeyFile(key) => key,
            Opener::Gpg => {
                recipient_key(self.repo, self.files, self.keyring).map_err(|NotByGpg { why, is_the_key }| {
                    if is_the_key { NotOpenedHere::NotByItsGpgKey(why) } else { NotOpenedHere::Refused(why) }
                })?
            }
            Opener::Password(typed) => self.password.opened_with(typed).map_err(|why| match why {
                NotOpened::WrongPassword => NotOpenedHere::Wrong,
                NotOpened::Failed(why) => {
                    NotOpenedHere::Refused(key_unavailable(format!("{PASSWORD_FILE} cannot be opened ({why})")))
                }
            })?,
        };
        self.unlocks(KeyFrom::Given(key), install_hooks, &mut |_| {}).map_err(|broke| match broke {
            Broke::NotItsKey(_) if is_a_file => NotOpenedHere::Wrong,
            Broke::NotItsKey(why) if is_gpg => NotOpenedHere::NotByItsGpgKey(why),
            Broke::NotItsKey(why) | Broke::Before(why) => NotOpenedHere::Refused(why),
            Broke::Midway(stopped) => NotOpenedHere::Halted(stopped),
        })
    }

    pub fn run(
        &self,
        from: KeyFrom<'_>,
        install_hooks: &mut dyn FnMut() -> Result<(), Refusal>,
        said: &mut dyn FnMut(Said),
    ) -> Result<(), Refusal> {
        self.unlocks(from, install_hooks, said).map_err(Broke::why)
    }

    fn unlocks(
        &self,
        from: KeyFrom<'_>,
        install_hooks: &mut dyn FnMut() -> Result<(), Refusal>,
        said: &mut dyn FnMut(Said),
    ) -> Result<(), Broke> {
        let (program, key, data) = self.what_it_needs(from, said).map_err(Broke::Before)?;
        install_hooks().map_err(Broke::Before)?;
        self.install(&key, data, said)?;
        self.decrypts(&program, said).map_err(Broke::Midway)
    }

    fn what_it_needs(
        &self,
        from: KeyFrom<'_>,
        said: &mut dyn FnMut(Said),
    ) -> Result<(PathBuf, PathBuf, Option<Vec<u8>>), Refusal> {
        match self.state() {
            CryptState::Plain => {
                return Err(Refusal::new(RefusalCode::StorePlain, "this store is not encrypted: nothing to unlock"));
            }
            CryptState::Off => {
                return Err(Refusal::new(
                    RefusalCode::NotARepository,
                    format!("{} is not a git repository", self.store.display()),
                ));
            }
            CryptState::Locked(_) | CryptState::Unlocked => {}
        }
        let program = self.gitcrypt.program().map_err(locked)?;
        let git_dir = self.repo.git_dir().ok_or_else(|| locked("git cannot say where the repository is".into()))?;
        let key = key_path(&git_dir);
        let data = match from {
            KeyFrom::Given(key) => Some(key),
            KeyFrom::File(file) => Some(self.gitcrypt.read_key(file).map_err(|why| {
                Refusal::new(RefusalCode::BadValue, format!("{}: cannot be read ({why})", file.display()))
            })?),
            KeyFrom::Elsewhere if self.gitcrypt.has_key(&key) => None,
            KeyFrom::Elsewhere => Some(self.key_from_elsewhere(&key, said)?),
        };
        Ok((program, key, data))
    }

    fn decrypts(&self, program: &Path, said: &mut dyn FnMut(Said)) -> Result<(), Stopped> {
        set_filter(self.repo, program).map_err(Stopped::naming_none)?;
        if self.repo.has_head() && self.repo.tracked_files().is_empty() {
            self.repo.check_out_head().map_err(|not| Stopped::by_git("checkout failed", not))?;
        }
        self.resmudge(said)?;
        match self.state() {
            CryptState::Unlocked => Ok(()),
            state => Err(Stopped::naming_none(locked(format!("still {}: {}", state.name(), state.detail())))),
        }
    }

    fn key_from_elsewhere(&self, key: &Path, said: &mut dyn FnMut(Said)) -> Result<Vec<u8>, Refusal> {
        if let Some(common) = self.repo.common_dir() {
            let main = key_path(&common);
            if main != key && self.gitcrypt.has_key(&main) {
                let data = self
                    .gitcrypt
                    .read_key(&main)
                    .map_err(|why| key_unavailable(format!("{}: cannot be read ({why})", main.display())))?;
                said(Said::UsingKeyOf(common.parent().unwrap_or(&common).to_path_buf()));
                return Ok(data);
            }
        }
        let ways = Ways::of(self.repo, self.files);
        if ways.password && !ways.gpg {
            return self.password.key(None, said);
        }
        match recipient_key(self.repo, self.files, self.keyring) {
            Err(not) if ways.password => self.password.key(Some(&not.why), said),
            key => key.map_err(|not| not.why),
        }
    }

    // D-042
    fn install(&self, key: &Path, data: Option<Vec<u8>>, said: &mut dyn FnMut(Said)) -> Result<(), Broke> {
        let sample = sample(self.repo);
        let opens = |key: &Path, sample: &[u8]| {
            self.gitcrypt.smudge(sample, Some(key)).is_ok_and(|plain| !is_ciphertext(&plain))
        };
        let shown = key.display();
        let Some(data) = data else {
            if let Some(sample) = &sample
                && !opens(key, sample)
            {
                return Err(Broke::Before(key_unavailable(format!(
                    "{shown} holds a key that does not decrypt this store — remove it (`rm {}`) and run \
                     `{UNLOCK_COMMAND}` again",
                    quoted(key)
                ))));
            }
            return Ok(());
        };
        if !is_key(&data) {
            return Err(Broke::NotItsKey(key_unavailable("that is not a git-crypt key file".into())));
        }
        let dir = key.parent().unwrap_or(key);
        let staged = self
            .gitcrypt
            .stage_key(dir, &data)
            .map_err(|why| Broke::Before(locked(format!("cannot write the key in {}: {why}", dir.display()))))?;
        if let Some(sample) = &sample
            && !opens(staged.path(), sample)
        {
            return Err(Broke::NotItsKey(key_unavailable(
                "that key does not decrypt this store (it belongs to another store, or the file is damaged) — \
                 nothing was installed; the checkout stays locked"
                    .into(),
            )));
        }
        if self.gitcrypt.has_key(key) && self.gitcrypt.read_key(key).ok().as_deref() != Some(data.as_slice()) {
            match &sample {
                None => {
                    return Err(Broke::Before(key_unavailable(format!(
                        "{shown} holds a different key, and this store has no encrypted file to tell which one is \
                         right — remove it (`rm {}`) if it is the wrong one, then run `{UNLOCK_COMMAND}` again",
                        quoted(key)
                    ))));
                }
                Some(sample) if opens(key, sample) => {
                    return Err(Broke::NotItsKey(key_unavailable(format!(
                        "{shown} already holds this store's key, and the key given is another one — run \
                         `{UNLOCK_COMMAND}` without --key-file"
                    ))));
                }
                Some(_) => said(Said::Replacing(key.to_path_buf())),
            }
        }
        staged.install(key).map_err(|why| Broke::Before(locked(format!("cannot install the key at {shown}: {why}"))))
    }

    // D-042
    fn resmudge(&self, said: &mut dyn FnMut(Said)) -> Result<(), Stopped> {
        let index: BTreeMap<RelPath, Entry> =
            self.repo.blobs_in_index().into_iter().map(|e| (e.path.clone(), e)).collect();
        let mut same = self.stale_plaintext(&index);
        let ciphertext: Vec<RelPath> = self
            .repo
            .tracked_files()
            .into_iter()
            .filter(|p| !is_plaintext_path(p))
            .filter(|p| self.files.read_prefix(p, CRYPT_HEADER.len()).is_ok_and(|bytes| is_ciphertext(&bytes)))
            .collect();
        let ids = self.repo.hash_files(&ciphertext, false).unwrap_or_default();
        let mut stopped = Ok(());
        for (i, path) in ciphertext.iter().enumerate() {
            let Ok(bytes) = self.files.read_raw_anew(path) else { continue };
            let plain = match self.gitcrypt.smudge(&bytes, None) {
                Ok(plain) if !is_ciphertext(&plain) => plain,
                Ok(_) => {
                    stopped = Err(self.undecryptable(path, "still ciphertext"));
                    break;
                }
                Err(why) => {
                    stopped = Err(self.undecryptable(path, &why));
                    break;
                }
            };
            if let Err(why) = self.writer.replace(path, &plain) {
                stopped = Err(self.undecryptable(path, &format!("not written: {why}")));
                break;
            }
            said(Said::Decrypted(path.clone()));
            if ids.get(i).is_some_and(|id| index.get(path).is_some_and(|e| e.id == *id)) {
                same.push(path.clone());
            }
        }
        match (stopped, self.refresh(&same)) {
            (Ok(()), Ok(())) => Ok(()),
            (Ok(()), Err(also)) => Err(also),
            (Err(stopped), Ok(())) => Err(stopped),
            (Err(Stopped { why, naming_no_page }), Err(also)) => Err(Stopped {
                why: Refusal::new(why.code(), format!("{}\npinax: also: {}", why.message(), also.why.message())),
                naming_no_page: format!("{naming_no_page}; also: {}", also.naming_no_page),
            }),
        }
    }

    fn stale_plaintext(&self, index: &BTreeMap<RelPath, Entry>) -> Vec<RelPath> {
        let plain: Vec<RelPath> = self
            .repo
            .stat_dirty()
            .into_iter()
            .filter(|p| !is_plaintext_path(p) && index.contains_key(p))
            .filter(|p| self.files.read_prefix(p, CRYPT_HEADER.len()).is_ok_and(|bytes| !is_ciphertext(&bytes)))
            .collect();
        if plain.is_empty() {
            return plain;
        }
        let ids = self.repo.hash_files(&plain, true).unwrap_or_default();
        plain.into_iter().zip(ids).filter(|(p, id)| index.get(p).is_some_and(|e| e.id == *id)).map(|(p, _)| p).collect()
    }

    fn refresh(&self, paths: &[RelPath]) -> Result<(), Stopped> {
        if paths.is_empty() {
            return Ok(());
        }
        self.repo
            .check_out_from_index(paths)
            .map_err(|not| Stopped::by_git("the files are decrypted, but git's index could not be refreshed", not))
    }

    fn undecryptable(&self, path: &RelPath, why: &str) -> Stopped {
        let naming_no_page = format!("a page could not be decrypted ({why})");
        let why = locked(format!(
            "{path}: could not be decrypted ({why}) — nothing else was changed after the files already listed; \
             restore it (`git -C {} checkout -- {}` drops its change) and run `{UNLOCK_COMMAND}` again",
            quoted(self.store),
            quoted(Path::new(path.as_str()))
        ));
        Stopped { why, naming_no_page }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_an_unlock_says() {
        let path = RelPath::new("projects/p.md").expect("a path");
        assert_eq!(Said::Decrypted(path).to_string(), "decrypted projects/p.md");
        assert_eq!(Said::UsingKeyOf("/s".into()).to_string(), "using the key of /s");
        let replacing = Said::Replacing("/s/.git/git-crypt/keys/default".into());
        assert_eq!(replacing.to_string(), "replacing /s/.git/git-crypt/keys/default: it does not decrypt this store");
        assert!(replacing.on_stderr());
        assert!(!Said::UsingKeyOf("/s".into()).on_stderr());
    }

    #[test]
    fn what_git_says_is_told_with_no_page_by_its_reason_alone() {
        let git = |reason: Option<&str>| {
            let says = "fatal: cannot create directory at 'tasks/open': Permission denied".to_owned();
            Stopped::by_git("checkout failed", NotCheckedOut { says, reason: reason.map(str::to_owned) })
        };
        let known = git(Some("Permission denied"));
        assert!(known.why.message().contains("tasks/open"));
        assert_eq!(known.naming_no_page, "checkout failed: Permission denied");
        assert_eq!(git(None).naming_no_page, format!("checkout failed: {NOT_TOLD}"));
    }

    #[test]
    fn a_path_is_quoted_as_a_shell_reads_it() {
        assert_eq!(quoted(Path::new("/tmp/a-b/store")), "/tmp/a-b/store");
        assert_eq!(quoted(Path::new("/tmp/my store")), "'/tmp/my store'");
    }
}
