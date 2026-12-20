//! `pinax encrypt --repoint` (brain.py `_encrypt_repoint`).

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::filters::set_filter;
use crate::keys::key_path;
use crate::ports::{Checkout, GitCrypt, RepoProbe};

/// What a re-point that set the filter says, on stdout: the git-crypt it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repointed(pub PathBuf);

impl fmt::Display for Repointed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "git-crypt filter → {}", self.0.display())
    }
}

/// The filter's keys as they were before a `repoint`, for `put_back`.
pub struct Before(BTreeMap<String, String>);

/// The filter's keys the store's checkout holds now.
pub fn before(repo: &dyn RepoProbe) -> Before {
    Before(repo.crypt_config())
}

/// Sets each key `before` read back to its value; the key git refused, and why.
pub fn put_back(repo: &dyn RepoProbe, before: Before) -> Result<(), Refusal> {
    for (key, value) in &before.0 {
        repo.set_config(key, value)
            .map_err(|why| Refusal::new(RefusalCode::StoreLocked, format!("cannot put back {key}: {why}")))?;
    }
    Ok(())
}

/// Re-points the filter of the store's checkout at git-crypt's current path: `None` when it is no repository or holds
/// no key; the refusal when git-crypt cannot be found or git will not set a key.
pub fn repoint(repo: &dyn RepoProbe, gitcrypt: &dyn GitCrypt) -> Result<Option<Repointed>, Refusal> {
    if repo.checkout() == Checkout::NotARepository {
        return Ok(None);
    }
    let Some(git_dir) = repo.git_dir() else { return Ok(None) };
    if !gitcrypt.has_key(&key_path(&git_dir)) {
        return Ok(None);
    }
    let program = gitcrypt.program().map_err(|why| Refusal::new(RefusalCode::StoreLocked, why))?;
    set_filter(repo, &program)?;
    Ok(Some(Repointed(program)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::{MemoryGitCrypt, MemoryRepo};

    #[test]
    fn a_checkout_without_its_key_is_left_as_it_is() {
        let gc = MemoryGitCrypt::default();
        assert_eq!(repoint(&MemoryRepo::new(Checkout::NotARepository), &gc), Ok(None));
        assert_eq!(repoint(&MemoryRepo::new(Checkout::Repository { has_key: false }), &gc), Ok(None));
    }

    #[test]
    fn it_says_the_git_crypt_it_names() {
        assert_eq!(Repointed(PathBuf::from("/bin/git-crypt")).to_string(), "git-crypt filter → /bin/git-crypt");
    }
}
