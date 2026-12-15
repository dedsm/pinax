//! The planted commands: one, which reads the store through the fs adapter.

use std::process::ExitCode;

use pinax_fs::store::Disk;
use pinax_kernel::date::Date;
use pinax_kernel::store::StoreFiles;
use pinax_pages::page::Page;

pub fn run(store: &str) -> ExitCode {
    let page = Page { due: Some(Date(1)) };
    match Disk.read(store) {
        Some(_) if page.due.is_some() => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}
