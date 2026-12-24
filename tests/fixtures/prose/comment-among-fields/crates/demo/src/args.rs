#[derive(schemars::JsonSchema)]
pub struct List {
    /// The pages, by their path.
    // Sorted before it is written.
    pub pages: Vec<String>,
}
