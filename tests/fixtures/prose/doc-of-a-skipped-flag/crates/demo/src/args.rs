#[derive(clap::Args)]
pub struct Flags {
    /// How many to list.
    #[arg(long)]
    pub limit: Option<u32>,
    /// What the root reads for itself.
    #[arg(skip)]
    pub read: bool,
}
