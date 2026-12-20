//! The file system adapter: the one crate that reaches files on disk (the store's identity and files, this machine's
//! local.toml and the notify ledger).

pub mod ledger;
pub mod machine;
pub mod store;
