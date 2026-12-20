//! A page's texts as the lints read it (D-009): as written, generated regions blanked, verbatim spans blanked too.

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
