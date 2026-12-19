//! The store version's verdicts on a commit (brain.py 3393–3418: `_visible_store_version`, `_stamp_drop_error`,
//! `_skew_error`), which the commit gate gives and `pinax commit` will refuse with.
//!
//! A CLI older than the store it commits to fails closed: it does not know the newer store's rules, so a machine
//! that has not been rebuilt would bypass every one of them. The store's version is the highest stamp in sight, in
//! HEAD, the index and the working tree, so deleting or garbling one copy in the same commit hides nothing. A commit
//! that would leave a stamped store (HEAD has a stamp) with no stamp it can read (the index has none, or one that is
//! no number) is refused too: the store would read as never stamped afterwards. A store behind the CLI only gets the
//! note (`stamp::note`).

use std::fmt;

use crate::version::{CLI_VERSION, STAMP, Stamp};

/// The three copies of the stamp a commit is judged by, each the number it reads as: none when there is no copy, it
/// cannot be read, or it is no number.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stamps {
    /// HEAD's.
    pub head: Option<Stamp>,
    /// The index's: what the commit records.
    pub staged: Option<Stamp>,
    /// The working tree's.
    pub working: Option<Stamp>,
}

impl Stamps {
    /// The store's version as the guard judges it: the highest of the three.
    pub fn visible(&self) -> Option<&Stamp> {
        [&self.head, &self.staged, &self.working].into_iter().flatten().max()
    }
}

/// Why a commit is refused for the store's version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Skew {
    /// The store is stamped newer than this CLI.
    Newer(Stamp),
    /// The commit would drop the stamp HEAD has; `store` is the store's path as the remedy names it.
    DropsStamp { head: Stamp, store: String },
}

impl fmt::Display for Skew {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Skew::Newer(v) => {
                write!(f, "store v{v} is newer than this CLI (v{CLI_VERSION}): rebuild before committing")
            }
            Skew::DropsStamp { head, store } => write!(
                f,
                "{STAMP}: the commit would drop the store's stamp (HEAD has v{head}): restore it (git -C {store} restore \
                 --staged --worktree {STAMP})"
            ),
        }
    }
}

/// The verdicts on a commit whose stamps are `stamps`, in the store at `store` (its path as a remedy names it): a
/// store newer than the CLI, then a dropped stamp; none for a commit the store's version allows.
pub fn verdicts(stamps: &Stamps, store: &str) -> Vec<Skew> {
    let mut found = Vec::new();
    if let Some(v) = stamps.visible().filter(|v| **v > Stamp::of(CLI_VERSION)) {
        found.push(Skew::Newer(v.clone()));
    }
    if let (Some(head), None) = (&stamps.head, &stamps.staged) {
        found.push(Skew::DropsStamp { head: head.clone(), store: store.to_owned() });
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(n: i64) -> Option<Stamp> {
        Some(Stamp::of(n))
    }

    fn stamps(head: Option<Stamp>, staged: Option<Stamp>, working: Option<Stamp>) -> Stamps {
        Stamps { head, staged, working }
    }

    #[test]
    fn the_guard_judges_the_highest_of_head_index_and_working_stamp() {
        for (why, s, want) in [
            ("all current", stamps(v(23), v(23), v(23)), v(23)),
            ("a newer staged stamp", stamps(v(23), v(99), v(23)), v(99)),
            ("a newer working stamp", stamps(v(23), v(23), v(99)), v(99)),
            ("the stamp gone everywhere but HEAD", stamps(v(99), None, None), v(99)),
            ("an unreadable index counts the other two", stamps(v(23), None, v(22)), v(23)),
            ("never stamped", stamps(None, None, None), None),
        ] {
            assert_eq!(s.visible(), want.as_ref(), "{why}");
        }
    }

    #[test]
    fn a_newer_store_is_refused_and_an_older_one_is_not() {
        let said = |s: &Stamps| verdicts(s, "/s").iter().map(ToString::to_string).collect::<Vec<_>>();
        assert_eq!(said(&stamps(v(22), v(22), v(23))), Vec::<String>::new());
        assert_eq!(
            said(&stamps(v(23), v(99), v(23))),
            ["store v99 is newer than this CLI (v23): rebuild before committing"]
        );
    }

    #[test]
    fn a_commit_may_not_drop_a_stamp() {
        let drops = |s: &Stamps| verdicts(s, "/s").iter().any(|k| matches!(k, Skew::DropsStamp { .. }));
        for (why, head, staged, refused) in [
            ("deleted or garbled", v(23), None, true),
            ("kept", v(23), v(23), false),
            ("an older stamp kept", v(23), v(22), false),
            ("never stamped", None, None, false),
        ] {
            assert_eq!(drops(&stamps(head, staged, v(23))), refused, "{why}");
        }
        assert_eq!(
            verdicts(&stamps(v(23), None, v(23)), "/s")[0].to_string(),
            ".pinax-version: the commit would drop the store's stamp (HEAD has v23): restore it (git -C /s restore \
             --staged --worktree .pinax-version)"
        );
    }
}
