//! The port Configuration reaches the machine through: its local.toml, and a store path as local.toml matches it.
//! The fs adapter implements it on disk; the domain's tests hold an in-memory one.

use std::path::{Path, PathBuf};

use pinax_kernel::store::ReadError;

/// This machine's configuration (brain's `_local_config_path`, `_read_text_or_none` and `_store_key`).
pub trait MachineConfig {
    /// The bytes of this machine's local.toml as they are (`ReadError::Missing` when there is none): the domain
    /// refuses ciphertext and decodes the text, as it does a store file's.
    fn read_local(&self) -> Result<Vec<u8>, ReadError>;

    /// `path` as local.toml matches a store by it: trailing slashes dropped and symlinks resolved as far as it
    /// exists, so `/a/pinax/` and a link to `/a/pinax` name the same store as `/a/pinax`.
    fn store_key(&self, path: &Path) -> PathBuf;
}
