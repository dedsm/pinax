//! P1, the pre-push check (brain.py 2953–3081: `GATE_MARK`, `_blob_findings`, `_message_findings`, `_pre_push`).
//!
//! What leaves the machine: for each of git's pre-push lines (`<local ref> <local id> <remote ref> <remote id>`),
//! the commits the remote lacks, from the local id back, less the remote's id when the repository holds it and what
//! any of the remote's remote-tracking branches holds. A deletion sends nothing; only branches are pushed; a locked
//! or plain checkout pushes nothing. Every blob the range brings is ciphertext that decrypts (to something neither
//! ciphertext nor empty), a released form of a fixed file (brain's included: history keeps older forms), or an OpenPGP
//! key file under `.git-crypt/keys/default/0/`, each refusal naming the commit that brought the blob; every commit's
//! message is a generated one (G6). Each refusal is one line starting with the gate's mark.

use std::collections::BTreeMap;

use pinax_encryption::fixed::{is_key_file, is_released, released};
use pinax_encryption::state::CryptState;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::is_ciphertext;

use crate::crypt_rules::{g3_short, is_openpgp};
use crate::message_rules::generated;
use crate::ports::{ObjectId, PushLine, PushRange, PushRangeError, Range};

/// The mark every refusal of the pre-push check starts with.
pub const MARK: &str = "pinax-gate:";

/// The refusals of a push from a store in `state` to `remote` of what git's pre-push `lines` name, each a line
/// starting with the mark, read through `history`; none when the push may go.
pub fn pre_push(state: &CryptState, remote: &str, lines: &[PushLine], history: &dyn PushRange) -> Vec<String> {
    match state {
        CryptState::Unlocked => {}
        CryptState::Locked(_) => {
            return vec![format!("{MARK} store is locked (git-crypt): nothing is pushed from a locked checkout")];
        }
        CryptState::Off | CryptState::Plain => {
            return vec![format!("{MARK} this store is not encrypted: nothing is pushed from it")];
        }
    }
    let mut out = Vec::new();
    for line in lines {
        let (remote_ref, sent) = match line {
            PushLine::Delete => continue, // a deletion sends nothing
            PushLine::Send { remote_ref, local, remote: known } => (remote_ref, Ok((local, known))),
            PushLine::Unreadable { remote_ref, local } => (remote_ref, Err(local)),
        };
        if !remote_ref.is_branch() {
            out.push(format!("{MARK} {remote_ref}: only branches are pushed"));
            continue;
        }
        let found =
            sent.map_err(|local| PushRangeError(format!("{local} is no object id"))).and_then(|(local, known)| {
                let known = known.clone().filter(|id| history.has_object(id));
                let range = Range::Push { tip: local.clone(), known, remote: remote.to_owned() };
                let mut found = blob_findings(&range, history)?;
                found.extend(message_findings(&range, history)?);
                Ok(found)
            });
        match found {
            Ok(found) => out.extend(found.into_iter().map(|f| format!("{MARK} {f}"))),
            Err(e) => out.push(format!("{MARK} {remote_ref}: cannot check what would be pushed: {e}")),
        }
    }
    out
}

/// The blobs of `range` that may not leave, each `<commit> <path>: <why>`, the commit the one that brought it (the
/// range's tip when git cannot say).
pub(crate) fn blob_findings(range: &Range, history: &dyn PushRange) -> Result<Vec<String>, PushRangeError> {
    let blobs = history.blobs(range)?;
    let ids: Vec<ObjectId> = blobs.iter().map(|(id, _)| id.clone()).collect();
    let raw = history.blob_bytes(&ids)?;
    let mut bad: Vec<(ObjectId, RelPath, &str)> = Vec::new();
    let mut encrypted: Vec<(ObjectId, RelPath)> = Vec::new();
    for (id, path) in blobs {
        let data = raw.get(&id).map(Vec::as_slice).unwrap_or_default();
        if !released(&path).is_empty() {
            if !is_released(&path, id.as_str()) {
                bad.push((id, path, "not a released form of this fixed file"));
            }
        } else if is_key_file(&path) && is_openpgp(data) {
            continue;
        } else if is_ciphertext(data) {
            encrypted.push((id, path));
        } else {
            bad.push((id, path, "not ciphertext"));
        }
    }
    for ((id, path), why) in encrypted.iter().zip(history.undecryptable(&encrypted)) {
        if let Some(why) = why {
            bad.push((id.clone(), path.clone(), g3_short(why)));
        }
    }
    let introduced = if bad.is_empty() { BTreeMap::new() } else { history.introduced_by(range) };
    Ok(bad
        .into_iter()
        .map(|(id, path, why)| {
            let commit = introduced.get(&id).map_or_else(|| range.tip(), ToString::to_string);
            format!("{commit} {path}: {why}")
        })
        .collect())
}

/// The commits of `range` whose message is not generated, each `<commit>: …`.
pub(crate) fn message_findings(range: &Range, history: &dyn PushRange) -> Result<Vec<String>, PushRangeError> {
    Ok(history
        .messages(range)?
        .into_iter()
        .filter(|(_, body)| !generated(body))
        .map(|(commit, _)| format!("{commit}: commit message is not generated"))
        .collect())
}

#[cfg(test)]
mod tests {

    use pinax_encryption::state::{Cause, Locked};

    use super::*;
    use crate::ports::{RemoteRef, Undecryptable};

    /// A history in memory that no line may read.
    struct Unread;

    impl PushRange for Unread {
        fn refs(&self) -> Result<Vec<crate::ports::RefName>, PushRangeError> {
            panic!("P1 read the history for a line it decides alone")
        }
        fn has_object(&self, _id: &ObjectId) -> bool {
            panic!("P1 read the history for a line it decides alone")
        }
        fn blobs(&self, _range: &Range) -> Result<Vec<(ObjectId, RelPath)>, PushRangeError> {
            panic!("P1 read the history for a line it decides alone")
        }
        fn blob_bytes(&self, _ids: &[ObjectId]) -> Result<BTreeMap<ObjectId, Vec<u8>>, PushRangeError> {
            panic!("P1 read the history for a line it decides alone")
        }
        fn undecryptable(&self, _blobs: &[(ObjectId, RelPath)]) -> Vec<Option<Undecryptable>> {
            panic!("P1 read the history for a line it decides alone")
        }
        fn introduced_by(&self, _range: &Range) -> BTreeMap<ObjectId, ObjectId> {
            panic!("P1 read the history for a line it decides alone")
        }
        fn messages(&self, _range: &Range) -> Result<Vec<(ObjectId, String)>, PushRangeError> {
            panic!("P1 read the history for a line it decides alone")
        }
    }

    #[test]
    fn each_line_is_decided_before_the_history_is_read() {
        let sha = ObjectId::parse(&"1".repeat(40)).expect("an id");
        let send = |to: &str| PushLine::Send { remote_ref: RemoteRef(to.into()), local: sha.clone(), remote: None };
        let unlocked = |lines: &[PushLine]| pre_push(&CryptState::Unlocked, "origin", lines, &Unread);
        assert_eq!(unlocked(&[PushLine::Delete]), Vec::<String>::new());
        assert_eq!(unlocked(&[send("refs/tags/t1")]), ["pinax-gate: refs/tags/t1: only branches are pushed"]);
        let tag = PushLine::Unreadable { remote_ref: RemoteRef("refs/tags/t2".into()), local: "x".into() };
        assert_eq!(unlocked(&[tag]), ["pinax-gate: refs/tags/t2: only branches are pushed"]);
        let locked = CryptState::Locked(Locked { cause: Cause::NoKey, hooks: true });
        assert_eq!(
            pre_push(&locked, "origin", &[send("refs/heads/main")], &Unread),
            ["pinax-gate: store is locked (git-crypt): nothing is pushed from a locked checkout"]
        );
        assert_eq!(
            pre_push(&CryptState::Plain, "origin", &[], &Unread),
            ["pinax-gate: this store is not encrypted: nothing is pushed from it"]
        );
    }
}
