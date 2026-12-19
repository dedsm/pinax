//! Capture: the inbox's one-file captures and the named raw files `capture` writes, the inbox findings the check
//! reports (brain.py 6660–6688, 9315–9358, 10961–11022, 14752–14765, 14844–14898), and log.md, its entries, its
//! slices and its rotation into the yearly archives (brain.py 6576–6596, 9369–9507).
//!
//! The domain is pure: a capture is computed as a value (`capture::Capture`: its path and its bytes) from the clock's
//! time, the text and the page it is about, which the caller writes; the findings, a page's slice of the log and a
//! rotation read the store's files through the kernel's StoreFiles, and a log entry and a rotation are texts the caller
//! writes.

pub mod capture;
pub mod findings;
pub mod inbox;
pub mod log;
pub mod rotate;
