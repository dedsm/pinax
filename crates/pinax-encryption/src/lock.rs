use std::fmt;
use std::path::Path;

use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;

use crate::fixed::KEY_COPY;
use crate::keys::key_path;
use crate::ports::{GitCrypt, RepoProbe, WordsBeside};
use crate::state::CryptState;

// D-042
const CACHE_TEXTCONV: &str = "diff.git-crypt.cachetextconv";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Locked {
    pub copy_in_the_home: bool,
}

impl fmt::Display for Locked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("locked: the working tree is ciphertext and the key is gone from this checkout")?;
        if self.copy_in_the_home {
            write!(
                f,
                "\n~/{KEY_COPY} is this store's key, and whoever has it opens the store: put it where you keep your \
                 secrets, off this computer, then delete it here"
            )?;
        }
        Ok(())
    }
}

fn not_committed<'t>(tasks: &'t [RelPath], repo: &dyn RepoProbe) -> Option<&'t RelPath> {
    let committed = if tasks.is_empty() { Vec::new() } else { repo.tracked_files() };
    tasks.iter().find(|path| !committed.contains(path))
}

fn is_the_store_s_key(copy: &Path, repo: &dyn RepoProbe, gitcrypt: &dyn GitCrypt) -> bool {
    let installed = repo.git_dir().and_then(|dir| gitcrypt.read_key(&key_path(&dir)).ok());
    installed.is_some() && installed == gitcrypt.read_key(copy).ok()
}

pub fn lock(
    state: &CryptState,
    home: Option<&Path>,
    repo: &dyn RepoProbe,
    gitcrypt: &dyn GitCrypt,
    words: &dyn WordsBeside,
    of_no_page: &[RelPath],
    once_locked: &dyn Fn() -> Result<(), Refusal>,
) -> Result<Locked, Refusal> {
    let words_left = |why: String| {
        Refusal::new(
            RefusalCode::BadValue,
            format!("words of the pages are still readable here, kept for a search: {why}"),
        )
    };
    if matches!(state, CryptState::Locked(_)) {
        words.take_away().map_err(words_left)?;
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
    if let Some(path) = not_committed(of_no_page, repo) {
        let why = format!(
            "{path} is not committed, and a lock would leave it readable: commit it (`pinax commit {path}`) or take it \
             away first"
        );
        return Err(Refusal::new(RefusalCode::DirtyTree, why));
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
    let copy_in_the_home = home.is_some_and(|home| is_the_store_s_key(&home.join(KEY_COPY), repo, gitcrypt));
    words.take_away().map_err(words_left)?;
    gitcrypt.lock_checkout().map_err(|why| locked(format!("git-crypt lock failed: {why}")))?;
    let has_no_words = words.take_away().map_err(words_left);
    once_locked()?;
    has_no_words.map(|()| Locked { copy_in_the_home })
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::ports::{Checkout, MemoryGitCrypt, MemoryRepo};
    use crate::state::{Cause, Locked as LockedState, Ways};

    struct NothingBeside;

    impl WordsBeside for NothingBeside {
        fn take_away(&self) -> Result<(), String> {
            Ok(())
        }
    }

    fn nothing_more() -> Result<(), Refusal> {
        Ok(())
    }

    struct Stays(RefCell<usize>);

    impl WordsBeside for Stays {
        fn take_away(&self) -> Result<(), String> {
            *self.0.borrow_mut() += 1;
            if *self.0.borrow() == 1 { Ok(()) } else { Err("busy".to_owned()) }
        }
    }

    #[test]
    fn what_goes_once_it_is_locked_goes_though_the_words_of_a_search_beside_stay() {
        let repo = MemoryRepo::new(Checkout::Repository { has_key: true });
        let gc = MemoryGitCrypt { locks: true, ..MemoryGitCrypt::default() };
        let gone = RefCell::new(false);
        let goes = || {
            *gone.borrow_mut() = true;
            Ok(())
        };
        let refused =
            lock(&CryptState::Unlocked, None, &repo, &gc, &Stays(RefCell::default()), &[], &goes).expect_err("words");
        assert!(refused.to_string().contains("still readable here") && *gone.borrow(), "{refused}");
    }

    #[test]
    fn only_an_unlocked_store_locks() {
        let repo = MemoryRepo::new(Checkout::Repository { has_key: true });
        let gc = MemoryGitCrypt::default();
        let refused = |state: CryptState| {
            lock(&state, None, &repo, &gc, &NothingBeside, &[], &nothing_more).expect_err("refused")
        };
        let off = refused(CryptState::Off);
        assert_eq!(
            (off.code(), off.to_string()),
            (RefusalCode::NotARepository, "nothing to lock: the store is off".into())
        );
        assert_eq!(refused(CryptState::Plain).code(), RefusalCode::StorePlain);
        let locked = refused(CryptState::Locked(LockedState { cause: Cause::NoKey(Ways::default()), hooks: true }));
        assert_eq!(
            (locked.code(), locked.to_string()),
            (RefusalCode::StoreLocked, "nothing to lock: the store is locked".into())
        );
    }

    #[test]
    fn a_task_that_git_does_not_have_keeps_the_store_open_and_says_which() {
        let path = |name: &str| RelPath::new(name).expect("a path");
        let [kept, new] = [path("tasks/open/kept.toml"), path("tasks/open/new.toml")];
        let repo = MemoryRepo::new(Checkout::Repository { has_key: true }).tracking(kept.clone());
        let gc = MemoryGitCrypt { locks: true, ..MemoryGitCrypt::default() };
        let locks =
            |tasks: &[RelPath]| lock(&CryptState::Unlocked, None, &repo, &gc, &NothingBeside, tasks, &nothing_more);
        let refused = locks(&[kept.clone(), new]).expect_err("refused");
        assert_eq!(refused.code(), RefusalCode::DirtyTree);
        assert!(refused.to_string().starts_with("tasks/open/new.toml is not committed"), "{refused}");
        assert!(locks(&[kept]).is_ok());
    }

    struct Told<'t>(&'t RefCell<usize>);

    impl WordsBeside for Told<'_> {
        fn take_away(&self) -> Result<(), String> {
            *self.0.borrow_mut() += 1;
            Ok(())
        }
    }

    fn goes(state: &CryptState) -> (bool, usize) {
        let told = RefCell::default();
        let repo = MemoryRepo::new(Checkout::Repository { has_key: true });
        let gitcrypt = MemoryGitCrypt { locks: true, ..MemoryGitCrypt::default() };
        let is_locked = lock(state, None, &repo, &gitcrypt, &Told(&told), &[], &nothing_more).is_ok();
        (is_locked, told.into_inner())
    }

    #[test]
    fn the_words_go_first_and_again_once_it_is_locked_for_a_search_that_ran_beside() {
        assert_eq!(goes(&CryptState::Unlocked), (true, 2));
    }

    #[test]
    fn a_locked_store_has_no_words_left() {
        let locked = CryptState::Locked(LockedState { cause: Cause::NoKey(Ways::default()), hooks: true });
        assert_eq!(goes(&locked), (false, 1));
    }

    #[test]
    fn a_store_that_keeps_decrypted_diffs_is_refused_before_git_crypt_is_looked_for() {
        let repo = MemoryRepo::new(Checkout::Repository { has_key: true }).with_config(CACHE_TEXTCONV, "true");
        let refused =
            lock(&CryptState::Unlocked, None, &repo, &MemoryGitCrypt::default(), &NothingBeside, &[], &nothing_more)
                .expect_err("refused");
        assert_eq!(refused.code(), RefusalCode::BadValue);
        assert!(refused.to_string().starts_with("diff.git-crypt.cachetextconv is true: "));
    }
}
