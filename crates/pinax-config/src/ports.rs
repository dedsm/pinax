use std::path::{Path, PathBuf};

use pinax_kernel::store::ReadError;

pub trait MachineConfig {
    fn read_local(&self) -> Result<Vec<u8>, ReadError>;

    fn can_be_written(&self) -> Result<(), String>;

    fn write_local(&self, bytes: &[u8]) -> Result<(), String>;

    fn store_key(&self, path: &Path) -> PathBuf;
}
