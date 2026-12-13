//! The store's configuration: the registry of every key (declared once: its type, default, bounds, where it may be
//! set, and the keys retired), the validation of pinax.toml and local.toml against it, the layers that make the
//! configuration in force (default < pinax.toml < local.toml), the scaffold rendered from it, and the context
//! switches (brain's `CONFIG_KEYS`, `_config_from_texts` and `_scaffold_text`).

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
