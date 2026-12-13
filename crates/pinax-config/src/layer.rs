//! The layers a value comes from, lowest first (brain's `Config.sources`): the registry's default, the store's
//! pinax.toml, then this machine's local.toml. Page fields and command-line flags are above them, applied by the
//! readers that take them.

use std::fmt;

use crate::validate::{LOCAL_NAME, STORE_NAME};

/// Where a value in force came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    /// The registry's default: no file sets it.
    Default,
    /// The store's pinax.toml.
    Store,
    /// This machine's local.toml, under the store's table.
    Local,
}

impl Layer {
    /// Its name, as `config` and its JSON show it.
    pub fn name(self) -> &'static str {
        match self {
            Layer::Default => "default",
            Layer::Store => STORE_NAME,
            Layer::Local => LOCAL_NAME,
        }
    }
}

impl fmt::Display for Layer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}
