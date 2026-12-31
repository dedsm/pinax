use std::fs::{OpenOptions, Permissions};
use std::io::{ErrorKind, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use pinax_config::ports::MachineConfig;
use pinax_kernel::store::ReadError;
use tempfile::NamedTempFile;

use crate::memory::Memory;
use crate::store::{DiskStore, store_key};

pub const DIR: &str = "pinax";

const LOCAL: &str = "local.toml";

const READ_BY_ALL_WRITTEN_BY_ONE: u32 = 0o644;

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

impl DiskMachine {
    fn named(&self) -> Result<&Path, String> {
        self.local.as_deref().ok_or_else(|| "no home directory".to_owned())
    }
}

fn real(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn beside(file: &Path) -> std::io::Result<NamedTempFile> {
    let folder = file.parent().unwrap_or(Path::new("/"));
    std::fs::create_dir_all(folder)?;
    let leave = Permissions::from_mode(READ_BY_ALL_WRITTEN_BY_ONE);
    tempfile::Builder::new().prefix(".pinax-settings-").permissions(leave).tempfile_in(folder)
}

fn replaced(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut new = beside(file)?;
    new.write_all(bytes)?;
    if let Ok(was) = std::fs::metadata(file) {
        new.as_file().set_permissions(was.permissions())?;
    }
    new.as_file().sync_all()?;
    new.persist(file).map(drop).map_err(|why| why.error)
}

fn told(path: &Path, why: &std::io::Error) -> String {
    format!("{}: {why}", path.display())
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

    fn can_be_written(&self) -> Result<(), String> {
        let path = self.named()?;
        let kept = match OpenOptions::new().append(true).open(path) {
            Err(why) if why.kind() != ErrorKind::NotFound => Err(why),
            _ => beside(&real(path)).map(drop),
        };
        kept.map_err(|why| told(path, &why))
    }

    fn write_local(&self, bytes: &[u8]) -> Result<(), String> {
        let path = self.named()?;
        let wrote = replaced(&real(path), bytes);
        self.memory.removed(path);
        wrote.map_err(|why| told(path, &why))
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
    fn local_toml_is_replaced_whole_where_a_link_leads_and_keeps_who_may_read_it() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let (kept, home) = (dir.path().join("kept.toml"), dir.path().join("home"));
        let named = home.join(".config/pinax/local.toml");
        std::fs::create_dir_all(named.parent().expect("a folder")).expect("the directory");
        std::fs::write(&kept, "fetch_timeout = 9\n").expect("the settings");
        std::fs::set_permissions(&kept, Permissions::from_mode(0o600)).expect("read by one");
        std::os::unix::fs::symlink(&kept, &named).expect("a link");
        let machine = DiskMachine::new(None, Some(&home));
        assert_eq!(machine.can_be_written(), Ok(()));
        assert_eq!(machine.write_local(b"store = \"/x\"\n"), Ok(()));
        assert_eq!(std::fs::read_to_string(&kept).expect("the settings"), "store = \"/x\"\n");
        assert_eq!(std::fs::metadata(&kept).expect("the settings").permissions().mode() & 0o777, 0o600);
        assert!(std::fs::symlink_metadata(&named).expect("the link").is_symlink());
        assert_eq!(std::fs::read_dir(dir.path()).expect("the folder").count(), 2, "nothing is left beside it");
    }

    #[test]
    fn a_store_path_is_matched_by_its_real_path() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let m = DiskMachine::new(None, None);
        let with_slash = PathBuf::from(format!("{}/", dir.path().display()));
        assert_eq!(m.store_key(&with_slash), m.store_key(dir.path()));
    }
}
