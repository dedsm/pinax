//! The planted core context, with I/O it must not do: `io` reaches outside programs and the real clock.

pub mod internal;
pub mod io;
pub mod page;
