//! The planted composition root: it reads every context and adapter through their surfaces, and the environment.

use std::process::ExitCode;

use pinax_fs::store::Disk;
use pinax_kernel::date::Date;
use pinax_kernel::store::StoreFiles;
use pinax_pages::page::Page;

fn main() -> ExitCode {
    let store = std::env::args().nth(1).or_else(|| std::env::var("PINAX_DIR").ok()).unwrap_or_default();
    let page = Page { due: Some(Date(1)) };
    match Disk.read(&store) {
        Some(_) if page.due.is_some() => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}
