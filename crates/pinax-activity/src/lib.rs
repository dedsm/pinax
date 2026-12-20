//! Activity: the activity clock (brain.py 6993–7347, 7605–7926): each page's last substantive change, from the store's
//! git history, and the pages quiet past a threshold.

pub mod clock;
pub mod effective;
pub mod ports;

mod renames;
mod substance;
