//! The file system adapter: the one crate that reaches the store's files on disk. It holds the store's identity
//! (`store::store_key`, the real-store guard's comparison) and the disk StoreFiles (`store::DiskStore`).

pub mod store;
