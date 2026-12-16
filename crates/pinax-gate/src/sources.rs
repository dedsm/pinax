//! The Gate's own findings beside the contexts' (brain.py 2698–2707 `_config_tracking_warning`; 3121–3125 G1; 3190
//! a page still ciphertext): the store's state, a page the check could not read, and a pinax.toml git would not
//! carry to other machines.

use pinax_config::validate::STORE_FILE;
use pinax_encryption::state::{CryptState, Remedy};
use pinax_kernel::finding::{Finding, Rule, Severity};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, Revisions, StoreFiles};

/// G1: only an unlocked store (or a directory that is no repository) is checked.
pub const STORE_STATE: Rule = Rule::new("gate.store-state");

/// A page the check had to read and could not.
pub const UNREAD_PAGE: Rule = Rule::new("gate.unread-page");

/// A store configuration git does not carry.
pub const UNTRACKED_CONFIG: Rule = Rule::new("gate.untracked-config");

/// G1's error for a locked or plain store, which stops the check; none for one it may judge.
pub fn store_state(state: &CryptState) -> Option<Finding> {
    state.message().map(|message| Finding::bare(Severity::Error, STORE_STATE, message))
}

/// The error for the file at `path` that could not be read as `error` says.
pub fn unread(path: &RelPath, error: &ReadError) -> Finding {
    match error {
        ReadError::Locked => {
            let command = Remedy::Unlock { hooks_first: false }.command().map_or("", |(command, _, _)| command);
            Finding::error(UNREAD_PAGE, path, format!("still ciphertext — run `{command}`"))
        }
        error => Finding::error(UNREAD_PAGE, path, format!("cannot be read ({error})")),
    }
}

/// The warning for a pinax.toml that is in the working tree of an unlocked store's repository but not in its index:
/// untracked, or ignored when git does not list it among the files it sees (`listed`).
pub fn untracked_config(
    state: &CryptState,
    files: &dyn StoreFiles,
    revisions: &dyn Revisions,
    listed: &[RelPath],
) -> Option<Finding> {
    if *state != CryptState::Unlocked || files.read_raw(&STORE_FILE).is_err() {
        return None;
    }
    if matches!(revisions.in_index(&STORE_FILE), Ok(Some(_))) {
        return None;
    }
    let why = if listed.contains(&STORE_FILE) { "untracked" } else { "ignored by .gitignore" };
    let message = format!("{why} — commit it (pinax commit {STORE_FILE}), or other machines keep the defaults");
    Some(Finding::warning(UNTRACKED_CONFIG, &STORE_FILE, message))
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::{MemoryRevisions, MemoryStore};

    use super::*;

    #[test]
    fn a_config_git_would_not_carry_is_named() {
        let files = MemoryStore::new().with(STORE_FILE, "");
        let empty = MemoryRevisions::new();
        let said = |state: &CryptState, files: &MemoryStore, revisions: &MemoryRevisions, listed: &[RelPath]| {
            untracked_config(state, files, revisions, listed).map(|f| f.to_string())
        };
        let untracked =
            "pinax.toml: untracked — commit it (pinax commit pinax.toml), or other machines keep the defaults";
        assert_eq!(said(&CryptState::Unlocked, &files, &empty, &[STORE_FILE]).as_deref(), Some(untracked));
        assert!(said(&CryptState::Unlocked, &files, &empty, &[]).is_some_and(|s| s.contains("ignored by .gitignore")));
        assert_eq!(said(&CryptState::Off, &files, &empty, &[STORE_FILE]), None);
        assert_eq!(said(&CryptState::Unlocked, &MemoryStore::new(), &empty, &[]), None);
        let tracked = MemoryRevisions::new().with_index(STORE_FILE, "");
        assert_eq!(said(&CryptState::Unlocked, &files, &tracked, &[STORE_FILE]), None);
    }

    #[test]
    fn an_unread_page_says_why() {
        let path = RelPath::new("projects/p.md").expect("a path");
        assert_eq!(
            unread(&path, &ReadError::Locked).to_string(),
            "projects/p.md: still ciphertext — run `pinax encrypt --unlock`"
        );
        assert_eq!(unread(&path, &ReadError::NotText).to_string(), "projects/p.md: cannot be read (not UTF-8 text)");
    }
}
