//! The store's configuration: the registry of every key (declared once: its type, default, bounds and where it may
//! be set), and the validation of pinax.toml against it (brain.py's `CONFIG_KEYS` and `_config_from_texts`).

pub mod registry;
pub mod validate;
pub mod value;

mod toml_error;
