//! The command-class refusal table (brain.py's §D7 table: `_state_refusal`, `_state_message`): what a locked or
//! plain store refuses, by the class each command states. Every writer refuses a locked or a plain store before it
//! touches a file; a page reader refuses a locked one, which has nothing to read; a contract read answers a locked
//! store with its own document; every other command runs whatever the state.

use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::state::{Cause, CryptState, HOOKS_INSTALL};

/// What a command does with the store, as far as its crypt state goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandClass {
    /// It changes the store (a page, the log, a commit, a sync).
    Writer,
    /// It reads pages.
    PageReader,
    /// A `--json` read with a contract, which answers a locked store with its own document.
    ContractRead,
    /// Anything else: it reads no page, or answers every state itself.
    Other,
}

/// The refusal `class` gets in a store in `state`, or `None` when the command runs.
pub fn refusal(class: CommandClass, state: &CryptState) -> Option<Refusal> {
    let refused = match (class, state) {
        (CommandClass::Writer, CryptState::Locked(_) | CryptState::Plain) => true,
        (CommandClass::PageReader, CryptState::Locked(_)) => true,
        _ => false,
    };
    refused.then(|| state_refusal(state)).flatten()
}

/// The refusal a locked or plain store gives (brain's `_state_message`), naming its remedy.
fn state_refusal(state: &CryptState) -> Option<Refusal> {
    let remedy = state.remedy()?;
    match state {
        CryptState::Plain => {
            Some(Refusal::new(RefusalCode::StorePlain, format!("this store is not encrypted: {remedy}")))
        }
        CryptState::Locked(locked) => {
            let message = match (&locked.cause, remedy.command()) {
                (_, Some((command, note, hooks_first))) => {
                    let first = if hooks_first { format!("`{HOOKS_INSTALL}` first, then ") } else { String::new() };
                    format!("store is locked (git-crypt): run {first}`{command}`{note}")
                }
                (Cause::NoGitDir { .. } | Cause::GitDoesNotRun { .. }, None) => {
                    format!("cannot tell whether the store is locked ({}): {remedy}", state.detail())
                }
                (_, None) => format!("store is locked (git-crypt): {remedy}"),
            };
            Some(Refusal::new(RefusalCode::StoreLocked, message))
        }
        CryptState::Off | CryptState::Unlocked => None,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::state::{FilterProblem, Locked};

    fn locked(cause: Cause, hooks: bool) -> CryptState {
        CryptState::Locked(Locked { cause, hooks })
    }

    fn said(class: CommandClass, state: &CryptState) -> Option<(RefusalCode, String)> {
        refusal(class, state).map(|r| (r.code(), r.message().to_owned()))
    }

    #[test]
    fn the_table() {
        use CommandClass::*;
        let no_key = locked(Cause::NoKey, true);
        let states = [CryptState::Off, CryptState::Plain, no_key, CryptState::Unlocked];
        // (class, refused in: off, plain, locked, unlocked)
        let table = [
            (Writer, [false, true, true, false]),
            (PageReader, [false, false, true, false]),
            (ContractRead, [false, false, false, false]),
            (Other, [false, false, false, false]),
        ];
        for (class, refused) in table {
            for (state, want) in states.iter().zip(refused) {
                assert_eq!(refusal(class, state).is_some(), want, "{class:?} in {}", state.name());
            }
        }
    }

    #[test]
    fn each_state_says_its_remedy() {
        let w = CommandClass::Writer;
        assert_eq!(
            said(w, &CryptState::Plain),
            Some((
                RefusalCode::StorePlain,
                "this store is not encrypted: create an encrypted store with `pinax init` and copy its content in"
                    .into()
            ))
        );
        assert_eq!(
            said(w, &locked(Cause::NoKey, true)),
            Some((
                RefusalCode::StoreLocked,
                "store is locked (git-crypt): run `pinax encrypt --unlock` (needs your GPG key)".into()
            ))
        );
        assert_eq!(
            said(w, &locked(Cause::Filter(FilterProblem::NotRequired), true)),
            Some((RefusalCode::StoreLocked, "store is locked (git-crypt): run `pinax encrypt --repoint`".into()))
        );
        assert_eq!(
            said(w, &locked(Cause::NoKey, false)).map(|(_, m)| m),
            Some(
                "store is locked (git-crypt): run `pinax hooks --install` first, then `pinax encrypt --unlock` (needs \
                 your GPG key)"
                    .into()
            )
        );
        assert_eq!(
            said(w, &locked(Cause::NoGitDir { store: PathBuf::from("/s") }, true)).map(|(_, m)| m),
            Some(
                "cannot tell whether the store is locked (git cannot say where the repository is): check the \
                 repository: git -C /s status"
                    .into()
            )
        );
        let no_git = Cause::GitDoesNotRun { detail: "/x/git: not found".into(), remedy: "set PINAX_GIT".into() };
        assert_eq!(
            said(CommandClass::PageReader, &locked(no_git, true)),
            Some((
                RefusalCode::StoreLocked,
                "cannot tell whether the store is locked (git does not run (/x/git: not found)): set PINAX_GIT".into()
            ))
        );
    }
}
