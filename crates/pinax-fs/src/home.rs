use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::ports::PersonHome;

use crate::store::store_key;

#[derive(Clone, Debug)]
pub struct DiskHome {
    root: PathBuf,
}

impl DiskHome {
    pub fn new(root: &Path) -> DiskHome {
        DiskHome { root: root.to_path_buf() }
    }

    fn at<T>(&self, path: &RelPath, done: impl FnOnce(&Path) -> std::io::Result<T>) -> Result<T, String> {
        let full = self.shown(path);
        done(&full).map_err(|why| format!("{}: {why}", full.display()))
    }
}

fn is_nothing(why: &std::io::Error) -> bool {
    matches!(why.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
}

impl PersonHome for DiskHome {
    fn shown(&self, path: &RelPath) -> PathBuf {
        self.root.join(path.as_str())
    }

    fn holds(&self, path: &RelPath) -> bool {
        std::fs::symlink_metadata(self.shown(path)).is_ok()
    }

    fn is_free(&self, folder: &RelPath) -> bool {
        let at = self.shown(folder);
        match std::fs::symlink_metadata(&at) {
            Ok(_) => std::fs::read_dir(at).is_ok_and(|mut entries| entries.next().is_none()),
            Err(why) => is_nothing(&why),
        }
    }

    fn read(&self, path: &RelPath) -> Result<Option<Vec<u8>>, String> {
        self.at(path, |at| match std::fs::read(at) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(why) if is_nothing(&why) => Ok(None),
            Err(why) => Err(why),
        })
    }

    fn write(&self, path: &RelPath, bytes: &[u8]) -> Result<(), String> {
        self.at(path, |at| {
            at.parent().map_or(Ok(()), std::fs::create_dir_all)?;
            std::fs::write(at, bytes)
        })
    }

    fn remove(&self, path: &RelPath) -> Result<(), String> {
        self.at(path, |at| match std::fs::remove_file(at) {
            Err(why) if !is_nothing(&why) => Err(why),
            _ => Ok(()),
        })
    }

    fn remove_empty(&self, folder: &RelPath) -> Result<(), String> {
        self.at(folder, |at| match std::fs::remove_dir(at) {
            Err(why) if !is_nothing(&why) && why.kind() != ErrorKind::DirectoryNotEmpty => Err(why),
            _ => Ok(()),
        })
    }

    fn remove_all(&self, path: &RelPath) -> Result<(), String> {
        self.at(path, |at| match std::fs::remove_dir_all(at) {
            Err(why) if !is_nothing(&why) => Err(why),
            _ => Ok(()),
        })
    }

    fn rename(&self, from: &RelPath, to: &RelPath) -> Result<(), String> {
        self.at(to, |at| std::fs::rename(self.shown(from), at))
    }

    fn real(&self, path: &RelPath) -> PathBuf {
        store_key(&self.shown(path))
    }
}
