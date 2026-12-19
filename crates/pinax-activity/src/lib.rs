//! Activity: the activity clock (brain.py 6993–7168, 7605–7926): each page's last substantive change, from the
//! store's git history read through the History port, and the pages quiet past a threshold.
//!
//! The domain is pure: the git adapter parses git's output into commits, changes and blobs (`ports`), once; the
//! clock folds them into each page's date and its evidence (`clock`), and the effective activity and staleness read
//! those dates over the reference graph (`effective`).

pub mod clock;
pub mod effective;
pub mod ports;

mod substance;
