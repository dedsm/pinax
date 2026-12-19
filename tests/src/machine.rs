//! This machine's own files: local.toml, the per-machine layer of the configuration, where the sandbox's home puts
//! it (`~/.config/pinax/local.toml`: no run sees `XDG_CONFIG_HOME` unless a test sets it).

use std::fs;
use std::path::PathBuf;

use crate::{Sandbox, SetUp};

impl Sandbox {
    /// Where this machine's local.toml is: `~/.config/pinax/local.toml` under the sandbox's home.
    pub fn local_toml(&self) -> PathBuf {
        self.home().join(".config").join("pinax").join("local.toml")
    }

    /// Writes `text` as this machine's local.toml, making its directories.
    #[track_caller]
    pub fn write_local(&self, text: &str) {
        let p = self.local_toml();
        fs::create_dir_all(p.parent().set_up("a parent")).set_up("directories");
        fs::write(p, text).set_up("local.toml written");
    }
}
