#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageTexts {
    raw: String,
    blanked: String,
    lintable: String,
}

impl PageTexts {
    pub fn new(raw: String, blanked: String, lintable: String) -> PageTexts {
        PageTexts { raw, blanked, lintable }
    }

    pub fn raw(&self) -> &str {
        &self.raw
    }

    pub fn blanked(&self) -> &str {
        &self.blanked
    }

    pub fn lintable(&self) -> &str {
        &self.lintable
    }
}
