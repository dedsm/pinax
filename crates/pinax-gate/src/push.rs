use std::fmt;

use pinax_encryption::fixed::{PASSWORD_FILE, is_key_file, is_released, released};
use pinax_encryption::state::CryptState;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::is_ciphertext;

use crate::crypt_rules::{g3_short, is_openpgp};
use crate::message_rules::generated;
use crate::ports::{Introduced, ObjectId, PushLine, PushRange, PushRangeError, Range, RemoteRef, Undecryptable};

pub const MARK: &str = "pinax-gate:";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unfit {
    NotReleased,
    InTheClear,
    KeyNotLocked,
    Undecryptable(Undecryptable),
}

impl Unfit {
    fn is_readable(self) -> bool {
        matches!(self, Unfit::InTheClear | Unfit::KeyNotLocked)
    }
}

impl fmt::Display for Unfit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Unfit::NotReleased => "not a released form of this fixed file",
            Unfit::InTheClear => "not ciphertext",
            Unfit::KeyNotLocked => "not a key locked with a password",
            Unfit::Undecryptable(why) => g3_short(*why),
        })
    }
}

pub type IsLockedKey<'a> = &'a dyn Fn(&[u8]) -> bool;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Readable {
    from: String,
    sent_to: RemoteRef,
    since: Introduced,
    has_a_key_not_locked: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Refused {
    pub findings: Vec<String>,
    pub readable: Option<Readable>,
}

impl From<String> for Refused {
    fn from(finding: String) -> Refused {
        Refused { findings: vec![finding], readable: None }
    }
}

impl Refused {
    pub fn way_back(&self, store: &str, checked_out: Option<&str>) -> Vec<String> {
        let Some(Readable { from, sent_to, since, has_a_key_not_locked }) = &self.readable else { return Vec::new() };
        let Introduced { commit, is_of_the_first_commit, .. } = since;
        let nothing_was_sent =
            format!("{MARK} nothing was sent: from {commit} on, this computer alone keeps it, readable");
        if from != "HEAD" && checked_out.map(|branch| format!("refs/heads/{branch}")).as_ref() != Some(from) {
            let here = checked_out.map_or_else(
                || "no branch is checked out here".to_owned(),
                |branch| {
                    format!(
                        "the branch checked out here is `{branch}`: send that one alone, with \
                         `git -C {store} push origin {branch}`"
                    )
                },
            );
            return vec![nothing_was_sent, format!("{MARK} these commits of {from} were for {sent_to}, and {here}")];
        }
        let takes_back = if *is_of_the_first_commit {
            format!("git -C {store} update-ref -d HEAD")
        } else {
            format!("git -C {store} reset {commit}~1")
        };
        let mut back = vec![
            nothing_was_sent,
            format!(
                "{MARK} put the encryption right (`pinax encrypt --status` says what is wrong), take the commits back \
                 with `{takes_back}`, then make them again with `pinax commit <paths>`"
            ),
        ];
        if *has_a_key_not_locked {
            back.push(format!(
                "{MARK} {PASSWORD_FILE} is no locked key: once they are taken back, lock it with `pinax encrypt \
                 --password`, or delete that file, before you make them again"
            ));
        }
        back
    }
}

pub fn pre_push(
    state: &CryptState,
    remote: &str,
    lines: &[PushLine],
    history: &dyn PushRange,
    is_locked_key: IsLockedKey<'_>,
) -> Refused {
    match state {
        CryptState::Unlocked => {}
        CryptState::Locked(_) => {
            return format!("{MARK} store is locked (git-crypt): nothing is pushed from a locked checkout").into();
        }
        CryptState::Off | CryptState::Plain => {
            return format!("{MARK} this store is not encrypted: nothing is pushed from it").into();
        }
    }
    let mut out = Refused::default();
    for line in lines {
        let (from, remote_ref, sent) = match line {
            PushLine::Delete => continue,
            PushLine::Send { from, remote_ref, local, remote: known } => {
                (from.as_str(), remote_ref, Ok((local, known)))
            }
            PushLine::Unreadable { remote_ref, local } => ("", remote_ref, Err(local)),
        };
        if !remote_ref.is_branch() {
            out.findings.push(format!("{MARK} {remote_ref}: only branches are pushed"));
            continue;
        }
        let found =
            sent.map_err(|local| PushRangeError(format!("{local} is no object id"))).and_then(|(local, known)| {
                let range = Range::Push { tip: local.clone(), known: known.clone(), remote: remote.to_owned() };
                let mut found = blob_findings(&range, history, is_locked_key)?;
                found.said.extend(message_findings(&range, history)?);
                Ok(found)
            });
        match found {
            Ok(found) => {
                out.findings.extend(found.said.into_iter().map(|f| format!("{MARK} {f}")));
                out.readable = out.readable.or_else(|| {
                    let since = found.in_the_clear_since?;
                    let has_a_key_not_locked = found.has_a_key_not_locked;
                    Some(Readable { from: from.to_owned(), sent_to: remote_ref.clone(), since, has_a_key_not_locked })
                });
            }
            Err(e) => out.findings.push(format!("{MARK} {remote_ref}: cannot check what would be pushed: {e}")),
        }
    }
    out
}

#[derive(Default)]
pub(crate) struct Found {
    pub(crate) said: Vec<String>,
    in_the_clear_since: Option<Introduced>,
    has_a_key_not_locked: bool,
}

pub(crate) fn blob_findings(
    range: &Range,
    history: &dyn PushRange,
    is_locked_key: IsLockedKey<'_>,
) -> Result<Found, PushRangeError> {
    let blobs = history.blobs(range)?;
    let ids: Vec<ObjectId> = blobs.iter().map(|(id, _)| id.clone()).collect();
    let raw = history.blob_bytes(&ids)?;
    let mut bad: Vec<(ObjectId, RelPath, Unfit)> = Vec::new();
    let mut encrypted: Vec<(ObjectId, RelPath)> = Vec::new();
    for (id, path) in blobs {
        let data = raw.get(&id).map(Vec::as_slice).unwrap_or_default();
        if !released(&path).is_empty() {
            if !is_released(&path, id.as_str()) {
                bad.push((id, path, Unfit::NotReleased));
            }
        } else if path == PASSWORD_FILE {
            if !is_locked_key(data) {
                bad.push((id, path, Unfit::KeyNotLocked));
            }
        } else if is_key_file(&path) && is_openpgp(data) {
            continue;
        } else if is_ciphertext(data) {
            encrypted.push((id, path));
        } else {
            bad.push((id, path, Unfit::InTheClear));
        }
    }
    for ((id, path), why) in encrypted.iter().zip(history.undecryptable(&encrypted)) {
        if let Some(why) = why {
            bad.push((id.clone(), path.clone(), Unfit::Undecryptable(why)));
        }
    }
    if bad.is_empty() {
        return Ok(Found::default());
    }
    let introduced = history.introduced_by(range);
    let is_clear = |blob: &ObjectId| bad.iter().any(|(id, _, why)| id == blob && why.is_readable());
    let in_the_clear_since = introduced.iter().find(|one| is_clear(&one.blob)).cloned();
    let commit_of = |id: &ObjectId| introduced.iter().find(|one| one.blob == *id).map(|one| one.commit.to_string());
    let said = |(id, path, why): &(ObjectId, RelPath, Unfit)| {
        format!("{} {path}: {why}", commit_of(id).unwrap_or_else(|| range.tip()))
    };
    let has_a_key_not_locked = bad.iter().any(|(_, _, why)| *why == Unfit::KeyNotLocked);
    Ok(Found { said: bad.iter().map(said).collect(), in_the_clear_since, has_a_key_not_locked })
}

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
    use std::collections::BTreeMap;

    use pinax_encryption::state::{Cause, Locked, Ways};

    use super::*;
    use crate::ports::{RemoteRef, Undecryptable};

    struct Unread;

    impl PushRange for Unread {
        fn refs(&self) -> Result<Vec<crate::ports::RefName>, PushRangeError> {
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
        fn introduced_by(&self, _range: &Range) -> Vec<Introduced> {
            panic!("P1 read the history for a line it decides alone")
        }
        fn messages(&self, _range: &Range) -> Result<Vec<(ObjectId, String)>, PushRangeError> {
            panic!("P1 read the history for a line it decides alone")
        }
    }

    #[test]
    fn each_line_is_decided_before_the_history_is_read() {
        let sha = ObjectId::parse(&"1".repeat(40)).expect("an id");
        let send = |to: &str| PushLine::Send {
            from: to.into(),
            remote_ref: RemoteRef(to.into()),
            local: sha.clone(),
            remote: None,
        };
        let unlocked =
            |lines: &[PushLine]| pre_push(&CryptState::Unlocked, "origin", lines, &Unread, &|_| false).findings;
        assert_eq!(unlocked(&[PushLine::Delete]), Vec::<String>::new());
        assert_eq!(unlocked(&[send("refs/tags/t1")]), ["pinax-gate: refs/tags/t1: only branches are pushed"]);
        let tag = PushLine::Unreadable { remote_ref: RemoteRef("refs/tags/t2".into()), local: "x".into() };
        assert_eq!(unlocked(&[tag]), ["pinax-gate: refs/tags/t2: only branches are pushed"]);
        let locked = CryptState::Locked(Locked { cause: Cause::NoKey(Ways::default()), hooks: true });
        assert_eq!(
            pre_push(&locked, "origin", &[send("refs/heads/main")], &Unread, &|_| false).findings,
            ["pinax-gate: store is locked (git-crypt): nothing is pushed from a locked checkout"]
        );
        assert_eq!(
            pre_push(&CryptState::Plain, "origin", &[], &Unread, &|_| false).findings,
            ["pinax-gate: this store is not encrypted: nothing is pushed from it"]
        );
    }
}
