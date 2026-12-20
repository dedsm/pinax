//! Commits: what a commit records and how it is staged (brain.py 12069–12413, `cmd_commit`, `_reindex_staged`), the
//! hook protocol (12417–12731) and the push after a commit.

pub mod commit;
pub mod hooks;
pub mod ports;
pub mod post_commit;
pub mod reindex_staged;
pub mod remote;
pub mod writeset;
