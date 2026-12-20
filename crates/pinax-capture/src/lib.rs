//! Capture: the inbox's one-file captures and named raw files, the inbox findings, and log.md with its slices and
//! rotation (brain.py 6660–6688, 9315–9358, 10961–11022, 14752–14765, 14844–14898, 6576–6596, 9369–9507).

pub mod capture;
pub mod findings;
pub mod inbox;
pub mod log;
pub mod rotate;

use pinax_kernel::relpath::RelPath;

// brain's `pathlib` glob of `<dir>/*.md`: a dot-name included, once each.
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
