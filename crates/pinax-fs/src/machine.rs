use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use pinax_config::ports::MachineConfig;
use pinax_kernel::store::ReadError;

use crate::memory::Memory;
use crate::store::{DiskStore, store_key};

pub const DIR: &str = "pinax";

const LOCAL: &str = "local.toml";

#[derive(Clone, Debug)]
pub struct DiskMachine {
    local: Option<PathBuf>,
    memory: Memory,
}

impl DiskMachine {
    pub fn new(config_home: Option<&Path>, home: Option<&Path>) -> DiskMachine {
        DiskMachine { local: local_toml(config_home, home), memory: Memory::default() }
    }

    pub fn remembered_with(self, store: &DiskStore) -> DiskMachine {
        self.memory.hands_on(&store.memory);
        DiskMachine { memory: store.memory.clone(), ..self }
    }
}

pub fn config_folder(config_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    config_home.filter(|p| !p.as_os_str().is_empty()).map(Path::to_path_buf).or_else(|| home.map(|h| h.join(".config")))
}

pub fn data_folder(data_home: Option<&Path>, home: &Path) -> PathBuf {
    data_home.map_or_else(|| home.join(".local/share"), Path::to_path_buf)
}

pub fn local_toml(config_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    config_folder(config_home, home).map(|b| b.join(DIR).join(LOCAL))
}

impl MachineConfig for DiskMachine {
    fn read_local(&self) -> Result<Vec<u8>, ReadError> {
        let Some(path) = &self.local else { return Err(ReadError::Missing) };
        match self.memory.read(path) {
            Ok(known) => Ok(known.bytes.to_vec()),
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => Err(ReadError::Missing),
            Err(e) => Err(ReadError::Unreadable(e.to_string())),
        }
    }

    fn store_key(&self, path: &Path) -> PathBuf {
        store_key(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_toml_is_under_the_configuration_home_or_else_the_homes_dot_config() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let (xdg, home) = (dir.path().join("xdg"), dir.path().join("home"));
        for (base, text) in [(xdg.join("pinax"), "xdg"), (home.join(".config/pinax"), "home")] {
            std::fs::create_dir_all(&base).expect("the directory");
            std::fs::write(base.join("local.toml"), text).expect("local.toml");
        }
        let read = |m: DiskMachine| m.read_local().map(|b| String::from_utf8(b).expect("text"));
        assert_eq!(read(DiskMachine::new(Some(&xdg), Some(&home))), Ok("xdg".to_owned()));
        assert_eq!(read(DiskMachine::new(Some(Path::new("")), Some(&home))), Ok("home".to_owned()));
        assert_eq!(read(DiskMachine::new(None, Some(&home))), Ok("home".to_owned()));
        assert_eq!(read(DiskMachine::new(None, None)), Err(ReadError::Missing));
        assert_eq!(read(DiskMachine::new(Some(&dir.path().join("none")), None)), Err(ReadError::Missing));
        let unreadable = DiskMachine::new(None, Some(&dir.path().join("dir")));
        std::fs::create_dir_all(dir.path().join("dir/.config/pinax/local.toml")).expect("a directory in its place");
        assert!(matches!(unreadable.read_local(), Err(ReadError::Unreadable(_))));
    }

    #[test]
    fn a_store_path_is_matched_by_its_real_path() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let m = DiskMachine::new(None, None);
        let with_slash = PathBuf::from(format!("{}/", dir.path().display()));
        assert_eq!(m.store_key(&with_slash), m.store_key(dir.path()));
    }
}
