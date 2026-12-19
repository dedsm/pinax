//! The file system adapter: the one crate that reaches files on disk. It holds the store's identity
//! (`store::store_key`, the real-store guard's comparison), the disk StoreFiles (`store::DiskStore`) and the disk
//! MachineConfig (`machine::DiskMachine`, this machine's local.toml) and the notify ledger (`ledger::DiskLedger`).

pub mod ledger;
pub mod machine;
pub mod store;
