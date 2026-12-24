use std::fmt;

use crate::relpath::RelPath;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rule {
    pub id: &'static str,
    pub migrates: bool,
}

impl Rule {
    pub const fn new(id: &'static str) -> Rule {
        Rule { id, migrates: false }
    }

    pub const fn migrating(id: &'static str) -> Rule {
        Rule { id, migrates: true }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub severity: Severity,
    pub rule: Rule,
    pub path: Option<RelPath>,
    pub line: Option<usize>,
    pub message: String,
}

impl Finding {
    pub fn error(rule: Rule, path: &RelPath, message: impl Into<String>) -> Finding {
        Finding { severity: Severity::Error, rule, path: Some(path.clone()), line: None, message: message.into() }
    }

    pub fn warning(rule: Rule, path: &RelPath, message: impl Into<String>) -> Finding {
        Finding { severity: Severity::Warning, rule, ..Finding::error(rule, path, message) }
    }

    pub fn bare(severity: Severity, rule: Rule, message: impl Into<String>) -> Finding {
        Finding { severity, rule, path: None, line: None, message: message.into() }
    }

    pub fn at_line(self, line: usize) -> Finding {
        Finding { line: Some(line), ..self }
    }

    pub fn as_severity(self, severity: Severity) -> Finding {
        Finding { severity, ..self }
    }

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
