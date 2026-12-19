//! The Gate: the rules a check of the store applies and the verdict it gives (brain.py 3109–3342, `cmd_check`).
//!
//! The verdict (`verdict`) is the one aggregate: the findings in the order they were found, the warnings counted as
//! errors under `--strict`, the exit status. The working-tree check (`worktree`) is G1 first (only an unlocked store,
//! or a directory that is no repository, is judged), then the configuration's findings, then each page's validation
//! (the Pages context's rules) with its state readings and milestones, then, over the whole store, the link lint and
//! the parent cycles (the Links context's), horizon nesting, the references that must name person pages and
//! PERSONAL.md. The staged check (`staged`), the commit gate, applies the same rules to the index a commit records,
//! read through the StagedTree port (`ports`), and refuses what the commit adds.

pub mod ports;
pub mod sources;
pub mod staged;
pub mod verdict;
pub mod worktree;
