use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::machine::DIR;

#[derive(Clone, Debug)]
pub(crate) struct Kept {
    pub path: PathBuf,
}

impl Kept {
    pub fn named(file: &str, state_home: Option<&Path>, home: Option<&Path>) -> Kept {
        let base = state_home
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| home.unwrap_or(Path::new("")).join(".local").join("state"));
        Kept { path: base.join(DIR).join(file) }
    }

    fn folder(&self) -> &Path {
        self.path.parent().unwrap_or(Path::new("."))
    }

    fn lock(&self) -> PathBuf {
        self.path.with_extension("lock")
    }

    pub fn locked(&self) -> io::Result<File> {
        fs::create_dir_all(self.folder())?;
        let lock = File::options().create(true).append(true).open(self.lock())?;
        lock.lock()?;
        Ok(lock)
    }

    pub fn write(&self, text: &str) -> io::Result<()> {
        let mut file = tempfile::Builder::new().prefix(".pinax-").suffix(".tmp").tempfile_in(self.folder())?;
        file.write_all(format!("{text}\n").as_bytes())?;
        file.persist(&self.path).map(drop).map_err(|why| why.error)
    }

    pub fn is_there(&self) -> bool {
        self.path.exists() || self.lock().exists()
    }

    pub fn forget(&self) -> io::Result<()> {
        for file in [&self.path, &self.lock()] {
            fs::remove_file(file).or_else(|why| if why.kind() == ErrorKind::NotFound { Ok(()) } else { Err(why) })?;
        }
        match fs::remove_dir(self.folder()) {
            Err(why) if !matches!(why.kind(), ErrorKind::NotFound | ErrorKind::DirectoryNotEmpty) => Err(why),
            _ => Ok(()),
        }
    }
}
