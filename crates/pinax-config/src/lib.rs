//! The store's configuration: the registry of every key, its validation, the layers in force, the scaffold and the
//! context switches (brain's `CONFIG_KEYS`, `_config_from_texts`, `_scaffold_text`).

pub mod ports;
pub mod registry;
pub mod resolved;
pub mod scaffold;
pub mod switches;
pub mod validate;
pub mod value;

mod layer;
mod local;
mod toml_error;
