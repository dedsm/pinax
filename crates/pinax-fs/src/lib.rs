//! The file system adapter: the one crate that reaches the store's files on disk. Today it holds the store's
//! identity (`store::store_key`, the real-store guard's comparison); the disk StoreFiles arrives with E03.

pub mod store;
