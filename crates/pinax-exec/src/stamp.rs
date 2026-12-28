use std::fs::{File, Metadata};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use pinax_kernel::store::FileStood;

fn of(meta: &Metadata) -> FileStood {
    FileStood {
        file: meta.ino(),
        size: meta.size(),
        modified: (meta.mtime(), meta.mtime_nsec()),
        changed: (meta.ctime(), meta.ctime_nsec()),
    }
}

// D-082
pub fn at(path: &Path) -> Option<FileStood> {
    std::fs::metadata(path).ok().map(|meta| of(&meta))
}

pub fn opened(file: &File) -> Option<FileStood> {
    file.metadata().ok().map(|meta| of(&meta))
}
