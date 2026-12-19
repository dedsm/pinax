//! `pinax encrypt --unlock [--key-file F]` (brain.py's `_encrypt_unlock`, `_resmudge`, `_set_filter`, `_key_opens`,
//! `_unlock_lock` and `_await_unlock_in_progress`): the key installed, from the file given, the one already here or
//! a linked worktree's main checkout, after it was tried on one of the store's encrypted blobs (a key that decrypts
//! nothing is never installed); the filter pointed at git-crypt by its absolute path and required; a linked worktree
//! made without a checkout checked out; every working file still ciphertext decrypted from its own bytes (not
//! `git-crypt unlock`, which refuses a tree with changes and checks files out from HEAD, replacing a working file
//! whose ciphertext is not HEAD's), and git's index refreshed so the decrypted files are unchanged to git. GPG's
//! recipient key is the gpg adapter's (ST23).
//!
//! Two commands never unlock one checkout at once: each takes the unlock lock first, waiting at most `UNLOCK_WAIT`
//! for another's (most likely a PIN prompt nobody answers past it). Every other command waits the same while an
//! unlock past its PIN step is still decrypting, rather than read ciphertext.

use std::collections::BTreeMap;
use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{CRYPT_HEADER, Revisions, StoreFiles, StoreWriter, is_ciphertext};

use crate::fixed::is_plaintext_path;
use crate::keys::{RECIPIENTS, has_recipients, is_key, key_path, sample};
use crate::ports::{Entry, GitCrypt, Held, RepoProbe};
use crate::state::{CryptState, FILTER_KEYS, REQUIRED_KEY, UNLOCK_COMMAND, crypt_state};

/// How long a command waits on another command's unlock (its PIN prompt, or the decryption after it) before it
/// refuses.
pub const UNLOCK_WAIT: Duration = Duration::from_secs(120);

/// What an unlock says as it goes: on stdout but a key replaced, which is on stderr.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// A linked worktree took its main checkout's key (the main checkout's path).
    UsingKeyOf(PathBuf),
    /// The key here did not decrypt the store, and the one given replaces it.
    Replacing(PathBuf),
    /// A working file was decrypted.
    Decrypted(RelPath),
}

impl Said {
    /// Whether it goes to stderr.
    pub fn on_stderr(&self) -> bool {
        matches!(self, Said::Replacing(_))
    }
}

impl fmt::Display for Said {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Said::UsingKeyOf(main) => write!(f, "using the key of {}", main.display()),
            Said::Replacing(key) => write!(f, "replacing {}: it does not decrypt this store", key.display()),
            Said::Decrypted(path) => write!(f, "decrypted {path}"),
        }
    }
}

/// An unlock of the store at `store`, through its repository, its files and git-crypt.
pub struct Unlock<'a> {
    pub store: &'a Path,
    pub repo: &'a dyn RepoProbe,
    pub revisions: &'a dyn Revisions,
    pub files: &'a dyn StoreFiles,
    /// The working files' writer, which replaces each decrypted file (D-006: never through a link out of the store).
    pub writer: &'a dyn StoreWriter,
    pub gitcrypt: &'a dyn GitCrypt,
}

/// A path as a shell reads it (Python's `shlex.quote`), for a remedy to copy.
fn quoted(path: &Path) -> String {
    let text = path.to_string_lossy();
    shlex::try_quote(&text).map_or_else(|_| text.to_string(), |q| q.into_owned())
}

fn locked(message: String) -> Refusal {
    Refusal::new(RefusalCode::StoreLocked, message)
}

fn key_unavailable(message: String) -> Refusal {
    Refusal::new(RefusalCode::KeyUnavailable, message)
}

/// A note on stderr: one that cannot be written changes nothing about the run.
fn note(notes: &mut dyn Write, text: &str) {
    let _ = writeln!(notes, "pinax: {text}");
}

impl Unlock<'_> {
    /// The store's crypt state, its hooks not judged.
    pub fn state(&self) -> CryptState {
        crypt_state(self.store, self.repo, self.revisions, self.files)
    }

    /// The unlock lock, for this command's unlock: taken at once, or after another command's (said on `notes`);
    /// refused when that one holds it past `UNLOCK_WAIT`.
    pub fn take_turn(&self, notes: &mut dyn Write) -> Result<Held, Refusal> {
        let Some(dir) = self.repo.lock_dir() else {
            return Ok(Held::new(false, None));
        };
        let mut waiting = || note(notes, "another command is unlocking the store: waiting for it");
        self.gitcrypt.lock(&dir, UNLOCK_WAIT, &mut waiting).map_err(|_| {
            Refusal::new(
                RefusalCode::UnlockInProgress,
                format!(
                    "another command's PIN prompt for this store is open (waited {} s): answer or cancel it, then run \
                     `{UNLOCK_COMMAND}`",
                    UNLOCK_WAIT.as_secs()
                ),
            )
        })
    }

    /// Before a command reads the store: waits for another command's unlock that is past its PIN step (the key in,
    /// so the state may say unlocked while files are still being decrypted), said on `notes`, at most `UNLOCK_WAIT`.
    /// While that unlock is still asking for the key (locked for want of it), nothing waits here. Free when nobody
    /// holds the lock; the state is read only when someone does.
    pub fn await_in_progress(&self, notes: &mut dyn Write) -> Result<(), Refusal> {
        let Some(dir) = self.repo.lock_dir() else {
            return Ok(());
        };
        let mut asking = || self.state().needs_key();
        let mut waiting = || note(notes, "another command is unlocking the store: waiting for it to finish");
        self.gitcrypt.await_free(&dir, UNLOCK_WAIT, &mut asking, &mut waiting).map_err(|_| {
            Refusal::new(
                RefusalCode::UnlockInProgress,
                format!(
                    "another command is still unlocking this store (waited {} s): let it finish, then run this again",
                    UNLOCK_WAIT.as_secs()
                ),
            )
        })
    }

    /// Unlocks the store (the caller holds the lock): `key_file`'s key, else the one here, else the main
    /// checkout's; `install_hooks` installs the commit gate's hooks once git-crypt is found; each step `said`. The
    /// refusal that stops it, with what it left as it was.
    pub fn run(
        &self,
        key_file: Option<&Path>,
        install_hooks: &mut dyn FnMut() -> Result<(), Refusal>,
        said: &mut dyn FnMut(Said),
    ) -> Result<(), Refusal> {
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
        install_hooks()?;
        let git_dir = self.repo.git_dir().ok_or_else(|| locked("git cannot say where the repository is".into()))?;
        let key = key_path(&git_dir);
        let data = match key_file {
            Some(file) => Some(self.gitcrypt.read_key(file).map_err(|why| {
                Refusal::new(RefusalCode::BadValue, format!("{}: cannot be read ({why})", file.display()))
            })?),
            None if self.gitcrypt.has_key(&key) => None,
            None => Some(self.main_checkouts_key(&key, said)?),
        };
        self.install(&key, data, said)?;
        self.set_filter(&program)?;
        // A linked worktree made with --no-checkout has an empty index: check it out now that it can decrypt.
        if self.repo.has_head() && self.repo.tracked_files().is_empty() {
            self.repo.check_out_head().map_err(|why| locked(format!("checkout failed: {why}")))?;
        }
        self.resmudge(said)?;
        match self.state() {
            CryptState::Unlocked => Ok(()),
            state => Err(locked(format!("still {}: {}", state.name(), state.detail()))),
        }
    }

    /// A linked worktree's main checkout's key, when it has one and this checkout is not it; else the refusal that
    /// no key is to be had here.
    fn main_checkouts_key(&self, key: &Path, said: &mut dyn FnMut(Said)) -> Result<Vec<u8>, Refusal> {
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
        Err(key_unavailable(if has_recipients(self.repo) {
            format!(
                "this store's key is encrypted to its GPG recipients ({RECIPIENTS}), which this CLI cannot decrypt \
                 yet: unlock with --key-file"
            )
        } else {
            format!("no GPG recipient in this store ({RECIPIENTS} is empty): unlock with --key-file")
        }))
    }

    /// Installs `data` at `key` (none: the key already there stays), each key first tried on one of the store's
    /// encrypted blobs, so a key that decrypts nothing never leaves the checkout "unlocked".
    fn install(&self, key: &Path, data: Option<Vec<u8>>, said: &mut dyn FnMut(Said)) -> Result<(), Refusal> {
        let sample = sample(self.repo);
        let opens = |key: &Path, sample: &[u8]| {
            self.gitcrypt.smudge(sample, Some(key)).is_ok_and(|plain| !is_ciphertext(&plain))
        };
        let shown = key.display();
        let Some(data) = data else {
            if let Some(sample) = &sample
                && !opens(key, sample)
            {
                return Err(key_unavailable(format!(
                    "{shown} holds a key that does not decrypt this store — remove it (`rm {}`) and run \
                     `{UNLOCK_COMMAND}` again",
                    quoted(key)
                )));
            }
            return Ok(());
        };
        if !is_key(&data) {
            return Err(key_unavailable("that is not a git-crypt key file".into()));
        }
        let dir = key.parent().unwrap_or(key);
        let staged = self
            .gitcrypt
            .stage_key(dir, &data)
            .map_err(|why| locked(format!("cannot write the key in {}: {why}", dir.display())))?;
        if let Some(sample) = &sample
            && !opens(staged.path(), sample)
        {
            return Err(key_unavailable(
                "that key does not decrypt this store (it belongs to another store, or the file is damaged) — \
                 nothing was installed; the checkout stays locked"
                    .into(),
            ));
        }
        if self.gitcrypt.has_key(key) && self.gitcrypt.read_key(key).ok().as_deref() != Some(data.as_slice()) {
            match &sample {
                None => {
                    return Err(key_unavailable(format!(
                        "{shown} holds a different key, and this store has no encrypted file to tell which one is \
                         right — remove it (`rm {}`) if it is the wrong one, then run `{UNLOCK_COMMAND}` again",
                        quoted(key)
                    )));
                }
                Some(sample) if opens(key, sample) => {
                    return Err(key_unavailable(format!(
                        "{shown} already holds this store's key, and the key given is another one — run \
                         `{UNLOCK_COMMAND}` without --key-file"
                    )));
                }
                Some(_) => said(Said::Replacing(key.to_path_buf())),
            }
        }
        staged.install(key).map_err(|why| locked(format!("cannot install the key at {shown}: {why}")))
    }

    /// Points the filter and diff keys at git-crypt by absolute path (git-crypt writes the bare name, which a hook
    /// started elsewhere cannot find), and makes the filter required, so a missing key fails `git add` instead of
    /// staging plaintext.
    fn set_filter(&self, program: &Path) -> Result<(), Refusal> {
        let program = quoted(program);
        for (key, verb) in FILTER_KEYS {
            self.repo
                .set_config(key, &format!("{program} {verb}"))
                .map_err(|why| locked(format!("could not set {key}: {why}")))?;
        }
        self.repo.set_config(REQUIRED_KEY, "true").map_err(|why| locked(format!("could not set {REQUIRED_KEY}: {why}")))
    }

    /// Decrypts in place every tracked working file that still starts with the header, each from its own bytes, then
    /// re-adds to the index each one whose ciphertext was its index entry's blob: the clean filter is deterministic,
    /// so the entry keeps its id and only its stat data changes (git takes a size change as a change without reading
    /// the file, so a refresh would not do). A file whose ciphertext differed from the index stays a change. The
    /// re-add runs even when a file fails (the files already decrypted are re-added before the refusal), and it also
    /// takes the plaintext files an earlier, interrupted unlock decrypted, so running the unlock again heals the
    /// checkout.
    fn resmudge(&self, said: &mut dyn FnMut(Said)) -> Result<(), Refusal> {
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
            let Ok(bytes) = self.files.read_raw(path) else { continue };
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
        match (stopped, self.refresh(&same, &index)) {
            (Ok(()), Ok(())) => Ok(()),
            (Ok(()), Err(problem)) => Err(locked(problem)),
            (Err(refused), Ok(())) => Err(refused),
            (Err(refused), Err(problem)) => {
                Err(Refusal::new(refused.code(), format!("{}\npinax: also: {problem}", refused.message())))
            }
        }
    }

    /// Tracked working files that are plaintext but stat-dirty, whose clean id is still their index entry's: what an
    /// unlock that stopped midway decrypted without re-adding. Cheap when there are none: `diff-files` lists only
    /// stat-dirty entries.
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

    /// Re-adds `paths` (decrypted files whose clean id is their index entry's), so only their stat data changes; the
    /// refusal's text when git cannot. An entry whose id moved (which git-crypt's deterministic clean never gives) is
    /// put back rather than left a staged change.
    fn refresh(&self, paths: &[RelPath], index: &BTreeMap<RelPath, Entry>) -> Result<(), String> {
        if paths.is_empty() {
            return Ok(());
        }
        self.repo
            .re_add(paths)
            .map_err(|why| format!("the files are decrypted, but git's index could not be refreshed: {why}"))?;
        let after: BTreeMap<RelPath, Entry> =
            self.repo.blobs_in_index().into_iter().map(|e| (e.path.clone(), e)).collect();
        let moved: Vec<Entry> =
            paths.iter().filter(|p| after.get(*p) != index.get(*p)).filter_map(|p| index.get(p).cloned()).collect();
        let Some(first) = moved.first() else {
            return Ok(());
        };
        // The re-add may have staged what is not the committed ciphertext (plaintext, when the filter did not
        // apply): the refusal says whether the entries went back, and how to unstage them when they did not.
        match self.repo.restore_entries(&moved) {
            Ok(()) => Err(format!(
                "{}: re-encrypting the decrypted file did not give the committed blob back — the index entry was \
                 restored; report this",
                first.path
            )),
            Err(why) => Err(format!(
                "{}: re-encrypting the decrypted file did not give the committed blob back, and the index entry could \
                 not be restored ({why}) — it may hold the plaintext: unstage it before any commit (`git -C {} \
                 restore --staged -- {}`), and report this",
                first.path,
                quoted(self.store),
                quoted(Path::new(first.path.as_str()))
            )),
        }
    }

    /// The refusal of a working file that could not be decrypted, and how to get past it.
    fn undecryptable(&self, path: &RelPath, why: &str) -> Refusal {
        locked(format!(
            "{path}: could not be decrypted ({why}) — nothing else was changed after the files already listed; \
             restore it (`git -C {} checkout -- {}` drops its change) and run `{UNLOCK_COMMAND}` again",
            quoted(self.store),
            quoted(Path::new(path.as_str()))
        ))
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
    fn a_re_add_that_moved_an_entry_says_whether_it_went_back() {
        use pinax_kernel::store::{MemoryRevisions, MemoryStore};

        use crate::ports::{Checkout, FileMode, MemoryGitCrypt, MemoryRepo, ObjectId};
        let path = RelPath::new("projects/p.md").expect("a path");
        let id = ObjectId::parse(&"a".repeat(40)).expect("an id");
        let mode = FileMode::parse("100644").expect("a mode");
        let index = BTreeMap::from([(path.clone(), Entry { path: path.clone(), mode, id })]);
        let (files, revisions, gitcrypt) =
            (MemoryStore::new(), MemoryRevisions::without_head(), MemoryGitCrypt::default());
        // The memory repository's index is empty after the re-add: the entry moved.
        let refresh = |repo: &MemoryRepo| {
            let unlock = Unlock {
                store: Path::new("/s"),
                repo,
                revisions: &revisions,
                files: &files,
                writer: &files,
                gitcrypt: &gitcrypt,
            };
            unlock.refresh(std::slice::from_ref(&path), &index).expect_err("moved")
        };
        let repo = MemoryRepo::new(Checkout::Repository { has_key: true });
        assert_eq!(
            refresh(&repo),
            "projects/p.md: re-encrypting the decrypted file did not give the committed blob back — the index entry \
             was restored; report this"
        );
        let repo = repo.failing_restore("index.lock exists");
        assert_eq!(
            refresh(&repo),
            "projects/p.md: re-encrypting the decrypted file did not give the committed blob back, and the index \
             entry could not be restored (index.lock exists) — it may hold the plaintext: unstage it before any \
             commit (`git -C /s restore --staged -- projects/p.md`), and report this"
        );
    }

    #[test]
    fn a_path_is_quoted_as_a_shell_reads_it() {
        assert_eq!(quoted(Path::new("/tmp/a-b/store")), "/tmp/a-b/store");
        assert_eq!(quoted(Path::new("/tmp/my store")), "'/tmp/my store'");
    }
}
