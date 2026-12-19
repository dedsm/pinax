//! The check's verdict: its findings in the order the rules found them, and its exit status (brain.py 3328–3342).
//!
//! The warnings are reported first, then the errors, each kind in its own order. The check fails when it found an
//! error, or, under `--strict`, a warning: both then count as errors. A verdict G1 stopped holds the store state's
//! error alone, and nothing after it was judged.

use pinax_kernel::finding::Finding;

/// The exit status of a check that found nothing that fails it.
pub const PASSED: u8 = 0;

/// The exit status of a check that found an error (or a warning, under `--strict`).
pub const FAILED: u8 = 1;

/// What a check found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Verdict {
    findings: Vec<Finding>,
    stopped: bool,
}

impl Verdict {
    /// A verdict that stopped at `finding`, judging nothing else: G1's.
    pub fn stopped_at(finding: Finding) -> Verdict {
        Verdict { findings: vec![finding], stopped: true }
    }

    /// A verdict that stopped at `findings`, judging nothing after them: the encryption rules', whose failures leave
    /// the content rules nothing but ciphertext to read.
    pub fn stopped_with(findings: Vec<Finding>) -> Verdict {
        Verdict { findings, stopped: true }
    }

    /// Adds `findings`, in their order.
    pub fn extend(&mut self, findings: impl IntoIterator<Item = Finding>) {
        self.findings.extend(findings);
    }

    /// Whether it stopped before judging the store.
    pub fn stopped(&self) -> bool {
        self.stopped
    }

    /// The warnings, in the order found.
    pub fn warnings(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(|f| !f.is_error())
    }

    /// The errors, in the order found.
    pub fn errors(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(|f| f.is_error())
    }

    /// How many findings fail the check: the errors, and the warnings too under `strict`.
    pub fn failures(&self, strict: bool) -> usize {
        if strict { self.findings.len() } else { self.errors().count() }
    }

    /// The check's exit status.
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
