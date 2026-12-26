use std::fmt;
use std::path::{Path, PathBuf};

use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{StoreFiles, is_ciphertext};

use crate::fixed::is_plaintext_path;
use crate::ports::{Entry, GitCrypt, GpgError, Keyring, ObjectId, RepoProbe};

pub const KEY_MAGIC: &[u8] = b"\0GITCRYPTKEY";

pub const RECIPIENTS: &str = ".git-crypt/keys/default/0/";

const SAMPLED: usize = 64;

pub fn key_path(git_dir: &Path) -> PathBuf {
    git_dir.join("git-crypt").join("keys").join("default")
}

pub fn give_key(repo: &dyn RepoProbe, gitcrypt: &dyn GitCrypt, to: &Path) -> Result<(), String> {
    let own = repo.git_dir().map(|dir| key_path(&dir)).filter(|key| gitcrypt.has_key(key));
    let key = own.ok_or("the store is not unlocked: its key is not in this checkout")?;
    let dest = key_path(to);
    let staged = gitcrypt.stage_key(dest.parent().unwrap_or(to), &gitcrypt.read_key(&key)?)?;
    staged.install(&dest)
}

pub fn is_key(data: &[u8]) -> bool {
    data.starts_with(KEY_MAGIC)
}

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

const RECIPIENT_MAX: usize = 64 * 1024;

fn decrypt(files: &dyn StoreFiles, keyring: &dyn Keyring, path: &RelPath, batch: bool) -> Result<Vec<u8>, GpgError> {
    let bytes =
        files.read_prefix(path, RECIPIENT_MAX + 1).map_err(|e| GpgError::Failed(format!("cannot be read ({e})")))?;
    if bytes.len() > RECIPIENT_MAX {
        return Err(GpgError::Failed(format!("larger than {} KiB: no recipient file", RECIPIENT_MAX / 1024)));
    }
    keyring.decrypt(&bytes, batch)
}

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
            Err(GpgError::NotHere(why)) => return Err(key_unavailable(why)),
            Err(GpgError::Failed(why)) => last = format!("{name}: {why}"),
        }
    }
    Err(key_unavailable(format!(
        "gpg could not decrypt the store key with any key here ({last}) — is your GPG key available?"
    )))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verified(pub String);

impl fmt::Display for Verified {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: decrypts to this checkout's key", self.0)
    }
}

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
        let key = decrypt(files, keyring, &path, false).map_err(|why| {
            key_unavailable(match why {
                GpgError::NotHere(why) => why,
                GpgError::Failed(why) => format!("{name}: gpg could not decrypt it: {why}"),
            })
        })?;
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
