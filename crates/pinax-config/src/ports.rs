use std::path::{Path, PathBuf};

use pinax_kernel::store::ReadError;

pub trait MachineConfig {
    fn read_local(&self) -> Result<Vec<u8>, ReadError>;

    fn store_key(&self, path: &Path) -> PathBuf;
}
