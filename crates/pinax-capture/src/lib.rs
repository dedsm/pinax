//! Capture: the inbox's one-file captures and the named raw files `capture` writes, and the inbox findings the check
//! reports (brain.py 6660–6688, 9315–9358, 10961–11022, 14752–14765, 14844–14898). The log and its rotation join it
//! later (E56).
//!
//! The domain is pure: a capture is computed as a value (`capture::Capture`: its path and its bytes) from the clock's
//! time, the text and the page it is about, which the caller writes; the findings read the store's files through the
//! kernel's StoreFiles.

pub mod capture;
pub mod findings;
pub mod inbox;
