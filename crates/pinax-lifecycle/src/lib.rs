//! The store's lifecycle: the store format version and the store's stamp, `.pinax-version` (`version`), the note and
//! the stamp that bring them together (`stamp`), and the store version's verdicts on a commit (`skew`); the manual,
//! init, clone, sync and adoption arrive with their epics.

pub mod skew;
pub mod stamp;
pub mod version;
