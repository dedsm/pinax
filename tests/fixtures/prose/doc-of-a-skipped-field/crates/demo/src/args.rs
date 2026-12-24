#[derive(schemars::JsonSchema)]
pub struct List {
    /// The pages, by their path.
    pub pages: Vec<String>,

    /// What the caller counts.
    #[serde(skip)]
    pub count: usize,
}
