use std::fmt;
use std::path::{Path, PathBuf};

use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{StoreFiles, is_ciphertext};

use crate::fixed::is_plaintext_path;
use crate::ports::{Entry, GitCrypt, GpgError, KeyHere, Keyring, ObjectId, RepoProbe};

pub const KEY_MAGIC: &[u8] = b"\0GITCRYPTKEY";

pub const RECIPIENTS: &str = ".git-crypt/keys/default/0/";

const SAMPLED: usize = 64;

pub fn key_path(git_dir: &Path) -> PathBuf {
    git_dir.join("git-crypt").join("keys").join("default")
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

pub(crate) fn recipients(repo: &dyn RepoProbe) -> Vec<(RelPath, String)> {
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

// D-102
pub fn keys_to_lock_with(keyring: &dyn Keyring) -> Vec<KeyHere> {
    keyring.keys_here().into_iter().filter(|key| key.opens_what_it_locks).collect()
}

pub(crate) fn key_that_opens(repo: &dyn RepoProbe, keyring: &dyn Keyring) -> Option<KeyHere> {
    let recipients = recipients(repo);
    if recipients.is_empty() {
        return None;
    }
    let opens = |key: &KeyHere| recipients.iter().any(|(_, name)| name.strip_suffix(".gpg") == Some(&key.fingerprint));
    keyring.keys_here().into_iter().find(opens)
}

fn key_unavailable(message: String) -> Refusal {
    Refusal::new(RefusalCode::KeyUnavailable, message)
}

const RECIPIENT_MAX: usize = 64 * 1024;

fn read_recipient(files: &dyn StoreFiles, path: &RelPath) -> Result<Vec<u8>, String> {
    let bytes = files.read_prefix(path, RECIPIENT_MAX + 1).map_err(|e| format!("cannot be read ({e})"))?;
    if bytes.len() > RECIPIENT_MAX {
        return Err(format!("larger than {} KiB: no recipient file", RECIPIENT_MAX / 1024));
    }
    Ok(bytes)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NotByGpg {
    pub why: Refusal,
    pub is_the_key: bool,
}

pub(crate) fn recipient_key(
    repo: &dyn RepoProbe,
    files: &dyn StoreFiles,
    keyring: &dyn Keyring,
) -> Result<Vec<u8>, NotByGpg> {
    let not_by_gpg = |is_the_key, why| NotByGpg { why: key_unavailable(why), is_the_key };
    let recipients = recipients(repo);
    if recipients.is_empty() {
        return Err(not_by_gpg(
            false,
            format!("no GPG recipient in this store ({RECIPIENTS} is empty): unlock with --key-file"),
        ));
    }
    let (mut last, mut other, mut is_the_key) = (String::new(), None, false);
    for (path, name) in &recipients {
        let tried = read_recipient(files, path).map(|bytes| keyring.decrypt(&bytes, true));
        let why = match tried {
            Ok(Ok(key)) => return Ok(key),
            Ok(Err(GpgError::NotHere(why))) => return Err(not_by_gpg(false, why)),
            Ok(Err(GpgError::Stopped(why))) => {
                other.get_or_insert_with(|| format!("{name}: {why}"));
                why
            }
            Ok(Err(GpgError::Failed(why))) => {
                is_the_key = true;
                why
            }
            Err(why) => why,
        };
        last = format!("{name}: {why}");
    }
    let is_the_key = is_the_key && other.is_none();
    let last = other.unwrap_or(last);
    Err(not_by_gpg(
        is_the_key,
        format!("gpg could not decrypt the store key with any key here ({last}) — is your GPG key available?"),
    ))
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
            "no GPG recipient in this store ({RECIPIENTS} is empty): no GPG key opens it"
        )));
    }
    let local = repo.git_dir().map(|dir| key_path(&dir)).filter(|key| gitcrypt.has_key(key));
    let want = local.and_then(|key| gitcrypt.read_key(&key).ok()).ok_or_else(|| {
        key_unavailable("no local key to compare with: run `pinax encrypt --unlock` first".to_owned())
    })?;
    for (path, name) in recipients {
        let read = read_recipient(files, &path).map_err(GpgError::Failed);
        let key = read.and_then(|bytes| keyring.decrypt(&bytes, false)).map_err(|why| {
            key_unavailable(match why {
                GpgError::NotHere(why) => why,
                GpgError::Stopped(why) | GpgError::Failed(why) => format!("{name}: gpg could not decrypt it: {why}"),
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
    fn a_key_that_could_not_open_what_it_locks_locks_no_store_and_opens_the_one_it_has_locked() {
        let key = |fingerprint: &str, opens_what_it_locks| KeyHere {
            fingerprint: fingerprint.to_owned(),
            name: "Robin".to_owned(),
            address: String::new(),
            opens_what_it_locks,
        };
        let [away, here] = [key("AAAA", false), key("BBBB", true)];
        let keyring = MemoryKeyring { here: vec![away.clone(), here.clone()], ..MemoryKeyring::default() };
        assert_eq!(keys_to_lock_with(&keyring), [here]);
        let recipient = RelPath::new(".git-crypt/keys/default/0/AAAA.gpg").expect("a path");
        let repo = MemoryRepo::new(Checkout::Repository { has_key: false }).tracking(recipient);
        assert_eq!(key_that_opens(&repo, &keyring), Some(away));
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
        let keyring =
            MemoryKeyring { opens: [(big.clone(), b"\0GITCRYPTKEY".to_vec())].into(), ..MemoryKeyring::default() };
        let files = pinax_kernel::store::MemoryStore::new().with(path, big);
        let refused = recipient_key(&repo, &files, &keyring).expect_err("refused");
        assert!(!refused.is_the_key, "gpg was never asked");
        assert_eq!(
            refused.why.to_string(),
            "gpg could not decrypt the store key with any key here (AAAA.gpg: larger than 64 KiB: no recipient file) \
             — is your GPG key available?"
        );
    }

    #[test]
    fn a_key_gpg_tried_in_vain_is_told_as_the_key() {
        let path = RelPath::new(".git-crypt/keys/default/0/AAAA.gpg").expect("a path");
        let repo = MemoryRepo::new(Checkout::Repository { has_key: false }).tracking(path.clone());
        let files = pinax_kernel::store::MemoryStore::new().with(path, b"for another".to_vec());
        assert!(recipient_key(&repo, &files, &MemoryKeyring::default()).expect_err("refused").is_the_key);
    }

    #[test]
    fn a_store_with_no_recipient_has_no_key_for_gpg_to_give() {
        let repo = MemoryRepo::new(Checkout::Repository { has_key: false });
        let refused = recipient_key(&repo, &pinax_kernel::store::MemoryStore::new(), &MemoryKeyring::default())
            .expect_err("refused");
        assert_eq!((refused.why.code(), refused.is_the_key), (RefusalCode::KeyUnavailable, false));
        assert_eq!(
            refused.why.to_string(),
            "no GPG recipient in this store (.git-crypt/keys/default/0/ is empty): unlock with --key-file"
        );
    }
}
