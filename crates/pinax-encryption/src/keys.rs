//! git-crypt's keys (brain.py's `_key_file`, `_key_sample`, `_KEY_MAGIC`, `_recipient_key` and
//! `_encrypt_verify_key`): where a checkout keeps its own key, what a key file starts with, which of the store's
//! blobs a key is tried on before it is installed, and the store's GPG recipients: each a file of the store's key
//! encrypted to one GPG key, which gpg decrypts for an unlock and `pinax encrypt --verify-key` compares with the
//! checkout's key.

use std::fmt;
use std::path::{Path, PathBuf};

use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{StoreFiles, is_ciphertext};

use crate::fixed::is_plaintext_path;
use crate::ports::{Entry, GitCrypt, Keyring, ObjectId, RepoProbe};

/// What every git-crypt key file starts with.
pub const KEY_MAGIC: &[u8] = b"\0GITCRYPTKEY";

/// The directory of the store's GPG recipients: one file per key the store's key is encrypted to.
pub const RECIPIENTS: &str = ".git-crypt/keys/default/0/";

/// How many of the store's encrypted blobs a key may be tried on, at most.
const SAMPLED: usize = 64;

/// Where the checkout whose git directory is `git_dir` keeps git-crypt's key.
pub fn key_path(git_dir: &Path) -> PathBuf {
    git_dir.join("git-crypt").join("keys").join("default")
}

/// Whether `data` is a git-crypt key file.
pub fn is_key(data: &[u8]) -> bool {
    data.starts_with(KEY_MAGIC)
}

/// One ciphertext blob of the store, from HEAD's tree, else the index (the first of the files that are not
/// plaintext by rule, among the first 64), to try a key on before it is installed: none when there is none.
pub fn sample(repo: &dyn RepoProbe) -> Option<Vec<u8>> {
    let encrypted = |blobs: Vec<Entry>| -> Vec<ObjectId> {
        blobs.into_iter().filter(|e| !is_plaintext_path(&e.path)).map(|e| e.id).take(SAMPLED).collect()
    };
    let mut ids = encrypted(repo.blobs_at_head());
    if ids.is_empty() {
        ids = encrypted(repo.blobs_in_index());
    }
    ids.iter().filter_map(|id| repo.blob(id)).find(|bytes| is_ciphertext(bytes))
}

/// The store's GPG recipients: the files git tracks directly under `RECIPIENTS` named `*.gpg`, sorted, each with its
/// file name.
fn recipients(repo: &dyn RepoProbe) -> Vec<(RelPath, String)> {
    let mut found: Vec<(RelPath, String)> = repo
        .tracked_files()
        .into_iter()
        .filter_map(|p| {
            let name = p.as_str().strip_prefix(RECIPIENTS)?;
            (!name.contains('/') && name.ends_with(".gpg")).then(|| name.to_owned()).map(|name| (p, name))
        })
        .collect();
    found.sort_by(|a, b| a.1.cmp(&b.1));
    found
}

fn key_unavailable(message: String) -> Refusal {
    Refusal::new(RefusalCode::KeyUnavailable, message)
}

/// The most a recipient file may hold: a git-crypt key encrypted to one GPG key is a few hundred bytes.
const RECIPIENT_MAX: usize = 64 * 1024;

/// The recipient file at `path` decrypted by gpg; why not. It is read as a regular file of at most `RECIPIENT_MAX`
/// bytes: a link to a device or a FIFO, or a file past the bound, never reaches gpg.
fn decrypt(files: &dyn StoreFiles, keyring: &dyn Keyring, path: &RelPath, batch: bool) -> Result<Vec<u8>, String> {
    let bytes = files.read_prefix(path, RECIPIENT_MAX + 1).map_err(|e| format!("cannot be read ({e})"))?;
    if bytes.len() > RECIPIENT_MAX {
        return Err(format!("larger than {} KiB: no recipient file", RECIPIENT_MAX / 1024));
    }
    keyring.decrypt(&bytes, batch)
}

/// The store's key, decrypted by gpg from the first of its recipient files that a key of the person's opens (a PIN
/// asked by their pinentry); the refusal when there is none, or none opens.
pub fn recipient_key(repo: &dyn RepoProbe, files: &dyn StoreFiles, keyring: &dyn Keyring) -> Result<Vec<u8>, Refusal> {
    let recipients = recipients(repo);
    if recipients.is_empty() {
        return Err(key_unavailable(format!(
            "no GPG recipient in this store ({RECIPIENTS} is empty): unlock with --key-file"
        )));
    }
    let mut last = String::new();
    for (path, name) in &recipients {
        match decrypt(files, keyring, path, true) {
            Ok(key) => return Ok(key),
            Err(why) => last = format!("{name}: {why}"),
        }
    }
    Err(key_unavailable(format!(
        "gpg could not decrypt the store key with any key here ({last}) — is your GPG key available?"
    )))
}

/// A recipient file that gives this checkout's key, which `--verify-key` names on stdout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verified(pub String);

impl fmt::Display for Verified {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: decrypts to this checkout's key", self.0)
    }
}

/// `pinax encrypt --verify-key`: each recipient file of the store, in order, decrypted by gpg and compared with the
/// key the checkout holds, each that gives it `said`; the refusal at the first that does not, or when there is no
/// recipient or no key here to compare with.
pub fn verify_key(
    repo: &dyn RepoProbe,
    files: &dyn StoreFiles,
    gitcrypt: &dyn GitCrypt,
    keyring: &dyn Keyring,
    said: &mut dyn FnMut(Verified),
) -> Result<(), Refusal> {
    let recipients = recipients(repo);
    if recipients.is_empty() {
        return Err(key_unavailable(format!(
            "no GPG recipient in this store ({RECIPIENTS} is empty) — it was made with --no-gpg"
        )));
    }
    let local = repo.git_dir().map(|dir| key_path(&dir)).filter(|key| gitcrypt.has_key(key));
    let want = local.and_then(|key| gitcrypt.read_key(&key).ok()).ok_or_else(|| {
        key_unavailable("no local key to compare with: run `pinax encrypt --unlock` first".to_owned())
    })?;
    for (path, name) in recipients {
        let key = decrypt(files, keyring, &path, false)
            .map_err(|why| key_unavailable(format!("{name}: gpg could not decrypt it: {why}")))?;
        if key != want {
            return Err(key_unavailable(format!("{name}: decrypts to a different key than this checkout's")));
        }
        said(Verified(name));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use pinax_kernel::relpath::RelPath;

    use super::*;
    use crate::ports::{Checkout, MemoryKeyring, MemoryRepo};

    #[test]
    fn a_key_file_starts_with_the_magic() {
        assert!(is_key(b"\0GITCRYPTKEY\0\0\0\x02rest"));
        assert!(!is_key(b"not a key"));
        assert_eq!(key_path(Path::new("/s/.git")), Path::new("/s/.git/git-crypt/keys/default"));
    }

    #[test]
    fn recipients_are_the_gpg_files_directly_under_their_directory_in_order() {
        let mut repo = MemoryRepo::new(Checkout::Repository { has_key: false });
        for path in [
            ".git-crypt/keys/default/0/BBBB.gpg",
            ".git-crypt/keys/default/0/AAAA.gpg",
            ".git-crypt/keys/default/0/notes.txt",
            ".git-crypt/keys/default/0/sub/CCCC.gpg",
            ".git-crypt/.gitattributes",
            "projects/p.md",
        ] {
            repo = repo.tracking(RelPath::new(path).expect("a path"));
        }
        let names: Vec<String> = recipients(&repo).into_iter().map(|(_, name)| name).collect();
        assert_eq!(names, ["AAAA.gpg", "BBBB.gpg"]);
    }

    #[test]
    fn a_recipient_file_past_the_bound_never_reaches_gpg() {
        let path = RelPath::new(".git-crypt/keys/default/0/AAAA.gpg").expect("a path");
        let repo = MemoryRepo::new(Checkout::Repository { has_key: false }).tracking(path.clone());
        let big = vec![b'x'; RECIPIENT_MAX + 1];
        let keyring = MemoryKeyring { opens: [(big.clone(), b"\0GITCRYPTKEY".to_vec())].into() };
        let files = pinax_kernel::store::MemoryStore::new().with(path, big);
        let refused = recipient_key(&repo, &files, &keyring).expect_err("refused");
        assert_eq!(
            refused.to_string(),
            "gpg could not decrypt the store key with any key here (AAAA.gpg: larger than 64 KiB: no recipient file) \
             — is your GPG key available?"
        );
    }

    #[test]
    fn a_store_with_no_recipient_has_no_key_for_gpg_to_give() {
        let repo = MemoryRepo::new(Checkout::Repository { has_key: false });
        let refused = recipient_key(&repo, &pinax_kernel::store::MemoryStore::new(), &MemoryKeyring::default())
            .expect_err("refused");
        assert_eq!(refused.code(), RefusalCode::KeyUnavailable);
        assert_eq!(
            refused.to_string(),
            "no GPG recipient in this store (.git-crypt/keys/default/0/ is empty): unlock with --key-file"
        );
    }
}
