//! The auto-unlock (brain.py's `_auto_unlock`, `_auto_unlock_wanted` and `_pinentry_can_ask`): a writer or a page
//! reader that finds the store locked for want of the key runs the unlock itself, when someone can answer gpg's PIN
//! prompt, and carries on; when the unlock does not work, it refuses as it always has.

use std::io::Write;

use pinax_kernel::refusal::Refusal;

use crate::state::{CryptState, UNLOCK_COMMAND};
use crate::unlock::{Said, Unlock};

/// Where gpg's pinentry could reach the person, as the environment says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pinentry {
    /// stdin is a terminal (gpg hands its name to the agent).
    pub stdin_tty: bool,
    /// GPG_TTY names a terminal for the agent's pinentry.
    pub gpg_tty: bool,
    /// SSH_CONNECTION, SSH_CLIENT or SSH_TTY is set: the session is remote, its display not the person's.
    pub ssh: bool,
    /// DISPLAY or WAYLAND_DISPLAY is set.
    pub display: bool,
    /// The system is macOS, whose local sessions all have a display.
    pub macos: bool,
}

impl Pinentry {
    /// Whether the pinentry can ask: a terminal (on stdin, or GPG_TTY's), or a graphical session that is not over
    /// SSH: a display on Linux, any session on macOS.
    pub fn can_ask(&self) -> bool {
        self.stdin_tty || self.gpg_tty || (!self.ssh && (self.macos || self.display))
    }
}

/// Whether a writer or page reader in a store in `state` unlocks it first: locked for want of the key (a filter
/// that cannot run is `--repoint`'s case, which no PIN fixes), the command not one that must never ask
/// (`never_asks`: a `--json` read, which is polled, or the activity warm, which a hook starts), not run by git
/// (`under_git`: a hook or an alias), and someone there to answer the prompt.
pub fn wanted(state: &CryptState, never_asks: bool, under_git: bool, pinentry: &Pinentry) -> bool {
    state.needs_key() && !never_asks && !under_git && pinentry.can_ask()
}

/// Unlocks the store under the unlock lock, and returns its state after: the state read again once the lock is held
/// (another command may have unlocked meanwhile, or tried and failed: the person is asked once). The unlock's lines
/// are counted on `notes` (stderr), so a reader's output stays its own. A refusal that leaves the store locked (no
/// key to be had, a cancelled prompt) is said on `notes` and the locked state returned, for the caller to refuse as
/// it always has; one that leaves it otherwise stands.
pub fn auto_unlock(
    unlock: &Unlock<'_>,
    install_hooks: &mut dyn FnMut() -> Result<(), Refusal>,
    notes: &mut dyn Write,
) -> Result<CryptState, Refusal> {
    let held = unlock.take_turn(notes)?;
    let state = unlock.state();
    if !state.needs_key() {
        return Ok(state);
    }
    if held.waited {
        let _ = writeln!(notes, "pinax: the other command's unlock did not finish");
        return Ok(state);
    }
    let _ = writeln!(notes, "pinax: store is locked: unlocking it first (`{UNLOCK_COMMAND}`; gpg asks for your PIN)");
    let mut decrypted = 0usize;
    let ran = unlock.run(None, install_hooks, &mut |said| match said {
        Said::Decrypted(_) => decrypted += 1,
        said if said.on_stderr() => {
            let _ = writeln!(notes, "{said}");
        }
        _ => {}
    });
    match ran {
        Ok(()) => {
            let files = if decrypted == 1 { "file" } else { "files" };
            let _ = writeln!(notes, "pinax: unlocked ({decrypted} {files} decrypted); carrying on");
            Ok(unlock.state())
        }
        Err(refused) => {
            let after = unlock.state();
            if !matches!(after, CryptState::Locked(_)) {
                return Err(refused);
            }
            let _ = writeln!(notes, "pinax: {refused}");
            Ok(after)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use pinax_kernel::refusal::RefusalCode;
    use pinax_kernel::relpath::RelPath;
    use pinax_kernel::store::{MemoryRevisions, MemoryStore};

    use super::*;
    use crate::ports::{Checkout, MemoryGitCrypt, MemoryKeyring, MemoryRepo};
    use crate::state::{Cause, Locked};

    #[test]
    fn a_terminal_or_a_display_not_over_ssh_can_ask() {
        let at =
            |stdin_tty, gpg_tty, ssh, display, macos| Pinentry { stdin_tty, gpg_tty, ssh, display, macos }.can_ask();
        assert!(!at(false, false, false, false, false), "nothing");
        assert!(at(false, false, false, true, false), "a display");
        assert!(at(true, false, false, false, false), "a terminal");
        assert!(at(false, true, true, false, false), "GPG_TTY over SSH");
        assert!(at(true, false, true, false, false), "a terminal over SSH");
        assert!(at(false, false, false, false, true), "macOS");
        assert!(!at(false, false, true, false, true), "macOS over SSH");
        assert!(!at(false, false, true, true, false), "a display over SSH");
    }

    #[test]
    fn only_a_store_locked_for_want_of_its_key_is_unlocked_first() {
        let can = Pinentry { display: true, ..Pinentry::default() };
        let no_key = CryptState::Locked(Locked { cause: Cause::NoKey, hooks: true });
        assert!(wanted(&no_key, false, false, &can));
        assert!(!wanted(&no_key, true, false, &can), "a --json read");
        assert!(!wanted(&no_key, false, true, &can), "run by git");
        assert!(!wanted(&no_key, false, false, &Pinentry::default()), "nobody to ask");
        let filter =
            CryptState::Locked(Locked { cause: Cause::Filter(crate::state::FilterProblem::NotRequired), hooks: true });
        assert!(!wanted(&filter, false, false, &can), "--repoint's case");
        assert!(!wanted(&CryptState::Plain, false, false, &can));
    }

    /// A store locked for want of its key: a tracked file still ciphertext, and no key.
    fn locked_store() -> (MemoryRepo, MemoryStore) {
        let page = RelPath::new("projects/p.md").expect("a path");
        let repo = MemoryRepo::new(Checkout::Repository { has_key: false }).tracking(page.clone());
        (repo, MemoryStore::new().with(page, b"\0GITCRYPT\0rest".to_vec()))
    }

    fn run(gitcrypt: &MemoryGitCrypt) -> (Result<CryptState, Refusal>, String) {
        let (repo, files) = locked_store();
        let revisions = MemoryRevisions::without_head();
        let unlock = Unlock {
            store: Path::new("/store"),
            repo: &repo,
            revisions: &revisions,
            files: &files,
            writer: &files,
            gitcrypt,
            keyring: &MemoryKeyring::default(),
        };
        let mut notes = Vec::new();
        let state = auto_unlock(&unlock, &mut || Ok(()), &mut notes);
        (state, String::from_utf8(notes).expect("text"))
    }

    #[test]
    fn an_unlock_that_does_not_work_says_why_and_leaves_the_store_locked() {
        let (state, notes) = run(&MemoryGitCrypt::default());
        assert!(state.is_ok_and(|s| s.needs_key()));
        assert_eq!(
            notes,
            "pinax: store is locked: unlocking it first (`pinax encrypt --unlock`; gpg asks for your PIN)\npinax: \
             git-crypt not found\n"
        );
    }

    #[test]
    fn a_command_that_waited_for_another_unlock_never_asks_again() {
        let (state, notes) = run(&MemoryGitCrypt { held: Some(true) });
        assert!(state.is_ok_and(|s| s.needs_key()));
        assert_eq!(
            notes,
            "pinax: another command is unlocking the store: waiting for it\npinax: the other command's unlock did not \
             finish\n"
        );
        let (state, _) = run(&MemoryGitCrypt { held: Some(false) });
        let refused = state.expect_err("refused");
        assert_eq!(refused.code(), RefusalCode::UnlockInProgress);
        assert_eq!(
            refused.message(),
            "another command's PIN prompt for this store is open (waited 120 s): answer or cancel it, then run `pinax \
             encrypt --unlock`"
        );
    }

    #[test]
    fn a_command_waits_out_an_unlock_past_its_key_but_not_one_still_asking_for_it() {
        let (repo, files) = locked_store();
        let revisions = MemoryRevisions::without_head();
        let gitcrypt = MemoryGitCrypt { held: Some(false) };
        let unlock = Unlock {
            store: Path::new("/store"),
            repo: &repo,
            revisions: &revisions,
            files: &files,
            writer: &files,
            gitcrypt: &gitcrypt,
            keyring: &MemoryKeyring::default(),
        };
        let mut notes = Vec::new();
        assert!(unlock.await_in_progress(&mut notes).is_ok(), "still asking for the key: no wait");
        assert!(notes.is_empty());
        let repo = MemoryRepo::new(Checkout::Repository { has_key: true });
        let unlock = Unlock { repo: &repo, ..unlock };
        let refused = unlock.await_in_progress(&mut notes).expect_err("waited past the bound");
        assert_eq!(refused.code(), RefusalCode::UnlockInProgress);
        assert_eq!(
            refused.message(),
            "another command is still unlocking this store (waited 120 s): let it finish, then run this again"
        );
        assert_eq!(
            String::from_utf8(notes).expect("text"),
            "pinax: another command is unlocking the store: waiting for it to finish\n"
        );
    }
}
