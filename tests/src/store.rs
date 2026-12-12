//! Where the stores are: the sandbox's own, which every run names in `PINAX_DIR`, and the default store a run
//! reaches when neither `--store` nor `PINAX_DIR` names one.

use std::path::PathBuf;

use crate::Sandbox;

impl Sandbox {
    /// Where the store is (`PINAX_DIR`); it does not exist until a test or `pinax init` makes it.
    pub fn store(&self) -> PathBuf {
        self.root().join("store")
    }

    /// The default store, `~/pinax` under the sandbox's home: what a run reaches with neither `--store` nor
    /// `PINAX_DIR` (see `Sandbox::without`). It does not exist unless a test makes it.
    pub fn default_store(&self) -> PathBuf {
        self.home().join("pinax")
    }
}
