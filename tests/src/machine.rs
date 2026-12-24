use std::fs;
use std::path::PathBuf;

use crate::{Sandbox, SetUp};

impl Sandbox {
    pub fn local_toml(&self) -> PathBuf {
        self.home().join(".config").join("pinax").join("local.toml")
    }

    #[track_caller]
    pub fn write_local(&self, text: &str) {
        let p = self.local_toml();
        fs::create_dir_all(p.parent().set_up("a parent")).set_up("directories");
        fs::write(p, text).set_up("local.toml written");
    }
}
