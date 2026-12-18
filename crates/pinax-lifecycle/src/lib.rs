//! The store's lifecycle: the store format version and the store's stamp, `.pinax-version` (`version`), and the note and the stamp that bring them together (`stamp`); the
//! manual, init, clone, sync and adoption arrive with their epics.

pub mod stamp;
pub mod version;
