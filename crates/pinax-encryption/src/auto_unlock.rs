use std::io::Write;

use pinax_kernel::refusal::Refusal;

use crate::state::{Cause, CryptState, Locked, UNLOCK_COMMAND, Ways};
use crate::unlock::{KeyFrom, Said, Unlock};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pinentry {
    pub stdin_tty: bool,
    pub gpg_tty: bool,
    pub ssh: bool,
    pub display: bool,
    pub macos: bool,
}

impl Pinentry {
    fn can_ask(&self, ways: Ways) -> bool {
        let for_a_password_alone = ways.password && !ways.gpg;
        self.stdin_tty || !for_a_password_alone && (self.gpg_tty || (!self.ssh && (self.macos || self.display)))
    }
}

pub fn wanted(state: &CryptState, never_asks: bool, under_git: bool, pinentry: &Pinentry) -> bool {
    matches!(state, CryptState::Locked(Locked { cause: Cause::NoKey(ways), .. }) if pinentry.can_ask(*ways))
        && !never_asks
        && !under_git
}

pub fn auto_unlock(
    unlock: &Unlock<'_>,
    install_hooks: &mut dyn FnMut() -> Result<(), Refusal>,
    notes: &mut dyn Write,
) -> Result<CryptState, Refusal> {
    let held = unlock.take_turn(notes)?;
    let state = unlock.state();
    let CryptState::Locked(Locked { cause: Cause::NoKey(ways), .. }) = &state else {
        return Ok(state);
    };
    if held.waited {
        let _ = writeln!(notes, "pinax: the other command's unlock did not finish");
        return Ok(state);
    }
    let asks = if ways.gpg { "; gpg asks for your PIN" } else { "" };
    let _ = writeln!(notes, "pinax: store is locked: unlocking it first (`{UNLOCK_COMMAND}`{asks})");
    let mut decrypted = 0usize;
    let ran = unlock.run(KeyFrom::Elsewhere, install_hooks, &mut |said| match said {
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
    use std::time::Duration;

    use pinax_kernel::refusal::RefusalCode;
    use pinax_kernel::relpath::RelPath;
    use pinax_kernel::store::{MemoryRevisions, MemoryStore};

    use super::*;
    use crate::password::StorePassword;
    use crate::ports::MemoryPasswords;
    use crate::ports::{Checkout, MemoryGitCrypt, MemoryKeyring, MemoryRepo};
    use crate::unlock::UNLOCK_WAIT;

    const PAST_THE_BOUND: Duration = Duration::from_secs(121);

    #[test]
    fn a_terminal_or_a_display_not_over_ssh_can_ask() {
        let at = |stdin_tty, gpg_tty, ssh, display, macos| {
            Pinentry { stdin_tty, gpg_tty, ssh, display, macos }.can_ask(Ways { gpg: true, password: true })
        };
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
    fn a_password_alone_is_asked_for_at_a_terminal_alone() {
        let password = Ways { gpg: false, password: true };
        let everywhere_else = Pinentry { stdin_tty: false, gpg_tty: true, ssh: false, display: true, macos: true };
        assert!(!everywhere_else.can_ask(password));
        assert!(Pinentry { stdin_tty: true, ..Pinentry::default() }.can_ask(password));
    }

    #[test]
    fn only_a_store_locked_for_want_of_its_key_is_unlocked_first() {
        let can = Pinentry { display: true, ..Pinentry::default() };
        let no_key = CryptState::Locked(Locked { cause: Cause::NoKey(Ways::default()), hooks: true });
        assert!(wanted(&no_key, false, false, &can));
        assert!(!wanted(&no_key, true, false, &can), "a --json read");
        assert!(!wanted(&no_key, false, true, &can), "run by git");
        assert!(!wanted(&no_key, false, false, &Pinentry::default()), "nobody to ask");
        let filter =
            CryptState::Locked(Locked { cause: Cause::Filter(crate::state::FilterProblem::NotRequired), hooks: true });
        assert!(!wanted(&filter, false, false, &can), "--repoint's case");
        assert!(!wanted(&CryptState::Plain, false, false, &can));
    }

    fn locked_store() -> (MemoryRepo, MemoryStore) {
        let page = RelPath::new("projects/p.md").expect("a path");
        let repo = MemoryRepo::new(Checkout::Repository { has_key: false }).tracking(page.clone());
        (repo, MemoryStore::new().with(page, b"\0GITCRYPT\0rest".to_vec()))
    }

    fn password<'a>(repo: &'a MemoryRepo, files: &'a MemoryStore, gitcrypt: &'a MemoryGitCrypt) -> StorePassword<'a> {
        StorePassword { repo, files, writer: files, gitcrypt, passwords: &MemoryPasswords, ask: None }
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
            password: password(&repo, &files, gitcrypt),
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
            "pinax: store is locked: unlocking it first (`pinax encrypt --unlock`)\npinax: git-crypt not \
             found\n"
        );
    }

    #[test]
    fn a_command_that_waited_for_another_unlock_never_asks_again() {
        let (state, notes) = run(&MemoryGitCrypt { held: Some(UNLOCK_WAIT), ..MemoryGitCrypt::default() });
        assert!(state.is_ok_and(|s| s.needs_key()));
        assert_eq!(
            notes,
            "pinax: another command is unlocking the store: waiting for it\npinax: the other command's unlock did not \
             finish\n"
        );
        let (state, _) = run(&MemoryGitCrypt { held: Some(PAST_THE_BOUND), ..MemoryGitCrypt::default() });
        let refused = state.expect_err("refused");
        assert_eq!(refused.code(), RefusalCode::UnlockInProgress);
        assert_eq!(
            refused.message(),
            "another command is asking for this store's PIN or password (waited 120 s): answer or cancel it, then run \
             `pinax encrypt --unlock`"
        );
    }

    #[test]
    fn a_command_waits_out_an_unlock_past_its_key_but_not_one_still_asking_for_it() {
        let (repo, files) = locked_store();
        let revisions = MemoryRevisions::without_head();
        let gitcrypt = MemoryGitCrypt { held: Some(PAST_THE_BOUND), ..MemoryGitCrypt::default() };
        let unlock = Unlock {
            store: Path::new("/store"),
            repo: &repo,
            revisions: &revisions,
            files: &files,
            writer: &files,
            gitcrypt: &gitcrypt,
            keyring: &MemoryKeyring::default(),
            password: password(&repo, &files, &gitcrypt),
        };
        assert!(unlock.in_progress().is_none(), "still asking for the key: no wait");
        let repo = MemoryRepo::new(Checkout::Repository { has_key: true });
        let unlock = Unlock { repo: &repo, ..unlock };
        let mut notes = Vec::new();
        let another = unlock.in_progress().expect("past its key");
        another.say(&mut notes);
        let refused = another.wait().expect_err("waited past the bound");
        assert_eq!(refused.code(), RefusalCode::UnlockInProgress);
        assert_eq!(
            refused.message(),
            "another command is still unlocking this store (waited 120 s): let it finish, then run this again"
        );
        assert_eq!(
            String::from_utf8(notes).expect("text"),
            "pinax: another command is unlocking the store: waiting for it to finish\n"
        );
        let within = MemoryGitCrypt { held: Some(UNLOCK_WAIT), ..MemoryGitCrypt::default() };
        let unlock = Unlock { gitcrypt: &within, ..unlock };
        assert_eq!(unlock.in_progress().expect("past its key").wait(), Ok(()));
        let free = MemoryGitCrypt::default();
        assert!(Unlock { gitcrypt: &free, ..unlock }.in_progress().is_none());
    }
}
