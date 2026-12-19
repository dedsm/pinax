//! Activity: the activity clock (brain.py 6993–7347, 7605–7926): each page's last substantive change, from the
//! store's git history read through the History port (kept between runs through the ActivityCache port, read within a
//! time budget the Clock port measures), and the pages quiet past a threshold.
//!
//! The domain is pure: the git adapter parses git's output into commits, changes and blobs (`ports`), once; the
//! clock folds them into each page's date and its evidence (`clock`), pairing a commit's deletions and additions into
//! moves (`renames`), and the effective activity and staleness read those dates over the reference graph
//! (`effective`).

pub mod clock;
pub mod effective;
pub mod ports;

mod renames;
mod substance;
