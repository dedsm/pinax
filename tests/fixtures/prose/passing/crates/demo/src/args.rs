/// What the program is for.
#[derive(clap::Parser)]
pub struct Cli {
    /// The store.
    #[arg(long)]
    pub store: Option<String>,
    #[command(subcommand)]
    pub verb: Verb,
}

#[derive(clap::Subcommand)]
pub enum Verb {
    /// Lists the pages.
    List {
        /// How many to list.
        #[arg(long)]
        limit: Option<u32>,
    },
}

#[derive(Clone, clap::ValueEnum)]
pub enum Kind {
    /// A page with an end.
    Project,
}

/// The rows of one list.
#[derive(schemars::JsonSchema)]
pub struct List {
    /// The pages, by their path.
    pub pages: Vec<String>,
}
