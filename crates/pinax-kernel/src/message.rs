//! The commit message language (brain.py 12188–12218: `MSG_ROTATE`, `msg_rotate_log`): the subjects Pinax writes for
//! a mechanical commit, which the activity clock passes over. It begins with `rotate-log`'s subject (E56); the rest of
//! the language, its trailer and the recognisers of brain's forms, arrive with the commit (E17).

use std::fmt;

/// A mechanical commit's subject (the glossary's "mechanical commit").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mechanical {
    /// `rotate-log` moved `entries` entries out of log.md into the yearly archives.
    RotateLog { entries: usize },
}

impl fmt::Display for Mechanical {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Mechanical::RotateLog { entries } => write!(f, "pinax rotate-log: {entries} entries"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rotate_log_subject() {
        assert_eq!(Mechanical::RotateLog { entries: 150 }.to_string(), "pinax rotate-log: 150 entries");
        assert_eq!(Mechanical::RotateLog { entries: 1 }.to_string(), "pinax rotate-log: 1 entries");
    }
}
