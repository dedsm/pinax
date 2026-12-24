use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    A1,
    A2,
    A3,
    A4,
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
