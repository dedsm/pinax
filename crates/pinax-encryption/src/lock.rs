use std::fmt;

use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::ports::{CheckoutsBeside, GitCrypt, RepoProbe, WordsBeside};
use crate::state::CryptState;

// D-042
const CACHE_TEXTCONV: &str = "diff.git-crypt.cachetextconv";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Locked;

impl fmt::Display for Locked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("locked: the working tree is ciphertext and the key is gone from this checkout")
    }
}

pub fn lock(
    state: &CryptState,
    repo: &dyn RepoProbe,
    gitcrypt: &dyn GitCrypt,
    beside: &dyn CheckoutsBeside,
    words: &dyn WordsBeside,
) -> Result<Locked, Refusal> {
    let left = |why: String| Refusal::new(RefusalCode::BadValue, format!("the tasks are still readable here: {why}"));
    let words_left = |why: String| {
        Refusal::new(
            RefusalCode::BadValue,
            format!("words of the pages are still readable here, kept for a search: {why}"),
        )
    };
    if matches!(state, CryptState::Locked(_)) {
        words.take_away().map_err(words_left)?;
        beside.take_away().map_err(left)?;
    }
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
    if let Some(unsaved) = beside.unsaved().map_err(left)? {
        return Err(Refusal::new(RefusalCode::DirtyTree, unsaved));
    }
    words.take_away().map_err(words_left)?;
    beside.take_away().map_err(left)?;
    gitcrypt.lock_checkout().map_err(|why| locked(format!("git-crypt lock failed: {why}")))?;
    words.take_away().map_err(words_left)?;
    Ok(Locked)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::ports::{Checkout, MemoryGitCrypt, MemoryRepo};
    use crate::state::{Cause, Locked as LockedState};

    struct NothingBeside;

    impl WordsBeside for NothingBeside {
        fn take_away(&self) -> Result<(), String> {
            Ok(())
        }
    }

    impl CheckoutsBeside for NothingBeside {
        fn unsaved(&self) -> Result<Option<String>, String> {
            Ok(None)
        }
        fn take_away(&self) -> Result<(), String> {
            Ok(())
        }
    }

    #[test]
    fn only_an_unlocked_store_locks() {
        let repo = MemoryRepo::new(Checkout::Repository { has_key: true });
        let gc = MemoryGitCrypt::default();
        let refused =
            |state: CryptState| lock(&state, &repo, &gc, &NothingBeside, &NothingBeside).expect_err("refused");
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

    struct Beside<'t> {
        what: &'static str,
        fails: bool,
        told: &'t RefCell<Vec<&'static str>>,
    }

    impl Beside<'_> {
        fn goes(&self) -> Result<(), String> {
            self.told.borrow_mut().push(self.what);
            if self.fails { Err("busy".into()) } else { Ok(()) }
        }
    }

    impl WordsBeside for Beside<'_> {
        fn take_away(&self) -> Result<(), String> {
            self.goes()
        }
    }

    impl CheckoutsBeside for Beside<'_> {
        fn unsaved(&self) -> Result<Option<String>, String> {
            Ok(None)
        }
        fn take_away(&self) -> Result<(), String> {
            self.goes()
        }
    }

    fn goes(state: &CryptState, tasks_fail: bool) -> (bool, Vec<&'static str>) {
        let told = RefCell::default();
        let repo = MemoryRepo::new(Checkout::Repository { has_key: true });
        let tasks = Beside { what: "tasks", fails: tasks_fail, told: &told };
        let words = Beside { what: "words", fails: false, told: &told };
        let gitcrypt = MemoryGitCrypt { locks: true, ..MemoryGitCrypt::default() };
        let is_locked = lock(state, &repo, &gitcrypt, &tasks, &words).is_ok();
        (is_locked, told.into_inner())
    }

    #[test]
    fn the_words_go_first_and_again_once_it_is_locked_for_a_search_that_ran_beside() {
        assert_eq!(goes(&CryptState::Unlocked, false), (true, vec!["words", "tasks", "words"]));
    }

    #[test]
    fn a_locked_store_has_no_words_left_even_when_its_tasks_cannot_go() {
        let locked = CryptState::Locked(LockedState { cause: Cause::NoKey, hooks: true });
        assert_eq!(goes(&locked, true), (false, vec!["words", "tasks"]));
    }

    #[test]
    fn a_store_that_keeps_decrypted_diffs_is_refused_before_git_crypt_is_looked_for() {
        let repo = MemoryRepo::new(Checkout::Repository { has_key: true }).with_config(CACHE_TEXTCONV, "true");
        let refused = lock(&CryptState::Unlocked, &repo, &MemoryGitCrypt::default(), &NothingBeside, &NothingBeside)
            .expect_err("refused");
        assert_eq!(refused.code(), RefusalCode::BadValue);
        assert!(refused.to_string().starts_with("diff.git-crypt.cachetextconv is true: "));
    }
}
