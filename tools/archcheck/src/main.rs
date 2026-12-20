//! archcheck: the architecture declaration (`docs/design/architecture/architecture.toml`) enforced on the tree in the
//! working directory, its files as git sees them and its Cargo workspace.
//!
//!   archcheck           checks A1-A5; exit 0 when every rule holds (notes fail nothing), 1 naming each crossing
//!   archcheck --write   writes the generated files (A5): the clippy.toml files and the loop's table of the
//!                       declaration, whatever else the tree crosses
//!
//! Exit 2 is a usage error or a tree it cannot read (no declaration, cargo or git failing).
//!
//! A1 every path is in exactly one context's `paths`, each context's published parts name files of its own (a note
//! while what they name is not written yet), and the glossary is a file of the tree (paths.rs); each decision record's
//! number is its own, in the tree and against origin/main (decisions.rs). A2 a crate's dependencies on Pinax crates are among
//! its reads, and equal them once the declaration says parity (deps.rs, D-004, D-025). A3 imports go through declared
//! surfaces (surface.rs). A4 no domain crate depends on an adapter (deps.rs). A5 the clippy.toml bans (clippy.rs) and
//! the build loop's table of the declaration (table.rs) are what the declaration generates.

mod clippy;
mod decisions;
mod declaration;
mod deps;
mod paths;
mod report;
mod surface;
mod table;

use std::path::Path;
use std::process::ExitCode;

use declaration::Declaration;
use deps::Workspace;
use paths::Owners;
use report::Report;

const USAGE: &str = "usage: archcheck [--write]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let write = match args.as_slice() {
        [] => false,
        [flag] if flag == "--write" => true,
        [flag] if flag == "-h" || flag == "--help" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(Path::new("."), write) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("archcheck: {e}");
            ExitCode::from(2)
        }
    }
}

/// Checks (or, with `write`, generates) the tree at `root`; whether every rule holds.
fn run(root: &Path, write: bool) -> Result<bool, String> {
    let text = std::fs::read_to_string(root.join(declaration::PATH))
        .map_err(|e| format!("reading {}: {e}", declaration::PATH))?;
    let declaration = Declaration::parse(&text)?;
    let owners = Owners::new(&declaration)?;
    let ws = Workspace::load(root, &declaration, &owners)?;
    let mut generated = clippy::generate(&declaration, &ws);
    generated.push(table::generate(&declaration));
    if write {
        for change in clippy::write(root, &generated, &ws)? {
            println!("archcheck: {change}");
        }
        return Ok(true);
    }
    let files = paths::files(root)?;
    let mut report = Report::default();
    paths::check(&files, &owners, &mut report);
    paths::check_published(&declaration, &files, &owners, &mut report);
    paths::check_glossary(&declaration, &files, &mut report);
    decisions::check(root, &files, &mut report);
    deps::check_reads(&declaration, &ws, &mut report);
    deps::check_adapters(&declaration, &ws, &mut report);
    surface::check(root, &declaration, &ws, &files, &mut report);
    clippy::check(root, &generated, &ws, &mut report);
    print!("{report}");
    Ok(report.holds())
}
