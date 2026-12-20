//! The git-crypt adapter: the one place git-crypt runs (brain.py's `_gc_run`, `_require_gitcrypt`), with the key files
//! an unlock reads and the unlock lock (brain.py's `_open_unlock_lock`, `_flock_within`), behind the encryption
//! context's GitCrypt port.

pub mod cli;
mod lock;
