//! What a check found: crossings, each naming its rule, which fail the check, and notes, which do not.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    /// Every tracked path is in exactly one context's `paths`; published parts name files of their own context; the
    /// glossary is a file of the tree; each decision record's number is its own, in the tree and against origin/main.
    A1,
    /// A crate's dependencies on Pinax crates are among its reads, and equal them at parity (D-004).
    A2,
    /// A crate imports another's modules only through its declared surface, and only those its reads name.
    A3,
    /// No domain crate depends on an adapter crate.
    A4,
    /// Every generated file (the clippy.toml files, the loop's table) is what the declaration generates.
    A5,
}

#[derive(Debug, Default)]
pub struct Report {
    crossings: Vec<(Rule, String)>,
    notes: Vec<String>,
}

impl Report {
    pub fn cross(&mut self, rule: Rule, what: String) {
        self.crossings.push((rule, what));
    }

    pub fn note(&mut self, what: String) {
        self.notes.push(what);
    }

    pub fn holds(&self) -> bool {
        self.crossings.is_empty()
    }
}

/// The notes, then the crossings by rule, then a summary line: the same tree gives the same text.
impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut notes = self.notes.clone();
        notes.sort();
        notes.dedup();
        for note in &notes {
            writeln!(f, "note: {note}")?;
        }
        let mut crossings = self.crossings.clone();
        crossings.sort();
        crossings.dedup();
        for (rule, what) in &crossings {
            writeln!(f, "{rule:?} {what}")?;
        }
        match crossings.len() {
            0 => writeln!(f, "archcheck: the declaration holds (A1-A5)"),
            1 => writeln!(f, "archcheck: 1 crossing of the declaration"),
            n => writeln!(f, "archcheck: {n} crossings of the declaration"),
        }
    }
}
