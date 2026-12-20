//! The store's lifecycle: the format version and the stamp (`version`, `stamp`, `skew`), the manual and the scaffold a
//! store is made from (`manual`), a new store (`init`), a cloned store (`clone`) and the place they are made at
//! (`ports`).

pub mod clone;
pub mod init;
pub mod manual;
pub mod ports;
pub mod skew;
pub mod stamp;
pub mod version;
