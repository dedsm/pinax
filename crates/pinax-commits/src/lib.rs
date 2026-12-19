//! Commits: what a commit records and how it is staged (brain.py 12069–12413, `cmd_commit`, `_reindex_staged`).
//!
//! Several sessions may write to the store at once, so a commit records exactly the paths it is given (`writeset`):
//! each classified before anything is staged, another session's staged change refused rather than committed, a log
//! entry written into the staged log.md as well as the working one, and plaintext never staged for a path that must
//! be encrypted. `commit` runs the commit with the message the kernel's language writes. The generated files are
//! regenerated from the staged tree (`reindex_staged`), so another session's unsaved page never reaches a commit's
//! catalog. The repository's index is reached through the Index port (`ports`), which the git adapter implements.
//!
//! It owns the hook protocol too (brain.py 12417–12731): the shims `pinax hooks --install` writes and the check that
//! says whether git runs them (`hooks`, over the HooksDir port), and the push after a commit, which rebases over a
//! moved remote and aborts on a conflict (`post_commit`, over the Remote port), and the remote's state the briefings
//! read: a fetch bounded by PINAX_FETCH_TIMEOUT, how far the store is ahead and behind, and when it last fetched
//! (`remote`).

pub mod commit;
pub mod hooks;
pub mod ports;
pub mod post_commit;
pub mod reindex_staged;
pub mod remote;
pub mod writeset;
