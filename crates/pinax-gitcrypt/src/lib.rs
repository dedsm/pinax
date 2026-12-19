//! The git-crypt adapter: the one place git-crypt runs (brain.py's `_gc_run`, `_require_gitcrypt`), the key files
//! an unlock reads, stages and installs, the working files it replaces with their plaintext, and the unlock lock
//! (`pinax/unlock.lock` in a checkout's git directory) its commands take turns on (brain.py's `_open_unlock_lock`,
//! `_flock_within`), behind the encryption context's GitCrypt port.

pub mod cli;
mod lock;
