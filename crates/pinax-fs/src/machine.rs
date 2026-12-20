//! This machine's configuration on disk: local.toml under `$XDG_CONFIG_HOME/pinax/`, else `~/.config/pinax/` (brain's
//! `_local_config_path`).

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use pinax_config::ports::MachineConfig;
use pinax_kernel::store::ReadError;

use crate::store::store_key;

/// The folder Pinax keeps this machine's files in, under the configuration and state homes.
pub const DIR: &str = "pinax";

/// The folder brain kept them in, which a store brain made may still have (the glossary's rename table).
pub const BRAIN_DIR: &str = "brain";

const LOCAL: &str = "local.toml";

/// This machine's local.toml on disk.
#[derive(Clone, Debug)]
pub struct DiskMachine {
    local: Option<PathBuf>,
}

impl DiskMachine {
    /// The machine whose configuration home is `config_home` (XDG_CONFIG_HOME, as the composition root read it; an
    /// empty one is none) or else `.config` under `home`.
    pub fn new(config_home: Option<&Path>, home: Option<&Path>) -> DiskMachine {
        DiskMachine { local: local_toml(config_home, home, DIR) }
    }
}

/// The local.toml in the folder `dir` of the machine whose configuration home is `config_home` (an empty one is none)
/// or else `.config` under `home`.
pub fn local_toml(config_home: Option<&Path>, home: Option<&Path>, dir: &str) -> Option<PathBuf> {
    let base = config_home
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .or_else(|| home.map(|h| h.join(".config")));
    base.map(|b| b.join(dir).join(LOCAL))
}

impl MachineConfig for DiskMachine {
    fn read_local(&self) -> Result<Vec<u8>, ReadError> {
        let Some(path) = &self.local else { return Err(ReadError::Missing) };
        match std::fs::read(path) {
            Ok(bytes) => Ok(bytes),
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
        assert_eq!(
            local_toml(None, Some(Path::new("/h")), BRAIN_DIR),
            Some(PathBuf::from("/h/.config/brain/local.toml"))
        );
    }

    #[test]
    fn a_store_path_is_matched_by_its_real_path() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let m = DiskMachine::new(None, None);
        let with_slash = PathBuf::from(format!("{}/", dir.path().display()));
        assert_eq!(m.store_key(&with_slash), m.store_key(dir.path()));
    }
}
