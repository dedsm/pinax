use std::collections::HashMap;
use std::fmt;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use pinax_exec::stamp::opened;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{CRYPT_HEADER, FileStood};

#[derive(Clone)]
pub(crate) struct Known {
    pub(crate) bytes: Arc<[u8]>,
    pub(crate) stood: Option<FileStood>,
}

struct Begun {
    bytes: Vec<u8>,
    is_all: bool,
}

#[derive(Default)]
struct Held {
    whole: HashMap<PathBuf, Known>,
    begun: HashMap<PathBuf, Begun>,
    listed: Option<Vec<RelPath>>,
}

// D-082
#[derive(Clone, Default)]
pub(crate) struct Memory(Arc<Mutex<Held>>);

impl fmt::Debug for Memory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let held = self.held();
        f.debug_struct("Memory")
            .field("whole", &held.whole.len())
            .field("begun", &held.begun.len())
            .field("listed", &held.listed.as_ref().map(Vec::len))
            .finish()
    }
}

impl Memory {
    fn held(&self) -> MutexGuard<'_, Held> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn read(&self, path: &Path) -> io::Result<Known> {
        if let Some(known) = self.held().whole.get(path) {
            return Ok(known.clone());
        }
        let mut file = File::open(path)?;
        let before = opened(&file);
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        let known = Known { bytes: bytes.into(), stood: before.filter(|before| opened(&file) == Some(*before)) };
        self.held().whole.insert(path.to_owned(), known.clone());
        Ok(known)
    }

    pub(crate) fn read_anew(&self, path: &Path) -> io::Result<Known> {
        self.held().drops(path);
        self.read(path)
    }

    pub(crate) fn begins(&self, path: &Path, len: usize) -> io::Result<Vec<u8>> {
        if let Some(begun) = self.held().begins(path, len) {
            return Ok(begun);
        }
        let least = len.max(CRYPT_HEADER.len());
        let mut begun = Vec::with_capacity(least);
        File::open(path)?.take(least as u64).read_to_end(&mut begun)?;
        self.held().begun.insert(path.to_owned(), Begun { is_all: begun.len() < least, bytes: begun.clone() });
        begun.truncate(len);
        Ok(begun)
    }

    pub(crate) fn listed(&self, list: impl FnOnce() -> Vec<RelPath>) -> Vec<RelPath> {
        if let Some(listed) = &self.held().listed {
            return listed.clone();
        }
        let listed = list();
        self.held().listed = Some(listed.clone());
        listed
    }

    pub(crate) fn wrote(&self, path: &Path, bytes: &[u8]) {
        let mut held = self.held();
        held.moved(path);
        held.whole.insert(path.to_owned(), Known { bytes: bytes.into(), stood: None });
    }

    pub(crate) fn removed(&self, path: &Path) {
        self.held().moved(path);
    }

    pub(crate) fn hands_on(&self, to: &Memory) {
        let read = std::mem::take(&mut self.held().whole);
        to.held().whole.extend(read);
    }

    pub(crate) fn forget(&self) {
        *self.held() = Held::default();
    }
}

impl Held {
    fn begins(&self, path: &Path, len: usize) -> Option<Vec<u8>> {
        if let Some(known) = self.whole.get(path) {
            return Some(known.bytes[..len.min(known.bytes.len())].to_vec());
        }
        let begun = self.begun.get(path).filter(|begun| begun.is_all || begun.bytes.len() >= len)?;
        Some(begun.bytes[..len.min(begun.bytes.len())].to_vec())
    }

    fn drops(&mut self, path: &Path) {
        self.whole.remove(path);
        self.begun.remove(path);
    }

    fn moved(&mut self, path: &Path) {
        self.drops(path);
        self.listed = None;
    }
}
