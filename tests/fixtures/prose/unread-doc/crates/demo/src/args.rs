/// A verb's flags, which clap prints nowhere.
#[derive(clap::Args)]
pub struct Flags {
    /// How many to list.
    #[arg(long)]
    pub limit: Option<u32>,
}
