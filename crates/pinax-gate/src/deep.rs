//! The deep findings over history (brain.py 3084–3106 `_deep_findings`, 13249–13258 `_deep_unavailable`), which
//! `pinax encrypt --deep` shows: P1's blob check over every local ref (refs/stash and refs/notes/* included), its
//! message check over branches and remote-tracking refs, then G5. One walk per ref, in git's order, leaving out what
//! the refs before it reach, so each finding names the ref it came from; the message walk leaves out only what the
//! branches and remote-tracking refs before it reach. A ref that cannot be read is a finding, and so is a store whose
//! history cannot be checked here (locked, or no repository): never a clean check it did not make.

use pinax_encryption::state::CryptState;

use crate::crypt_rules::attribute_sources;
use crate::ports::{AttributeSources, PushRange, Range};
use crate::push::{MARK, blob_findings, message_findings};

/// The deep findings of the store at `store` in `state`, each a line starting with the mark: the history read
/// through `history`, then G5 on `sources` (and GIT_ATTR_SOURCE when `attr_source_set`). None: a clean check.
pub fn deep(
    state: &CryptState,
    store: &str,
    history: &dyn PushRange,
    sources: impl FnOnce() -> AttributeSources,
    attr_source_set: bool,
) -> Vec<String> {
    match state {
        CryptState::Locked(_) => {
            return vec![format!("{MARK} store is locked (git-crypt): the history cannot be decrypted here")];
        }
        CryptState::Off => {
            return vec![format!("{MARK} {store} is not a git repository: there is no history to check")];
        }
        CryptState::Plain | CryptState::Unlocked => {}
    }
    let refs = match history.refs() {
        Ok(refs) => refs,
        Err(e) => return vec![format!("{MARK} cannot list the refs: {e}")],
    };
    let mut out = Vec::new();
    let (mut walked, mut messages_walked) = (Vec::new(), Vec::new());
    for reference in refs {
        let blobs = Range::Reach { reference: reference.clone(), walked: walked.clone() };
        let found = blob_findings(&blobs, history).and_then(|mut found| {
            if reference.holds_messages() {
                let range = Range::Reach { reference: reference.clone(), walked: messages_walked.clone() };
                found.extend(message_findings(&range, history)?);
                messages_walked.push(reference.clone());
            }
            Ok(found)
        });
        match found {
            Ok(found) => out.extend(found.into_iter().map(|f| format!("{MARK} {reference}: {f}"))),
            Err(e) => out.push(format!("{MARK} {reference}: cannot be read: {e}")),
        }
        walked.push(reference);
    }
    out.extend(attribute_sources(&sources(), attr_source_set).into_iter().map(|f| format!("{MARK} {}", f.message)));
    out
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use pinax_encryption::state::{Cause, Locked};
    use pinax_kernel::relpath::RelPath;

    use super::*;
    use crate::ports::{InfoAttributes, ObjectId, PushRangeError, RefName, Undecryptable};

    fn no_sources() -> AttributeSources {
        AttributeSources {
            index: Ok(Vec::new()),
            untracked: Ok(Vec::new()),
            info: Ok(InfoAttributes { path: "/s/.git/info/attributes".into(), text: Ok(None) }),
            attr_tree: Ok(None),
        }
    }

    /// A history whose every ref reaches nothing, keeping each range it was asked for.
    struct Empty {
        refs: Vec<&'static str>,
        asked: RefCell<Vec<(String, Vec<String>, &'static str)>>,
    }

    impl Empty {
        fn ask(&self, range: &Range, what: &'static str) {
            let Range::Reach { reference, walked } = range else { panic!("a push range") };
            let walked = walked.iter().map(ToString::to_string).collect();
            self.asked.borrow_mut().push((reference.to_string(), walked, what));
        }
    }

    impl PushRange for Empty {
        fn refs(&self) -> Result<Vec<RefName>, PushRangeError> {
            Ok(self.refs.iter().map(|r| RefName::parse(r).expect("a ref")).collect())
        }
        fn has_object(&self, _id: &ObjectId) -> bool {
            true
        }
        fn blobs(&self, range: &Range) -> Result<Vec<(ObjectId, RelPath)>, PushRangeError> {
            self.ask(range, "blobs");
            Ok(Vec::new())
        }
        fn blob_bytes(&self, _ids: &[ObjectId]) -> Result<BTreeMap<ObjectId, Vec<u8>>, PushRangeError> {
            Ok(BTreeMap::new())
        }
        fn undecryptable(&self, _blobs: &[(ObjectId, RelPath)]) -> Vec<Option<Undecryptable>> {
            Vec::new()
        }
        fn introduced_by(&self, _range: &Range) -> BTreeMap<ObjectId, ObjectId> {
            BTreeMap::new()
        }
        fn messages(&self, range: &Range) -> Result<Vec<(ObjectId, String)>, PushRangeError> {
            self.ask(range, "messages");
            Ok(Vec::new())
        }
    }

    #[test]
    fn each_ref_is_walked_past_the_refs_before_it_and_messages_only_on_branches() {
        let history = Empty {
            refs: vec!["refs/heads/main", "refs/stash", "refs/remotes/origin/main"],
            asked: RefCell::default(),
        };
        assert_eq!(deep(&CryptState::Unlocked, "/s", &history, no_sources, false), Vec::<String>::new());
        let s = |v: &[&str]| v.iter().map(ToString::to_string).collect::<Vec<_>>();
        assert_eq!(
            history.asked.into_inner(),
            [
                ("refs/heads/main".to_owned(), s(&[]), "blobs"),
                ("refs/heads/main".to_owned(), s(&[]), "messages"),
                ("refs/stash".to_owned(), s(&["refs/heads/main"]), "blobs"),
                ("refs/remotes/origin/main".to_owned(), s(&["refs/heads/main", "refs/stash"]), "blobs"),
                ("refs/remotes/origin/main".to_owned(), s(&["refs/heads/main"]), "messages"),
            ]
        );
    }

    #[test]
    fn a_store_that_cannot_be_checked_here_is_a_finding_of_its_own() {
        let history = Empty { refs: vec!["refs/heads/main"], asked: RefCell::default() };
        let locked = CryptState::Locked(Locked { cause: Cause::NoKey, hooks: true });
        assert_eq!(
            deep(&locked, "/s", &history, no_sources, false),
            ["pinax-gate: store is locked (git-crypt): the history cannot be decrypted here"]
        );
        assert_eq!(
            deep(&CryptState::Off, "/s", &history, no_sources, false),
            ["pinax-gate: /s is not a git repository: there is no history to check"]
        );
        assert!(history.asked.into_inner().is_empty(), "no history read");
    }
}
