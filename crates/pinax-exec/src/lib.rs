//! The process toolkit the program adapters share (git's, git-crypt's, gpg's, dstask's): running an outside program,
//! whose outcome is one of three (it ran and exited 0, it is unavailable, it timed out), and finding the program a
//! tool's name means (its PINAX_* variable, then the path the build baked in, then PATH). No other crate starts a
//! process (brain.py's `_run`, `RunResult` and `_tool`).

pub mod run;
pub mod tool;
