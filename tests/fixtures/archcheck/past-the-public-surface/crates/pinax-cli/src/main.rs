//! The planted composition root, importing a module the pages context does not publish.

use std::process::ExitCode;

use pinax_fs::store::Disk;
use pinax_kernel::date::Date;
use pinax_kernel::store::StoreFiles;
use pinax_pages::internal::helper;
use pinax_pages::page::Page;

fn main() -> ExitCode {
    let store = std::env::args().nth(1).or_else(|| std::env::var("PINAX_DIR").ok()).unwrap_or_default();
    let page = Page { path: None, due: Some(Date(u32::from(helper()))) };
    match Disk.read(&store) {
        Some(_) if page.due.is_some() => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}
