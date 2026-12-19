//! Commits: what a commit records and how it is staged (brain.py 12069–12413, `cmd_commit`, `_reindex_staged`).
//!
//! Several sessions may write to the store at once, so a commit records exactly the paths it is given (`writeset`):
//! each classified before anything is staged, another session's staged change refused rather than committed, a log
//! entry written into the staged log.md as well as the working one, and plaintext never staged for a path that must
//! be encrypted. `commit` runs the commit with the message the kernel's language writes. The generated files are
//! regenerated from the staged tree (`reindex_staged`), so another session's unsaved page never reaches a commit's
//! catalog. The repository's index is reached through the Index port (`ports`), which the git adapter implements.

pub mod commit;
pub mod ports;
pub mod reindex_staged;
pub mod writeset;
