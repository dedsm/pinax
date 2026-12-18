//! The argv surface: the global flags and the verbs, parsed by clap. Flags are exact, never abbreviated (decision
//! d-001); a usage error is clap's, on stderr, exit 2.

use std::ffi::OsString;
use std::path::PathBuf;

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use pinax_encryption::refusal::CommandClass;

/// A local-first second brain that coding agents keep.
#[derive(Debug, Parser)]
#[command(name = "pinax", version, subcommand_required = true)]
pub struct Cli {
    /// The store for this run (before the verb), as PINAX_DIR sets it; wins over PINAX_DIR.
    ///
    /// Taken as given, an empty value included: the root refuses an empty one (`--store needs a path`, exit 1) as
    /// brain does, where clap's own check would make it a usage error.
    #[arg(long, value_name = "PATH")]
    pub store: Option<OsString>,

    #[command(subcommand)]
    pub command: Command,
}

/// The verbs.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Today's date (YYYY-MM-DD) on the clock this run uses: the authoritative "now", never inferred from the store.
    Today,
    /// The CLI's store format and the store's stamp (.pinax-version): exits 0 only when they are equal; with --stamp,
    /// writes the stamp.
    Version(VersionArgs),
    /// The settings in force (pinax.toml, then this machine's local.toml): each value and where it came from.
    Config(ConfigArgs),
    /// The store's encryption: its state (off, plain, locked or unlocked), why, and the remedy.
    Encrypt(EncryptArgs),
    /// Repair-on-drift in place: rewrite pages' frontmatter canonically (synonyms, sorted tags, owner, references,
    /// scaffold dates) and fill empty .gitkeep files.
    Normalize(NormalizeArgs),
    /// Lint the store's internal links (broken or ambiguous [[wikilinks]] are errors, relative markdown links
    /// warnings); with --to, list the pages that link to a page instead.
    Links(LinksArgs),
    /// Validate the store (the gate): its configuration, every page's frontmatter, its links and PERSONAL.md; a
    /// locked or plain store fails.
    Check(CheckArgs),
    /// Rebuild index.md's generated region from the pages' frontmatter, and the "Where they appear" column of
    /// mocs/people.md and mocs/orgs.md; with --check, say what is stale instead.
    Reindex(ReindexArgs),
}

impl Command {
    /// What the verb does with the store, which decides what a locked or plain store refuses it (the encryption
    /// context's table). Each verb states its class here, once, beside its name.
    pub fn class(&self) -> CommandClass {
        match self {
            // check judges the store's state itself (G1), as brain's guard leaves it to.
            Command::Today | Command::Encrypt(_) | Command::Check(_) => CommandClass::Other,
            Command::Version(args) if args.stamp => CommandClass::Writer,
            Command::Version(_) => CommandClass::Other,
            Command::Config(args) if args.defaults => CommandClass::Other,
            Command::Config(_) => CommandClass::PageReader,
            Command::Normalize(_) => CommandClass::Writer,
            Command::Links(args) if args.page().is_some() && args.json => CommandClass::ContractRead,
            Command::Links(_) => CommandClass::PageReader,
            Command::Reindex(args) if args.check => CommandClass::PageReader,
            Command::Reindex(_) => CommandClass::Writer,
        }
    }
}

/// `version`'s flags.
#[derive(Debug, clap::Args)]
pub struct VersionArgs {
    /// Write the stamp: .pinax-version, at the format this CLI writes.
    #[arg(long)]
    pub stamp: bool,
}

/// `encrypt`'s flags: `--status`, its one mode so far, is required.
#[derive(Debug, clap::Args)]
pub struct EncryptArgs {
    /// Unlocked, locked or plain, why, and the remedy.
    #[arg(long, required = true)]
    pub status: bool,
    /// With --status: the state as JSON.
    #[arg(long)]
    pub json: bool,
}

/// `normalize`'s arguments.
#[derive(Debug, clap::Args)]
pub struct NormalizeArgs {
    /// The files to normalize, from the working directory; none: every page, and every empty .gitkeep.
    pub paths: Vec<PathBuf>,
}

/// `links`' flags.
#[derive(Debug, clap::Args)]
pub struct LinksArgs {
    /// List the pages linking to PAGE (a slug or a path) instead of linting.
    #[arg(long, value_name = "PAGE")]
    pub to: Option<String>,
    /// Relative markdown links (warnings) fail the lint too.
    #[arg(long)]
    pub strict: bool,
    /// The lint's errors and warnings as JSON; with --to, the pinax.links/1 document.
    #[arg(long)]
    pub json: bool,
}

impl LinksArgs {
    /// The page `--to` names: none when it is not given or empty (brain tests it for truth, so an empty one lints).
    pub fn page(&self) -> Option<&str> {
        self.to.as_deref().filter(|to| !to.is_empty())
    }
}

/// `check`'s arguments.
#[derive(Debug, clap::Args)]
pub struct CheckArgs {
    /// The pages to check, from the working directory; none: every page, then the store's links and PERSONAL.md.
    pub paths: Vec<PathBuf>,
    /// Warnings fail the check too.
    #[arg(long)]
    pub strict: bool,
}

/// `reindex`'s flags.
#[derive(Debug, clap::Args)]
pub struct ReindexArgs {
    /// Write nothing: exit 1, naming the stale files, when reindex would change any.
    #[arg(long)]
    pub check: bool,
}

/// `config`'s flags.
#[derive(Debug, clap::Args)]
pub struct ConfigArgs {
    /// Validate pinax.toml and local.toml: every error on stderr, exit 1 on any.
    #[arg(long)]
    pub check: bool,
    /// The settings in force as JSON.
    #[arg(long)]
    pub json: bool,
    /// Print the scaffold: every store key and its default, commented out (a new store's pinax.toml).
    #[arg(long)]
    pub defaults: bool,
}

/// A parsed command line, with the verb's name as clap knows it: the one source of a verb's name, for refusals that
/// name it (brain's guard names `args.cmd`, argparse's own).
#[derive(Debug)]
pub struct Invocation {
    pub cli: Cli,
    pub verb: String,
}

impl Invocation {
    /// The process's arguments, parsed; a usage error is clap's, on stderr, exit 2 (as `Cli::parse` gives it).
    pub fn parse() -> Invocation {
        let matches = Cli::command().get_matches();
        // `subcommand_required` holds: a match without a verb never gets here.
        let verb = matches.subcommand_name().unwrap_or_default().to_owned();
        let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.format(&mut Cli::command()).exit());
        Invocation { cli, verb }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_line_is_well_formed() {
        Cli::command().debug_assert();
    }

    #[test]
    fn each_verb_states_its_class() {
        let class = |argv: &[&str]| Cli::try_parse_from(argv).map(|c| c.command.class()).ok();
        assert_eq!(class(&["pinax", "config"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "config", "--json"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "config", "--defaults"]), Some(CommandClass::Other));
        assert_eq!(class(&["pinax", "encrypt", "--status"]), Some(CommandClass::Other));
        assert_eq!(class(&["pinax", "today"]), Some(CommandClass::Other));
        assert_eq!(class(&["pinax", "version"]), Some(CommandClass::Other));
        assert_eq!(class(&["pinax", "version", "--stamp"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "normalize"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "normalize", "a.md", "b.md"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "links"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "links", "--json"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "links", "--to", "p"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "links", "--to", "p", "--json"]), Some(CommandClass::ContractRead));
        assert_eq!(class(&["pinax", "links", "--to", "", "--json"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "check"]), Some(CommandClass::Other));
        assert_eq!(class(&["pinax", "check", "--strict", "projects/p.md"]), Some(CommandClass::Other));
        assert_eq!(class(&["pinax", "reindex"]), Some(CommandClass::Writer));
        assert_eq!(class(&["pinax", "reindex", "--check"]), Some(CommandClass::PageReader));
        assert_eq!(class(&["pinax", "encrypt"]), None, "--status is required");
    }
}
