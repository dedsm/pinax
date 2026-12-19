//! `pinax encrypt --repoint` (brain.py's `_encrypt_repoint`): in a checkout that holds its key, the filter pointed at
//! git-crypt by its absolute path again and required (`filters`), after git-crypt moved (a rebuilt machine's new
//! path). A checkout with no key has no filter to run, and is left as it is.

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

/// Re-points the filter of the store's checkout: none when it is no repository or holds no key (nothing to do);
/// the refusal when git-crypt cannot be found or git will not set a key.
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
