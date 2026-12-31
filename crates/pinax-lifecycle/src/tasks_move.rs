use std::collections::BTreeSet;
use std::io::{self, Write};

use pinax_encryption::state::CryptState;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::is_ciphertext;
use pinax_tasks::ports::{Place, TASKS};

use crate::ports::{Beyond, Branch, NotJoined, OnOrigin, TasksBranch};
use crate::sync_plan::OLDEST;
use crate::version::{Stamp, StoreVersion};

// D-098
pub const MOVED_AT: i64 = 24;

pub const TASKS_BRANCH: &str = "pinax-tasks";

const WAIT: &str = "the tasks wait to be moved into the store";

pub fn wait(version: &StoreVersion, branch: &dyn TasksBranch) -> bool {
    match version {
        StoreVersion::Stamped(stamp) => (Stamp::of(OLDEST)..Stamp::of(MOVED_AT)).contains(stamp),
        StoreVersion::Unstamped => {
            branch.is_here() && !branch.moved_in(Branch::Here).is_ok_and(|moved| !moved.is_empty())
        }
        StoreVersion::Locked => false,
    }
}

pub fn are_to_move(version: &StoreVersion, branch: &dyn TasksBranch) -> bool {
    wait(version, branch) && branch.is_here()
}

pub fn may_stamp(version: &StoreVersion, branch: &dyn TasksBranch) -> Result<(), Refusal> {
    if are_to_move(version, branch) {
        let why = format!("{WAIT}: run `pinax sync` first, which moves them");
        return Err(Refusal::new(RefusalCode::VersionSkew, why));
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moving {
    pub(crate) files: Vec<(RelPath, Vec<u8>)>,
    pub(crate) tips: Vec<String>,
}

fn stops(code: RefusalCode, why: impl Into<String>) -> Refusal {
    Refusal::new(code, format!("{}\nNothing is changed, and {WAIT}.", why.into()))
}

fn failed(why: String) -> Refusal {
    stops(RefusalCode::BadValue, why)
}

fn placed(rel: &str) -> Result<Place, Refusal> {
    Place::parse(rel).ok_or_else(|| {
        failed(format!(
            "`{TASKS_BRANCH}` holds {rel}, which is no task: take it off that branch, then run `pinax sync`"
        ))
    })
}

impl Moving {
    pub(crate) fn of(branch: &dyn TasksBranch, there: &[RelPath]) -> Result<Moving, Refusal> {
        if let Some(unsaved) = branch.unsaved().map_err(failed)? {
            return Err(stops(RefusalCode::DirtyTree, unsaved));
        }
        branch.look_at_origin();
        let joined = branch.joined().map_err(|why| match why {
            NotJoined::Git(why) => failed(why),
            NotJoined::Both { files, shows } => failed(format!(
                "`{TASKS_BRANCH}` here and on origin cannot be joined: {} changed on both. `{shows}` shows what each \
                 did: keep one of the two with git, then run `pinax sync`",
                files.join(", ")
            )),
        })?;
        if let Some(theirs) = there.first() {
            let why = format!("{theirs} is in the store already, where the tasks go: move it, then run `pinax sync`");
            return Err(failed(why));
        }
        let mut ids = BTreeSet::new();
        let mut files = Vec::new();
        for (rel, bytes) in joined.files {
            let place = placed(&rel)?;
            if is_ciphertext(&bytes) {
                return Err(failed(format!("{place} is still ciphertext on `{TASKS_BRANCH}`")));
            }
            files.push((place.path(), bytes));
            if !ids.insert(place.id.clone()) {
                let why = format!("{} is on `{TASKS_BRANCH}` twice, open and done: take one away", place.id);
                return Err(failed(why));
            }
        }
        Ok(Moving { files, tips: joined.tips })
    }

    pub(crate) fn is_whole(
        &self,
        tracked: &[RelPath],
        holds: impl Fn(&RelPath, &[u8]) -> Result<bool, Refusal>,
    ) -> Result<(), Refusal> {
        let folder = format!("{TASKS}/");
        let there: BTreeSet<&RelPath> = tracked.iter().filter(|path| path.as_str().starts_with(&folder)).collect();
        for (path, bytes) in &self.files {
            if !there.contains(path) || !holds(path, bytes)? {
                return Err(Refusal::new(
                    RefusalCode::BadValue,
                    format!(
                        "{path} is not what it was on `{TASKS_BRANCH}`: another program changed it, or took it away"
                    ),
                ));
            }
        }
        let own: BTreeSet<&RelPath> = self.files.iter().map(|(path, _)| path).collect();
        there.difference(&own).next().map_or(Ok(()), |theirs| {
            Err(Refusal::new(RefusalCode::BadValue, format!("{theirs} came into the store while the tasks were moved")))
        })
    }
}

pub fn takes_in_a_move_made_elsewhere(branch: &dyn TasksBranch) -> Result<bool, Refusal> {
    if branch.look_at_origin() == OnOrigin::NotReached || branch.moved_in(Branch::OnOrigin).map_err(failed)?.is_empty()
    {
        return Ok(false);
    }
    branch.take_in().map_err(|why| {
        let first = why.lines().next().unwrap_or_default().to_owned();
        failed(format!(
            "the tasks were moved on another computer, and what it sent cannot be taken in here ({first}): `git pull \
             --rebase` in the store says why; put that right, then run `pinax sync`"
        ))
    })?;
    Ok(true)
}

fn still(why: String) -> Refusal {
    Refusal::new(RefusalCode::BadValue, format!("the tasks are still readable here: {why}"))
}

pub fn locked<T>(
    state: &CryptState,
    branch: &dyn TasksBranch,
    lock: impl FnOnce(&dyn Fn() -> Result<(), Refusal>) -> Result<T, Refusal>,
) -> Result<T, Refusal> {
    if *state == CryptState::Unlocked
        && let Some(unsaved) = branch.unsaved().map_err(still)?
    {
        return Err(Refusal::new(RefusalCode::DirtyTree, unsaved));
    }
    let goes = || branch.take_folder_away().map_err(still);
    if matches!(state, CryptState::Locked(_)) {
        goes()?;
    }
    lock(&goes)
}

pub(crate) fn settles(
    branch: &dyn TasksBranch,
    sends: &dyn Fn(&mut dyn Write),
    notes: &mut dyn Write,
) -> io::Result<()> {
    if !branch.is_here() {
        return Ok(());
    }
    if let Err(why) = settled(branch, sends, notes) {
        writeln!(notes, "pinax: `{TASKS_BRANCH}` is left as it is, and the next `pinax sync` looks again: {why}")?;
    }
    Ok(())
}

fn settled(branch: &dyn TasksBranch, sends: &dyn Fn(&mut dyn Write), notes: &mut dyn Write) -> Result<(), String> {
    let said = |why: io::Error| why.to_string();
    let on_origin = branch.look_at_origin();
    let moved = branch.moved_in(Branch::Here)?;
    let mut left = Vec::new();
    let unsaved = branch.unsaved()?;
    if let Some(unsaved) = &unsaved {
        writeln!(notes, "pinax: {}\nThat folder is left, and `{TASKS_BRANCH}` with it.", unsaved.trim_end())
            .map_err(said)?;
    } else {
        branch.take_folder_away()?;
        match branch.beyond(&[Branch::Here], &moved)?.changes {
            0 => branch.delete(Branch::Here)?,
            _ => left.push(Branch::Here),
        }
    }
    match on_origin {
        OnOrigin::There if branch.beyond(&[Branch::OnOrigin], &moved)?.changes > 0 => left.push(Branch::OnOrigin),
        OnOrigin::There => {
            let is_sent = || Ok::<_, String>(is_within(&moved, &branch.moved_in(Branch::OnOrigin)?));
            if !is_sent()? {
                sends(notes);
            }
            if is_sent()? {
                branch.delete(Branch::OnOrigin)?;
            }
        }
        OnOrigin::Gone if unsaved.is_none() && left.is_empty() => branch.forget_origin()?,
        OnOrigin::Gone | OnOrigin::NotReached => {}
    }
    if !left.is_empty() {
        let Beyond { changes, is_known, shows } = branch.beyond(&left, &moved)?;
        let on = if left.contains(&Branch::OnOrigin) { " on origin" } else { "" };
        let why = if is_known {
            format!(
                "holds {changes} change(s) of tasks that the move did not have, so it is left: `{shows}` shows them"
            )
        } else {
            format!(
                "is left: what was moved is not here, so what it holds beyond that cannot be told. `{shows}` shows it, \
                 and it may be tasks that were never moved. The next `pinax sync` looks again"
            )
        };
        writeln!(notes, "pinax: `{TASKS_BRANCH}`{on} {why}").map_err(said)?;
    }
    Ok(())
}

fn is_within(moved: &[String], there: &[String]) -> bool {
    !moved.is_empty() && moved.iter().all(|tip| there.contains(tip))
}

#[cfg(test)]
pub(crate) mod tests {
    use std::cell::{Cell, RefCell};

    use pinax_encryption::state::{Cause, Locked, Ways};

    use super::*;
    use crate::ports::Joined;

    pub(crate) const HERE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    pub(crate) const ORIGINS: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    #[derive(Default)]
    pub(crate) struct MemoryBranch {
        joined: Joined,
        on_origin: Option<OnOrigin>,
        unsaved: Option<&'static str>,
        beyond: Vec<(Branch, usize)>,
        is_sent: Cell<bool>,
        is_unknown: bool,
        did: RefCell<Vec<String>>,
    }

    impl MemoryBranch {
        pub(crate) fn with(files: &[(&str, &str)]) -> MemoryBranch {
            let files = files.iter().map(|(rel, text)| ((*rel).to_owned(), text.as_bytes().to_vec())).collect();
            let tips = vec![HERE.to_owned(), ORIGINS.to_owned()];
            MemoryBranch { joined: Joined { files, tips }, ..MemoryBranch::default() }
        }

        pub(crate) fn did(&self) -> Vec<String> {
            self.did.borrow().clone()
        }

        fn does(&self, what: String) -> Result<(), String> {
            self.did.borrow_mut().push(what);
            Ok(())
        }
    }

    impl TasksBranch for MemoryBranch {
        fn is_here(&self) -> bool {
            self.on_origin.is_some()
        }

        fn look_at_origin(&self) -> OnOrigin {
            self.on_origin.unwrap_or(OnOrigin::Gone)
        }

        fn unsaved(&self) -> Result<Option<String>, String> {
            Ok(self.unsaved.map(str::to_owned))
        }

        fn joined(&self) -> Result<Joined, NotJoined> {
            Ok(self.joined.clone())
        }

        fn moved_in(&self, branch: Branch) -> Result<Vec<String>, String> {
            let has_it = branch == Branch::Here || self.is_sent.get();
            Ok(if has_it { self.joined.tips.clone() } else { Vec::new() })
        }

        fn take_in(&self) -> Result<(), String> {
            self.does("take in".to_owned())
        }

        fn beyond(&self, branches: &[Branch], _: &[String]) -> Result<Beyond, String> {
            let changes = self.beyond.iter().filter(|(branch, _)| branches.contains(branch)).map(|(_, n)| n).sum();
            Ok(Beyond { changes, is_known: !self.is_unknown, shows: format!("git log of {}", branches.len()) })
        }

        fn take_folder_away(&self) -> Result<(), String> {
            self.does("folder".to_owned())
        }

        fn delete(&self, branch: Branch) -> Result<(), String> {
            self.does(format!("delete {branch:?}"))
        }

        fn forget_origin(&self) -> Result<(), String> {
            self.does("forget".to_owned())
        }
    }

    fn settle(branch: &MemoryBranch, sending_sends: bool) -> (Vec<String>, String) {
        let mut notes = Vec::new();
        let sends = |_: &mut dyn Write| {
            branch.does("send".to_owned()).expect("noted");
            branch.is_sent.set(sending_sends);
        };
        settles(branch, &sends, &mut notes).expect("settled");
        (branch.did(), String::from_utf8(notes).expect("UTF-8"))
    }

    fn on(on_origin: OnOrigin) -> MemoryBranch {
        MemoryBranch { on_origin: Some(on_origin), ..MemoryBranch::with(&[]) }
    }

    #[test]
    fn origin_s_branch_goes_only_once_the_move_is_on_origin() {
        let sent = MemoryBranch { is_sent: Cell::new(true), ..on(OnOrigin::There) };
        assert_eq!(settle(&sent, false).0, ["folder", "delete Here", "delete OnOrigin"]);
        assert_eq!(settle(&on(OnOrigin::There), true).0, ["folder", "delete Here", "send", "delete OnOrigin"]);
        assert_eq!(settle(&on(OnOrigin::There), false).0, ["folder", "delete Here", "send"]);
        assert_eq!(settle(&on(OnOrigin::NotReached), true).0, ["folder", "delete Here"]);
        assert_eq!(settle(&on(OnOrigin::Gone), true).0, ["folder", "delete Here", "forget"]);
    }

    #[test]
    fn a_branch_that_holds_what_the_move_did_not_have_is_left_and_told_once() {
        let beyond = vec![(Branch::Here, 1), (Branch::OnOrigin, 2)];
        let (did, notes) = settle(&MemoryBranch { beyond, ..on(OnOrigin::There) }, true);
        assert_eq!(did, ["folder"]);
        assert_eq!(notes.matches("3 change(s) of tasks that the move did not have").count(), 1, "{notes}");
    }

    #[test]
    fn what_cannot_be_compared_with_the_move_is_left_and_not_counted() {
        let beyond = vec![(Branch::Here, 3)];
        let (did, notes) = settle(&MemoryBranch { beyond, is_unknown: true, ..on(OnOrigin::NotReached) }, true);
        assert_eq!(did, ["folder"]);
        assert!(notes.contains("cannot be told") && !notes.contains("change(s)"), "{notes}");
    }

    #[test]
    fn the_folder_goes_after_a_lock_and_never_with_one_that_is_refused() {
        let branch = on(OnOrigin::Gone);
        type Goes<'g> = &'g dyn Fn() -> Result<(), Refusal>;
        let refused = |_: Goes<'_>| Err::<(), _>(Refusal::new(RefusalCode::BadValue, "no"));
        assert!(locked(&CryptState::Unlocked, &branch, refused).is_err());
        assert_eq!(branch.did(), Vec::<String>::new());
        let lock = |goes: Goes<'_>| branch.does("lock".to_owned()).map_err(still).and_then(|()| goes());
        assert_eq!(locked(&CryptState::Unlocked, &branch, lock), Ok(()));
        assert_eq!(branch.did(), ["lock", "folder"]);
        let shut = CryptState::Locked(Locked { cause: Cause::NoKey(Ways::default()), hooks: true });
        assert!(locked(&shut, &branch, refused).is_err());
        assert_eq!(branch.did(), ["lock", "folder", "folder"], "a store git-crypt locked has none left");
    }

    #[test]
    fn a_folder_changed_by_hand_keeps_its_branch() {
        let (did, notes) = settle(&MemoryBranch { unsaved: Some("theirs"), ..on(OnOrigin::Gone) }, true);
        assert_eq!((did, notes.contains("theirs")), (Vec::new(), true));
    }

    #[test]
    fn what_cannot_be_moved_whole_is_no_move() {
        let stops = |branch: &MemoryBranch, there: &[RelPath]| {
            Moving::of(branch, there).expect_err("stopped").message().to_owned()
        };
        let task = [("open/a-1.toml", "text = \"a\"\n")];
        let theirs = [RelPath::new("tasks/x").expect("a path")];
        assert!(stops(&MemoryBranch::with(&task), &theirs).contains("tasks/x"));
        assert!(stops(&MemoryBranch::with(&[("notes.md", "")]), &[]).contains("notes.md"));
        assert!(stops(&MemoryBranch::with(&[task[0], ("done/a-1.toml", "")]), &[]).contains("twice"));
        assert!(stops(&MemoryBranch::with(&[("open/a-1.toml", "\0GITCRYPT\0x")]), &[]).contains("ciphertext"));
        assert!(stops(&MemoryBranch { unsaved: Some("theirs"), ..MemoryBranch::with(&task) }, &[]).contains("theirs"));
        assert!(Moving::of(&MemoryBranch::with(&task), &[]).is_ok());
    }
}
