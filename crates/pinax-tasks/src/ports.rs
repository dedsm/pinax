use std::fmt;

use pinax_kernel::relpath::RelPath;

use crate::task::Unread;

// D-098
pub const TASKS: &str = "tasks";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, strum::IntoStaticStr)]
#[strum(serialize_all = "lowercase")]
pub enum Folder {
    Open,
    Done,
}

impl fmt::Display for Folder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.into())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    pub folder: Folder,
    pub id: String,
}

pub const SUFFIX: &str = ".toml";

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}{SUFFIX}", self.folder, self.id)
    }
}

impl Place {
    pub fn parse(rel: &str) -> Option<Place> {
        let (folder, name) = rel.split_once('/')?;
        let folder = [Folder::Open, Folder::Done].into_iter().find(|one| one.to_string() == folder)?;
        let id = name.strip_suffix(SUFFIX).filter(|id| !id.is_empty() && !id.contains('/'))?;
        Some(Place { folder, id: id.to_owned() })
    }

    pub fn path(&self) -> RelPath {
        RelPath::new(&format!("{TASKS}/{self}")).expect("a task's file is at a path of the store")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEdit {
    pub place: Place,
    pub text: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastChange(pub usize);

impl LastChange {
    pub(crate) fn and_one_more(self) -> LastChange {
        LastChange(self.0 + 1)
    }
}

pub trait Tasks {
    fn ids(&self, folder: Folder) -> Result<Vec<String>, Unread>;

    fn text(&self, place: &Place) -> Result<String, Unread>;

    fn put_back(&self, place: &Place) -> String;

    fn last_change(&self, place: &Place) -> Result<LastChange, Unread>;
}

#[cfg(test)]
pub(crate) mod memory {
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;

    use super::*;
    use crate::change::Planned;

    #[derive(Default)]
    pub(crate) struct MemoryTasks {
        pub(crate) files: RefCell<BTreeMap<Place, (String, LastChange)>>,
        commits: Cell<usize>,
        pub(crate) reads: Cell<usize>,
        pub(crate) forgets: Cell<bool>,
    }

    impl MemoryTasks {
        pub(crate) fn holds(&self, folder: Folder, id: &str, text: &str) {
            let place = Place { folder, id: id.to_owned() };
            self.files.borrow_mut().insert(place, (text.to_owned(), LastChange(0)));
        }

        pub(crate) fn commits(&self) -> usize {
            self.commits.get()
        }

        pub(crate) fn keep<T>(&self, planned: Planned<T>) -> T {
            let Planned { files, then } = planned;
            self.commits.set(self.commits.get() + usize::from(!files.is_empty()));
            for FileEdit { place, text } in files {
                let before = self.last_change(&place).map_or(0, |LastChange(before)| before);
                match text {
                    Some(text) => self.files.borrow_mut().insert(place, (text, LastChange(before + 1))),
                    None => self.files.borrow_mut().remove(&place),
                };
            }
            then
        }
    }

    impl Tasks for MemoryTasks {
        fn ids(&self, folder: Folder) -> Result<Vec<String>, Unread> {
            self.reads.set(self.reads.get() + 1);
            Ok(self.files.borrow().keys().filter(|place| place.folder == folder).map(|p| p.id.clone()).collect())
        }

        fn text(&self, place: &Place) -> Result<String, Unread> {
            Ok(self.files.borrow()[place].0.clone())
        }

        fn put_back(&self, place: &Place) -> String {
            format!("put {place} back")
        }

        fn last_change(&self, place: &Place) -> Result<LastChange, Unread> {
            if self.forgets.get() {
                return Err(Unread { why: "no answer".to_owned(), remedy: None });
            }
            Ok(self.files.borrow().get(place).map_or(LastChange(0), |(_, last)| last.clone()))
        }
    }
}
