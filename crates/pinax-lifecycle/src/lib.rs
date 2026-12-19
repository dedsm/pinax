//! The store's lifecycle: the store format version and the store's stamp, `.pinax-version` (`version`), the note and
//! the stamp that bring them together (`stamp`), the store version's verdicts on a commit (`skew`), the manual and the
//! scaffold a store is made from (`manual`), a new store's files and what init says (`init`), a store cloned to a new
//! machine and what clone says (`clone`), and the place a new store is made at (`ports`); sync and adoption arrive with
//! their epics.

pub mod clone;
pub mod init;
pub mod manual;
pub mod ports;
pub mod skew;
pub mod stamp;
pub mod version;
