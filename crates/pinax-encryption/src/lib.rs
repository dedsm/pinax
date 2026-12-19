//! The encryption context: the store's crypt state (off, plain, locked or unlocked) with what it rests on and its
//! remedy, the fixed files git and git-crypt read in plaintext with every released form of their bytes, the refusal
//! each state gives each class of command, the unlock with its lock and the auto-unlock, the lock, the re-point of
//! the filter and the check of the store's GPG recipients. It reads the repository through its RepoProbe port,
//! git-crypt through its GitCrypt port and gpg through its Keyring port, HEAD through the kernel's Revisions and the
//! working files through the kernel's StoreFiles (brain.py §D7).

pub mod auto_unlock;
pub mod filters;
pub mod fixed;
pub mod keys;
pub mod lock;
pub mod ports;
pub mod refusal;
pub mod repoint;
pub mod state;
pub mod unlock;
