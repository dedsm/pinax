//! The encryption context: the store's crypt state (off, plain, locked or unlocked) with what it rests on and its
//! remedy, the fixed files git and git-crypt read in plaintext with every released form of their bytes, and the
//! refusal each state gives each class of command. It reads the repository through its RepoProbe port, HEAD
//! through the kernel's Revisions and the working files through the kernel's StoreFiles (brain.py §D7).

pub mod fixed;
pub mod ports;
pub mod refusal;
pub mod state;
