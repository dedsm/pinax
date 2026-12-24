use pinax_kernel::finding::Finding;

pub const PASSED: u8 = 0;

pub const FAILED: u8 = 1;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Verdict {
    findings: Vec<Finding>,
    stopped: bool,
}

impl Verdict {
    pub fn stopped_at(finding: Finding) -> Verdict {
        Verdict { findings: vec![finding], stopped: true }
    }

    pub fn stopped_with(findings: Vec<Finding>) -> Verdict {
        Verdict { findings, stopped: true }
    }

    pub fn extend(&mut self, findings: impl IntoIterator<Item = Finding>) {
        self.findings.extend(findings);
    }

    pub fn stopped(&self) -> bool {
        self.stopped
    }

    pub fn warnings(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(|f| !f.is_error())
    }

    pub fn errors(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(|f| f.is_error())
    }

    pub fn failures(&self, strict: bool) -> usize {
        if strict { self.findings.len() } else { self.errors().count() }
    }

    pub fn exit_status(&self, strict: bool) -> u8 {
        if self.failures(strict) > 0 { FAILED } else { PASSED }
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::finding::{Rule, Severity};

    use super::*;

    const RULE: Rule = Rule::new("gate.test");

    #[test]
    fn warnings_fail_only_under_strict() {
        let mut verdict = Verdict::default();
        assert_eq!((verdict.exit_status(false), verdict.exit_status(true)), (PASSED, PASSED));
        verdict.extend([Finding::bare(Severity::Warning, RULE, "w")]);
        assert_eq!((verdict.exit_status(false), verdict.exit_status(true)), (PASSED, FAILED));
        verdict.extend([Finding::bare(Severity::Error, RULE, "e"), Finding::bare(Severity::Warning, RULE, "v")]);
        assert_eq!((verdict.failures(false), verdict.failures(true)), (1, 3));
        let said: Vec<String> = verdict.warnings().map(ToString::to_string).collect();
        assert_eq!(said, ["w", "v"]);
        assert!(!verdict.stopped());
        assert!(Verdict::stopped_at(Finding::bare(Severity::Error, RULE, "e")).stopped());
    }
}
