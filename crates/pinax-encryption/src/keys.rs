//! git-crypt's keys as an unlock reads them (brain.py's `_key_file`, `_key_sample`, `_KEY_MAGIC` and the recipients
//! `_recipient_key` looks for): where a checkout keeps its own key, what a key file starts with, which of the store's
//! blobs a key is tried on before it is installed, and where the store's GPG recipients are.

use std::path::{Path, PathBuf};

use pinax_kernel::store::is_ciphertext;

use crate::fixed::is_plaintext_path;
use crate::ports::{Entry, ObjectId, RepoProbe};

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

/// Whether the store names a GPG recipient (a tracked file under `RECIPIENTS`).
pub fn has_recipients(repo: &dyn RepoProbe) -> bool {
    repo.tracked_files().iter().any(|p| p.as_str().strip_prefix(RECIPIENTS).is_some_and(|name| !name.contains('/')))
}

#[cfg(test)]
mod tests {
    use pinax_kernel::relpath::RelPath;

    use super::*;
    use crate::ports::{Checkout, MemoryRepo};

    #[test]
    fn a_key_file_starts_with_the_magic() {
        assert!(is_key(b"\0GITCRYPTKEY\0\0\0\x02rest"));
        assert!(!is_key(b"not a key"));
        assert_eq!(key_path(Path::new("/s/.git")), Path::new("/s/.git/git-crypt/keys/default"));
    }

    #[test]
    fn recipients_are_files_directly_under_their_directory() {
        let repo = |path: &str| {
            MemoryRepo::new(Checkout::Repository { has_key: false }).tracking(RelPath::new(path).expect("a path"))
        };
        assert!(has_recipients(&repo(".git-crypt/keys/default/0/ABCD.gpg")));
        assert!(!has_recipients(&repo(".git-crypt/.gitattributes")));
        assert!(!has_recipients(&repo("projects/p.md")));
    }
}
