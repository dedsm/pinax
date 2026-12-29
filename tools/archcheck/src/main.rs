#![cfg_attr(test, allow(clippy::too_many_lines))]

mod clippy;
mod comments;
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

const USAGE: &str = "usage: archcheck [--write | --comments [<root>]]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let write = match args.as_slice() {
        [] => false,
        [flag] if flag == "--write" => true,
        [flag] if flag == "--comments" => return ended(refuse_comments(Path::new("."))),
        [flag, root] if flag == "--comments" => return ended(refuse_comments(Path::new(root))),
        [flag] if flag == "-h" || flag == "--help" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    ended(run(Path::new("."), write))
}

fn ended(held: Result<bool, String>) -> ExitCode {
    match held {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("archcheck: {e}");
            ExitCode::from(2)
        }
    }
}

fn refuse_comments(root: &Path) -> Result<bool, String> {
    let refused = comments::refused(root, &paths::files(root)?)?;
    for comment in &refused {
        println!("{comment}");
    }
    Ok(refused.is_empty())
}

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
