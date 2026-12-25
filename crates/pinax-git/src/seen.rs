use std::any::Any;
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

use pinax_commits::ports::SeenNote;

use crate::repo::Repo;

const DIR: &str = "pinax";

const NAME: &str = "seen-v1.json";

impl Repo {
    fn note_dir(&self) -> Result<PathBuf, String> {
        let dir = self.git_directory().map_err(|out| out.detail().unwrap_or_default().to_owned())?;
        Ok(dir.join(DIR))
    }
}

impl SeenNote for Repo {
    fn read(&self) -> Result<Option<Vec<u8>>, String> {
        let file = self.note_dir()?.join(NAME);
        match fs::read(&file) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(why) if why.kind() == ErrorKind::NotFound => Ok(None),
            Err(why) => Err(format!("{}: {why}", file.display())),
        }
    }

    fn replace(&self, bytes: &[u8]) -> Result<(), String> {
        let dir = self.note_dir()?;
        let written = fs::create_dir_all(&dir).and_then(|()| {
            let mut file = tempfile::Builder::new().prefix(".seen-").suffix(".tmp").tempfile_in(&dir)?;
            file.write_all(bytes)?;
            file.persist(dir.join(NAME)).map(drop).map_err(|why| why.error)
        });
        written.map_err(|why| format!("{}: {why}", dir.display()))
    }

    fn held(&self) -> Option<Box<dyn Any>> {
        let dir = File::open(self.note_dir().ok()?).ok()?;
        dir.lock().ok()?;
        Some(Box::new(dir))
    }
}
