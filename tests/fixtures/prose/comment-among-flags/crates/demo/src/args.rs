#[derive(clap::Args)]
pub struct Flags {
    /// How many to list.
    // The most a page holds.
    #[arg(long)]
    pub limit: Option<u32>,
}
