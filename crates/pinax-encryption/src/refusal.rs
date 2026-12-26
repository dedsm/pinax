use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;

use crate::ports::{Checkout, RepoProbe};
use crate::state::{Cause, CryptState, Locked, Remedy};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandClass {
    Writer,
    PageReader,
    ContractRead,
    Other,
}

pub fn refusal(class: CommandClass, state: &CryptState) -> Option<Refusal> {
    let refused = matches!(
        (class, state),
        (CommandClass::Writer, CryptState::Locked(_) | CryptState::Plain)
            | (CommandClass::PageReader, CryptState::Locked(_))
    );
    refused.then(|| state_refusal(state)).flatten()
}

pub fn without_git(repo: &dyn RepoProbe) -> Option<Refusal> {
    match repo.checkout() {
        Checkout::NoGit(no_git) => {
            state_refusal(&CryptState::Locked(Locked { cause: Cause::NoGit(no_git), hooks: true }))
        }
        _ => None,
    }
}

pub fn still_ciphertext(path: &RelPath) -> Refusal {
    let unlock = Remedy::Unlock { hooks_first: false };
    let (command, note) = unlock.command().map_or(("pinax encrypt --unlock", ""), |(c, n, _)| (c, n));
    Refusal::new(RefusalCode::StoreLocked, format!("{path} is still ciphertext — run `{command}`{note}"))
}

fn state_refusal(state: &CryptState) -> Option<Refusal> {
    let code = match state {
        CryptState::Plain => RefusalCode::StorePlain,
        CryptState::Locked(_) => RefusalCode::StoreLocked,
        CryptState::Off | CryptState::Unlocked => return None,
    };
    state.message().map(|message| Refusal::new(code, message))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::ports::{MemoryRepo, NoGit};
    use crate::state::FilterProblem;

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

    #[test]
    fn a_git_that_is_not_there_is_all_that_is_said() {
        let no_git = NoGit { detail: "no git".into(), remedy: "get git".into(), refusal: "no git: get git".into() };
        let want = Some((RefusalCode::StoreLocked, "no git: get git".into()));
        let state = locked(Cause::NoGit(no_git.clone()), true);
        assert_eq!(said(CommandClass::Writer, &state), want);
        let refused = without_git(&MemoryRepo::new(Checkout::NoGit(no_git)));
        assert_eq!(refused.map(|r| (r.code(), r.message().to_owned())), want);
        assert_eq!(without_git(&MemoryRepo::new(Checkout::NoGitDir)), None);
    }

    #[test]
    fn a_file_still_ciphertext_names_the_unlock() {
        let refused = still_ciphertext(&RelPath::from_static("projects/x.md"));
        assert_eq!(refused.code(), RefusalCode::StoreLocked);
        assert_eq!(
            refused.message(),
            "projects/x.md is still ciphertext — run `pinax encrypt --unlock` (needs your GPG key)"
        );
    }
}
