//! `pinax encrypt --lock` (brain.py's `_encrypt_lock`): an unlocked checkout locked by `git-crypt lock`, which removes
//! the key from its git directory, unsets the filter and checks the encrypted files out as ciphertext; never one that
//! keeps decrypted diffs, which the lock would leave behind.

use std::fmt;

use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::ports::{GitCrypt, RepoProbe};
use crate::state::CryptState;

/// The key that makes git keep each decrypted diff under a ref, out of git-crypt's reach.
const CACHE_TEXTCONV: &str = "diff.git-crypt.cachetextconv";

/// What a lock that worked says, on stdout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Locked;

impl fmt::Display for Locked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("locked: the working tree is ciphertext and the key is gone from this checkout")
    }
}

/// Locks the checkout whose crypt state (its hooks not judged) is `state`; the refusal when it is not unlocked, keeps
/// decrypted diffs, or git-crypt cannot be found or refuses.
pub fn lock(state: &CryptState, repo: &dyn RepoProbe, gitcrypt: &dyn GitCrypt) -> Result<Locked, Refusal> {
    let code = match state {
        CryptState::Unlocked => None,
        CryptState::Off => Some(RefusalCode::NotARepository),
        CryptState::Plain => Some(RefusalCode::StorePlain),
        CryptState::Locked(_) => Some(RefusalCode::StoreLocked),
    };
    if let Some(code) = code {
        return Err(Refusal::new(code, format!("nothing to lock: the store is {}", state.name())));
    }
    if repo.is_true(CACHE_TEXTCONV) {
        return Err(Refusal::new(
            RefusalCode::BadValue,
            format!(
                "{CACHE_TEXTCONV} is true: git keeps decrypted diffs under refs/notes/textconv/git-crypt, which \
                 `git-crypt lock` leaves behind — unset it (git config --unset {CACHE_TEXTCONV}) and delete that ref \
                 (git update-ref -d refs/notes/textconv/git-crypt) first"
            ),
        ));
    }
    let locked = |message: String| Refusal::new(RefusalCode::StoreLocked, message);
    gitcrypt.program().map_err(locked)?;
    gitcrypt.lock_checkout().map_err(|why| locked(format!("git-crypt lock failed: {why}")))?;
    Ok(Locked)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::{Checkout, MemoryGitCrypt, MemoryRepo};
    use crate::state::{Cause, Locked as LockedState};

    #[test]
    fn only_an_unlocked_store_locks() {
        let repo = MemoryRepo::new(Checkout::Repository { has_key: true });
        let gc = MemoryGitCrypt::default();
        let refused = |state: CryptState| lock(&state, &repo, &gc).expect_err("refused");
        let off = refused(CryptState::Off);
        assert_eq!(
            (off.code(), off.to_string()),
            (RefusalCode::NotARepository, "nothing to lock: the store is off".into())
        );
        assert_eq!(refused(CryptState::Plain).code(), RefusalCode::StorePlain);
        let locked = refused(CryptState::Locked(LockedState { cause: Cause::NoKey, hooks: true }));
        assert_eq!(
            (locked.code(), locked.to_string()),
            (RefusalCode::StoreLocked, "nothing to lock: the store is locked".into())
        );
    }

    #[test]
    fn a_store_that_keeps_decrypted_diffs_is_refused_before_git_crypt_is_looked_for() {
        let repo = MemoryRepo::new(Checkout::Repository { has_key: true }).with_config(CACHE_TEXTCONV, "true");
        let refused = lock(&CryptState::Unlocked, &repo, &MemoryGitCrypt::default()).expect_err("refused");
        assert_eq!(refused.code(), RefusalCode::BadValue);
        assert!(refused.to_string().starts_with("diff.git-crypt.cachetextconv is true: "));
    }
}
