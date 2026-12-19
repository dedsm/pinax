//! The Gate: the rules a check of the store applies and the verdict it gives (brain.py 3109–3342, `cmd_check`).
//!
//! The verdict (`verdict`) is the one aggregate: the findings in the order they were found, the warnings counted as
//! errors under `--strict`, the exit status. The working-tree check (`worktree`) is G1 first (only an unlocked store,
//! or a directory that is no repository, is judged), then the configuration's findings, then each page's validation
//! (the Pages context's rules) with its state readings and milestones, then, over the whole store, the link lint and
//! the parent cycles (the Links context's), horizon nesting, the references that must name person pages and
//! PERSONAL.md. The staged check (`staged`), the commit gate, applies the same rules to the index a commit records,
//! read through the StagedTree port (`ports`), and refuses what the commit adds. The encryption rules
//! (`crypt_rules`: G2–G5 on the raw bytes the index holds, G7 on conflict markers) run in both, G6 (`message_rules`)
//! on a commit message, and P1 (`push`) on what a push would send, read through the PushRange port, and over
//! every local ref (`deep`, `pinax encrypt --deep`), with G5.

pub mod crypt_rules;
pub mod deep;
pub mod message_rules;
pub mod ports;
pub mod push;
pub mod sources;
pub mod staged;
pub mod verdict;
pub mod worktree;
