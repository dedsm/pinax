//! The store's lifecycle: the format version and the stamp (`version`, `stamp`, `skew`), the manual and the scaffold a
//! store is made from (`manual`), a new store (`init`), a cloned store (`clone`), the place they are made at
//! (`ports`), a sync of a store to the current templates (`sync_plan`, `sync_apply`), and the adoption of a brain
//! store by one (`adopt`).

pub mod adopt;
pub mod clone;
pub mod init;
pub mod manual;
pub mod ports;
pub mod skew;
pub mod stamp;
pub mod sync_apply;
pub mod sync_plan;
pub mod version;
