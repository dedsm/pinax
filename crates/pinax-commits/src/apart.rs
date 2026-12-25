use pinax_kernel::message;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::ReadError;

use crate::commit::Store;
use crate::ports::{HeldIndex, HoldError, HoldIndex, Recorded, Stands, Unfinished};
use crate::post_commit::{PUSH_LATER, PushOwed};
use crate::writeset::{checked_blob, generated_files, git_refusal, place};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sides<T> {
    pub committed: T,
    pub file: T,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kept {
    Committed { past_the_index: Option<String>, push: PushOwed },
    InTheFile,
}

#[derive(Clone, Copy, Debug)]
pub struct OnPage<'a> {
    pub path: &'a RelPath,
    pub title: &'a str,
}

const THEN_AGAIN: &str = "Put that right, then try again.";

pub fn right_then_again(refusal: &Refusal) -> Refusal {
    Refusal::new(refusal.code(), format!("{}\n{THEN_AGAIN}", refusal.message().trim_end()))
}

impl Unfinished {
    fn named(self) -> (&'static str, &'static str) {
        match self {
            Unfinished::Merge => ("A merge", "merge"),
            Unfinished::CherryPick => ("A cherry-pick", "cherry-pick"),
            Unfinished::Revert => ("A revert", "revert"),
            Unfinished::Rebase => ("A rebase", "rebase"),
        }
    }
}

fn not_held(error: HoldError) -> Refusal {
    match error {
        HoldError::Taken => Refusal::new(
            RefusalCode::BadValue,
            "Another program is using git in this store: it holds `.git/index.lock`. Let it finish, then try again. If \
             none is running, remove that file.",
        ),
        HoldError::Unfinished(what) => {
            let (named, verb) = what.named();
            let why = format!(
                "{named} is not finished in this store. Finish it, or drop it with `git {verb} --abort`, then try again."
            );
            Refusal::new(RefusalCode::DirtyTree, why)
        }
        HoldError::Git(why) => right_then_again(&Refusal::new(RefusalCode::BadValue, why)),
    }
}

fn is_whole(OnPage { path, title }: OnPage<'_>, held: &dyn HeldIndex) -> Result<(), Refusal> {
    match held.stands(path).map_err(git_refusal)? {
        Stands::Committed => Ok(()),
        Stands::Staged => Err(Refusal::new(
            RefusalCode::ForeignStaged,
            format!(
                "“{title}” is staged: a session is about to save this page, and its commit would take the change back. \
                 Try again once it has."
            ),
        )),
        Stands::Unknown => Err(Refusal::new(
            RefusalCode::BadValue,
            format!("“{title}” was never saved. Run `pinax commit {path}` first, then try again."),
        )),
    }
}

struct Before<'a> {
    store: &'a Store<'a>,
    files: Vec<(RelPath, Option<Vec<u8>>)>,
    wrote: Option<(&'a RelPath, &'a str)>,
}

impl Before<'_> {
    fn of<'a>(paths: impl IntoIterator<Item = RelPath>, store: &'a Store<'a>) -> Result<Before<'a>, Refusal> {
        let read = |path: RelPath| match store.files.read_raw(&path) {
            Ok(bytes) => Ok((path, Some(bytes))),
            Err(ReadError::Missing) => Ok((path, None)),
            Err(error) => Err(Refusal::new(RefusalCode::BadValue, format!("{path}: cannot be read ({error})"))),
        };
        Ok(Before { store, wrote: None, files: paths.into_iter().map(read).collect::<Result<_, _>>()? })
    }

    fn comes_back(&self, refusal: Refusal) -> Refusal {
        let mut stay = Vec::new();
        for (path, was) in &self.files {
            let now = self.store.files.read_raw(path).ok();
            if now == *was {
                continue;
            }
            if self.wrote.is_some_and(|(page, text)| page == path && now.as_deref() != Some(text.as_bytes())) {
                stay.push(format!("{path}: written by another program meanwhile, so it keeps the change"));
                continue;
            }
            let back = match (was, now) {
                (Some(bytes), Some(_)) => self.store.writer.replace(path, bytes),
                (Some(bytes), None) => self.store.writer.write(path, bytes),
                (None, _) => self.store.writer.remove(path),
            };
            stay.extend(back.err().map(|why| format!("{path}: cannot be put back ({why})")));
        }
        if stay.is_empty() {
            return refusal;
        }
        Refusal::new(refusal.code(), format!("{}\n{}", refusal.message(), stay.join("\n")))
    }

    fn index_put_right(&self, page: &RelPath) -> String {
        let is_changed =
            |(path, was): &&(RelPath, Option<Vec<u8>>)| path == page || self.store.files.read_raw(path).ok() != *was;
        let changed: Vec<&str> = self.files.iter().filter(is_changed).map(|(path, _)| path.as_str()).collect();
        format!("run `git reset -q -- {}`", changed.join(" "))
    }
}

fn refused_by_the_gate(recorded: &Recorded) -> Refusal {
    let stdout = String::from_utf8_lossy(&recorded.stdout);
    let said = [recorded.stderr.trim(), stdout.trim()].into_iter().find(|said| !said.is_empty());
    right_then_again(&Refusal::new(RefusalCode::GateFailed, said.unwrap_or("The commit failed.")))
}

// D-055
pub fn commit_apart<E: From<Refusal>>(
    page: OnPage<'_>,
    edit: impl FnOnce(Sides<&str>) -> Result<Sides<Option<String>>, E>,
    store: &Store<'_>,
    index: &dyn HoldIndex,
) -> Result<Option<Kept>, E> {
    let held = index.hold().map_err(not_held)?;
    let path = page.path;
    let file = store.files.read_text(path).map_err(|error| {
        let code = if error == ReadError::Missing { RefusalCode::NotFound } else { RefusalCode::BadValue };
        right_then_again(&Refusal::new(code, format!("{path}: cannot be read ({error})")))
    })?;
    is_whole(page, held.as_ref())?;
    let commit = held.of_the_commit();
    let committed = commit
        .staged_text(path)
        .map_err(git_refusal)?
        .ok_or_else(|| Refusal::new(RefusalCode::BadValue, format!("{path}: git holds no text of it")))?;
    let now = edit(Sides { committed: &committed, file: &file })?;
    let blob = match &now.committed {
        Some(text) => Some(checked_blob(path, text, (store.encrypted)(path), commit)?),
        None => None,
    };
    let generated = generated_files(store.generated);
    let before = Before::of([path.clone()].into_iter().chain(generated.iter().cloned()), store)?;
    let before = Before { wrote: now.file.as_deref().map(|text| (path, text)), ..before };
    if store.files.read_text(path).as_deref() != Ok(file.as_str()) {
        let why = format!("Another program wrote “{}” just now. Try again.", page.title);
        return Err(Refusal::new(RefusalCode::BadValue, why).into());
    }
    if let Some(text) = &now.file {
        store.writer.replace(path, text.as_bytes()).map_err(|why| {
            let why = Refusal::new(RefusalCode::BadValue, format!("{path}: cannot be written ({why})"));
            before.comes_back(right_then_again(&why))
        })?;
    }
    let Some(blob) = blob else { return Ok(now.file.map(|_| Kept::InTheFile)) };
    let recorded = place(&blob, commit).and_then(|()| {
        let message = message::generated([path.as_str()], false).unwrap_or_default();
        held.commit(&message, PUSH_LATER).map_err(git_refusal)
    });
    let refused = match recorded {
        Ok(recorded) if recorded.ok => None,
        Ok(recorded) => Some(refused_by_the_gate(&recorded)),
        Err(refusal) => Some(refusal),
    };
    if let Some(refusal) = refused {
        match held.is_committed(path, &blob.id) {
            Ok(true) => {}
            Ok(false) => return Err(before.comes_back(refusal).into()),
            Err(why) => {
                let unsure = format!(
                    "Git does not say whether it saved the change ({why}), so the page keeps it: {}, then see `git \
                     status`.",
                    before.index_put_right(path)
                );
                return Err(Refusal::new(refusal.code(), format!("{}\n{unsure}", refusal.message())).into());
            }
        }
    }
    let paths: Vec<RelPath> = [path.clone()].into_iter().chain(generated).collect();
    let past_the_index = held
        .follow(&paths)
        .err()
        .map(|why| format!("Git's index does not hold it yet ({why}): {}.", before.index_put_right(path)));
    Ok(Some(Kept::Committed { past_the_index, push: PushOwed(()) }))
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::{MemoryStore, StoreFiles, StoreWriter, WriteError};

    use super::*;
    use crate::ports::{IndexError, MemoryHold, MemoryIndex};

    const COMMITTED: Kept = Kept::Committed { past_the_index: None, push: PushOwed(()) };

    const TITLE: &str = "The mast";

    struct WrittenOver<'a>(&'a MemoryStore);

    impl StoreWriter for WrittenOver<'_> {
        fn write(&self, path: &RelPath, bytes: &[u8]) -> Result<(), WriteError> {
            self.0.write(path, bytes)?;
            self.0.write(path, b"theirs")
        }

        fn remove(&self, path: &RelPath) -> Result<(), WriteError> {
            self.0.remove(path)
        }
    }

    fn path() -> RelPath {
        RelPath::new("projects/a.md").expect("a path")
    }

    fn files() -> MemoryStore {
        MemoryStore::new().with(path(), "file")
    }

    fn index(files: &MemoryStore) -> MemoryIndex<MemoryStore> {
        MemoryIndex::new(&[("projects/a.md", "committed")], files.clone())
    }

    fn run(
        files: &MemoryStore,
        held: &MemoryHold<MemoryStore>,
        to: [Option<&str>; 2],
    ) -> Result<Option<Kept>, Refusal> {
        let store = Store { index: &held.index, files, writer: files, generated: &[], encrypted: &|_| true };
        let edit = |sides: Sides<&str>| {
            assert_eq!(sides, Sides { committed: "committed", file: "file" });
            let [committed, file] = to.map(|text| text.map(str::to_owned));
            Ok(Sides { committed, file })
        };
        commit_apart(OnPage { path: &path(), title: TITLE }, edit, &store, held)
    }

    #[test]
    fn each_side_is_written_with_its_own_text() {
        let files = files();
        let held = MemoryHold::of(index(&files));
        assert_eq!(run(&files, &held, [Some("COMMITTED"), Some("FILE")]), Ok(Some(COMMITTED)));
        assert_eq!(held.index.indexed("projects/a.md").as_deref(), Some("COMMITTED"));
        assert_eq!(files.read_text(&path()).as_deref(), Ok("FILE"));
        assert_eq!(*held.index.commits.borrow(), ["projects: 1 file"]);
        assert!(held.followed.borrow().contains(&path()));
    }

    #[test]
    fn a_side_that_holds_it_already_is_left_and_nothing_to_write_commits_nothing() {
        let files = files();
        let held = MemoryHold::of(index(&files));
        assert_eq!(run(&files, &held, [None, Some("FILE")]), Ok(Some(Kept::InTheFile)));
        assert_eq!(files.read_text(&path()).as_deref(), Ok("FILE"));
        assert!(held.index.commits.borrow().is_empty());
        let files = self::files();
        assert_eq!(run(&files, &MemoryHold::of(index(&files)), [None, None]), Ok(None));
    }

    #[test]
    fn what_stops_a_commit_leaves_the_file_as_it_was() {
        let files = files();
        let both = [Some("COMMITTED"), Some("FILE")];
        let refused = |held: MemoryHold<MemoryStore>| {
            let refusal = run(&files, &held, both).expect_err("refused");
            assert_eq!(files.read_text(&path()).as_deref(), Ok("file"), "{refusal}");
            assert!(held.followed.borrow().is_empty(), "{refusal}");
            (refusal.code(), refusal.message().to_owned())
        };
        let says = refused(MemoryHold::of(index(&files).refused_by_the_gate("parent cycle\n")));
        assert_eq!(says, (RefusalCode::GateFailed, "parent cycle\nPut that right, then try again.".to_owned()));
        assert_eq!(refused(MemoryHold::of(index(&files).with_plain_filter())).0, RefusalCode::PlaintextStaged);
        for (stands, code) in [(Stands::Staged, RefusalCode::ForeignStaged), (Stands::Unknown, RefusalCode::BadValue)] {
            assert_eq!(refused(MemoryHold { stands, ..MemoryHold::of(index(&files)) }).0, code);
        }
        for (error, says) in [
            (HoldError::Taken, "index.lock"),
            (HoldError::Unfinished(Unfinished::CherryPick), "git cherry-pick --abort"),
            (HoldError::Git("no".to_owned()), "no\nPut that right"),
        ] {
            let said = refused(MemoryHold { refuses: Some(error), ..MemoryHold::of(index(&files)) }).1;
            assert!(said.contains(says), "{said}");
        }
    }

    #[test]
    fn what_another_program_writes_meanwhile_is_never_lost() {
        let refused = |writer: &dyn StoreWriter, files: &MemoryStore, at_once: bool| {
            let held = MemoryHold::of(index(files).refused_by_the_gate("no"));
            let store = Store { index: &held.index, files, writer, generated: &[], encrypted: &|_| true };
            let edit = |_: Sides<&str>| -> Result<_, Refusal> {
                if at_once {
                    files.write(&path(), b"theirs").expect("written");
                }
                Ok(Sides { committed: Some("COMMITTED".to_owned()), file: Some("FILE".to_owned()) })
            };
            let refusal =
                commit_apart(OnPage { path: &path(), title: TITLE }, edit, &store, &held).expect_err("refused");
            assert_eq!(files.read_text(&path()).as_deref(), Ok("theirs"), "{refusal}");
            refusal.message().to_owned()
        };
        let files = files();
        assert_eq!(refused(&files, &files, true), "Another program wrote “The mast” just now. Try again.");
        let files = self::files();
        let said = refused(&WrittenOver(&files), &files, false);
        assert!(said.ends_with("written by another program meanwhile, so it keeps the change"), "{said}");
    }

    struct Torn<'a>(&'a MemoryStore);

    impl StoreWriter for Torn<'_> {
        fn write(&self, path: &RelPath, _: &[u8]) -> Result<(), WriteError> {
            self.0.write(path, b"")?;
            Err(WriteError("no space left".to_owned()))
        }

        fn remove(&self, path: &RelPath) -> Result<(), WriteError> {
            self.0.remove(path)
        }

        fn replace(&self, _: &RelPath, _: &[u8]) -> Result<(), WriteError> {
            Err(WriteError("no space left".to_owned()))
        }
    }

    #[test]
    fn a_page_is_replaced_whole_or_not_at_all() {
        let files = files();
        let held = MemoryHold::of(index(&files));
        let store =
            Store { index: &held.index, files: &files, writer: &Torn(&files), generated: &[], encrypted: &|_| true };
        let edit = |_: Sides<&str>| -> Result<_, Refusal> {
            Ok(Sides { committed: Some("COMMITTED".to_owned()), file: Some("FILE".to_owned()) })
        };
        let refusal = commit_apart(OnPage { path: &path(), title: TITLE }, edit, &store, &held).expect_err("refused");
        assert!(refusal.message().contains("cannot be written (no space left)\nPut that right"), "{refusal}");
        assert_eq!(files.read_text(&path()).as_deref(), Ok("file"));
    }

    #[test]
    fn what_git_did_before_it_died_says_what_becomes_of_the_change() {
        let both = [Some("COMMITTED"), Some("FILE")];
        let dying = |files: &MemoryStore, dies| MemoryHold {
            dies: Some(dies),
            ..MemoryHold::of(index(files).refused_by_the_gate("killed"))
        };
        let files = files();
        let made = dying(&files, Ok(true));
        assert_eq!(run(&files, &made, both), Ok(Some(COMMITTED)));
        assert_eq!(files.read_text(&path()).as_deref(), Ok("FILE"));
        assert!(made.followed.borrow().contains(&path()));
        let files = self::files();
        let unsure = dying(&files, Err(IndexError::Git("no HEAD".to_owned())));
        let refusal = run(&files, &unsure, both).expect_err("refused");
        assert!(
            refusal.message().contains("(no HEAD), so the page keeps it: run `git reset -q -- projects/a.md`"),
            "{refusal}"
        );
        assert_eq!(files.read_text(&path()).as_deref(), Ok("FILE"), "what may be saved is not taken back");
    }
}
