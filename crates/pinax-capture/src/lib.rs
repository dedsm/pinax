#![cfg_attr(test, allow(clippy::too_many_lines))]

pub mod capture;
pub mod findings;
pub mod inbox;
pub mod log;
pub mod report;
pub mod rotate;

use pinax_kernel::relpath::RelPath;

pub(crate) fn markdown_in<'f>(files: &'f [RelPath], dir: &str) -> Vec<&'f RelPath> {
    let mut found: Vec<&RelPath> = files
        .iter()
        .filter(|f| {
            f.as_str()
                .strip_prefix(dir)
                .and_then(|rest| rest.strip_prefix('/'))
                .is_some_and(|name| name.ends_with(".md") && !name.contains('/'))
        })
        .collect();
    found.sort();
    found.dedup();
    found
}
