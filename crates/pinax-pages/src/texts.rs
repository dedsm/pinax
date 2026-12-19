//! A page's texts, as the lints of what the author wrote read it (D-009): the text as written, the same text with
//! its generated regions blanked, and that text with its verbatim spans blanked too. Every form keeps its lines where
//! they were, so a line's number is its number in the file.
//!
//! The rules that read what the author wrote (the state lint, milestones) take the three as one value, built in one
//! place (the Links context's blanking module, which owns generated regions and verbatim spans), so no caller picks
//! which form a rule gets, in the working tree or in the staged one.

/// A page's text, and the forms of it the lints read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageTexts {
    raw: String,
    blanked: String,
    lintable: String,
}

impl PageTexts {
    /// The texts of a page written `raw`, whose generated regions blanked are `blanked`, and whose verbatim spans are
    /// then blanked too in `lintable`; each the same lines.
    pub fn new(raw: String, blanked: String, lintable: String) -> PageTexts {
        PageTexts { raw, blanked, lintable }
    }

    /// The text as written.
    pub fn raw(&self) -> &str {
        &self.raw
    }

    /// The text with its generated regions blanked: the author's words, where a line's text is read.
    pub fn blanked(&self) -> &str {
        &self.blanked
    }

    /// The text as the lints read it: its generated regions and its verbatim spans blanked, where a rule matches.
    pub fn lintable(&self) -> &str {
        &self.lintable
    }
}
