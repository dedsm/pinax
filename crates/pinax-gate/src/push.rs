//! P1, the pre-push check (brain.py 2953–3081: `GATE_MARK`, `_blob_findings`, `_message_findings`, `_pre_push`).
//!
//! What leaves the machine: for each of git's pre-push lines (`<local ref> <local id> <remote ref> <remote id>`),
//! the commits the remote lacks, from the local id back, less the remote's id when the repository holds it and what
//! any of the remote's remote-tracking branches holds. A deletion sends nothing; only branches are pushed; a locked
//! or plain checkout pushes nothing. Every blob the range brings is ciphertext that decrypts (to something neither
//! ciphertext nor empty), a released form of a fixed file (brain's included: history keeps older forms), or an OpenPGP
//! key file under `.git-crypt/keys/default/0/`, each refusal naming the commit that brought the blob; every commit's
//! message is a generated one (G6). Each refusal is one line starting with the gate's mark.

use pinax_encryption::fixed::is_released;
use pinax_encryption::state::CryptState;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::is_ciphertext;

use crate::crypt_rules::{g3_short, is_key_file, is_openpgp};
use crate::message_rules::generated;
use crate::ports::{ObjectId, PushRange, PushRangeError, Range};

/// The mark every refusal of the pre-push check starts with.
pub const MARK: &str = "pinax-gate:";

/// The refusals of a push from a store in `state` to `remote` of what git's pre-push `lines` name, each a line
/// starting with the mark, read through `history`; none when the push may go.
pub fn pre_push(state: &CryptState, remote: &str, lines: &str, history: &dyn PushRange) -> Vec<String> {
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
    for line in lines.lines() {
        let [_, local, remote_ref, remote_id] = line.split_whitespace().collect::<Vec<_>>()[..] else { continue };
        if local.bytes().all(|b| b == b'0') {
            continue; // a deletion sends nothing
        }
        if !remote_ref.starts_with("refs/heads/") {
            out.push(format!("{MARK} {remote_ref}: only branches are pushed"));
            continue;
        }
        let found = range(local, remote_id, remote, history).and_then(|range| {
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

/// The range a push of `local` sends to `remote`, whose branch is at `remote_id`.
fn range(local: &str, remote_id: &str, remote: &str, history: &dyn PushRange) -> Result<Range, PushRangeError> {
    let tip = ObjectId::parse(local).ok_or_else(|| PushRangeError(format!("{local} is no object id")))?;
    let known = ObjectId::parse(remote_id).filter(|id| !id.is_zero() && history.has_object(id));
    Ok(Range { tip, known, remote: remote.to_owned() })
}

/// The blobs of `range` that may not leave, each `<commit> <path>: <why>`, the commit the one that brought it.
fn blob_findings(range: &Range, history: &dyn PushRange) -> Result<Vec<String>, PushRangeError> {
    let blobs = history.blobs(range)?;
    let ids: Vec<ObjectId> = blobs.iter().map(|(id, _)| id.clone()).collect();
    let raw = history.blob_bytes(&ids)?;
    let mut bad: Vec<(ObjectId, String, &str)> = Vec::new();
    let mut encrypted: Vec<(ObjectId, String)> = Vec::new();
    for (id, path) in blobs {
        let data = raw.get(&id).map(Vec::as_slice).unwrap_or_default();
        let fixed = RelPath::new(&path).ok().filter(|p| !pinax_encryption::fixed::released(p).is_empty());
        if let Some(fixed) = fixed {
            if !is_released(&fixed, id.as_str()) {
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
    Ok(bad
        .into_iter()
        .map(|(id, path, why)| {
            let commit = history.introduced_by(range, &id).unwrap_or_else(|| range.tip.clone());
            format!("{commit} {path}: {why}")
        })
        .collect())
}

/// The commits of `range` whose message is not generated, each `<commit>: …`.
fn message_findings(range: &Range, history: &dyn PushRange) -> Result<Vec<String>, PushRangeError> {
    Ok(history
        .messages(range)?
        .into_iter()
        .filter(|(_, body)| !generated(body))
        .map(|(commit, _)| format!("{commit}: commit message is not generated"))
        .collect())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use pinax_encryption::state::{Cause, Locked};

    use super::*;
    use crate::ports::Undecryptable;

    /// A history in memory that no line may read.
    struct Unread;

    impl PushRange for Unread {
        fn has_object(&self, _id: &ObjectId) -> bool {
            panic!("P1 read the history for a line it decides alone")
        }
        fn blobs(&self, _range: &Range) -> Result<Vec<(ObjectId, String)>, PushRangeError> {
            panic!("P1 read the history for a line it decides alone")
        }
        fn blob_bytes(&self, _ids: &[ObjectId]) -> Result<BTreeMap<ObjectId, Vec<u8>>, PushRangeError> {
            panic!("P1 read the history for a line it decides alone")
        }
        fn undecryptable(&self, _blobs: &[(ObjectId, String)]) -> Vec<Option<Undecryptable>> {
            panic!("P1 read the history for a line it decides alone")
        }
        fn introduced_by(&self, _range: &Range, _id: &ObjectId) -> Option<ObjectId> {
            panic!("P1 read the history for a line it decides alone")
        }
        fn messages(&self, _range: &Range) -> Result<Vec<(ObjectId, String)>, PushRangeError> {
            panic!("P1 read the history for a line it decides alone")
        }
    }

    #[test]
    fn each_line_is_decided_before_the_history_is_read() {
        let (zero, sha) = ("0".repeat(40), "1".repeat(40));
        let deletion = format!("(delete) {zero} refs/heads/side {sha}\n");
        assert_eq!(pre_push(&CryptState::Unlocked, "origin", &deletion, &Unread), Vec::<String>::new());
        let tag = format!("refs/tags/t1 {sha} refs/tags/t1 {zero}\nrefs/heads/main\n");
        assert_eq!(
            pre_push(&CryptState::Unlocked, "origin", &tag, &Unread),
            ["pinax-gate: refs/tags/t1: only branches are pushed"]
        );
        let locked = CryptState::Locked(Locked { cause: Cause::NoKey, hooks: true });
        let main = format!("refs/heads/main {sha} refs/heads/main {zero}\n");
        assert_eq!(
            pre_push(&locked, "origin", &main, &Unread),
            ["pinax-gate: store is locked (git-crypt): nothing is pushed from a locked checkout"]
        );
        assert_eq!(
            pre_push(&CryptState::Plain, "origin", "", &Unread),
            ["pinax-gate: this store is not encrypted: nothing is pushed from it"]
        );
    }
}
