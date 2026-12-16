//! A finding: one thing a check found wrong with the store, an error or a warning, the rule it broke, where (a
//! store path, a line) and why (brain's findings were bare strings, `"<path>: <why>"`; notes §2).
//!
//! Every context contributes the findings of the rules it owns through `FindingSource`; the Gate orders them into a
//! verdict. The text is the published one: `<path>:<line>: <why>`, `<path>: <why>`, or `<why>` alone.

use std::fmt;

use crate::relpath::RelPath;

/// How much a finding weighs: an error fails the check; a warning fails it only under `--strict`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Error,
    Warning,
}

/// A rule a finding can break, declared once by the context that owns it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rule {
    /// Its id, unique across the contexts: `<context>.<rule>`.
    pub id: &'static str,
    /// Whether a pending store migration is about it: until the store is stamped at the CLI's format, its errors
    /// are warnings (brain's deferred errors), so the migration's own commit can pass the gate.
    pub migrates: bool,
}

impl Rule {
    /// A rule with id `id`.
    pub const fn new(id: &'static str) -> Rule {
        Rule { id, migrates: false }
    }

    /// A rule with id `id` that a pending store migration is about.
    pub const fn migrating(id: &'static str) -> Rule {
        Rule { id, migrates: true }
    }
}

/// One thing found wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub severity: Severity,
    pub rule: Rule,
    /// The store file it is about, when it is about one.
    pub path: Option<RelPath>,
    /// Its line in that file, from 1, when it is about one line.
    pub line: Option<usize>,
    /// Why, in brain's words.
    pub message: String,
}

impl Finding {
    /// An error of `rule` about `path`.
    pub fn error(rule: Rule, path: &RelPath, message: impl Into<String>) -> Finding {
        Finding { severity: Severity::Error, rule, path: Some(path.clone()), line: None, message: message.into() }
    }

    /// A warning of `rule` about `path`.
    pub fn warning(rule: Rule, path: &RelPath, message: impl Into<String>) -> Finding {
        Finding { severity: Severity::Warning, rule, ..Finding::error(rule, path, message) }
    }

    /// A finding of `rule` about no one file: its message says all.
    pub fn bare(severity: Severity, rule: Rule, message: impl Into<String>) -> Finding {
        Finding { severity, rule, path: None, line: None, message: message.into() }
    }

    /// The same finding, about line `line` of its file.
    pub fn at_line(self, line: usize) -> Finding {
        Finding { line: Some(line), ..self }
    }

    /// The same finding, of `severity`.
    pub fn as_severity(self, severity: Severity) -> Finding {
        Finding { severity, ..self }
    }

    /// Whether it is an error.
    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (&self.path, self.line) {
            (Some(path), Some(line)) => write!(f, "{path}:{line}: {}", self.message),
            (Some(path), None) => write!(f, "{path}: {}", self.message),
            (None, _) => f.write_str(&self.message),
        }
    }
}

/// What a context contributes to a check: the findings of the rules it owns, in its order.
pub trait FindingSource {
    fn findings(&self) -> Vec<Finding>;
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULE: Rule = Rule::new("kernel.test");

    #[test]
    fn a_finding_names_its_file_and_line() {
        let path = RelPath::new("projects/p.md").expect("a path");
        assert_eq!(Finding::error(RULE, &path, "why").to_string(), "projects/p.md: why");
        assert_eq!(Finding::warning(RULE, &path, "why").at_line(9).to_string(), "projects/p.md:9: why");
        assert_eq!(Finding::bare(Severity::Error, RULE, "pinax.toml: why").to_string(), "pinax.toml: why");
        assert!(!Finding::warning(RULE, &path, "w").is_error());
        assert!(Finding::warning(RULE, &path, "w").as_severity(Severity::Error).is_error());
    }
}
