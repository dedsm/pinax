//! The RelocationHook: what another context adds to `mv` (brain.py 5034–5048, `_refuse_sensitive_move`, and
//! 5193–5208, `_retag_hints`). The move itself is Links' (`relocate`); a context whose pages need more is a hook the
//! composition root hands it: Meetings refuses a sensitive page a readable name (ST31's `--neutral`), Tasks prints the
//! dstask retag hints a renamed person or series needs (ST25).

use pinax_kernel::refusal::Refusal;
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::Page;

/// What a context adds to a move.
pub trait RelocationHook {
    /// A refusal of moving the page at `from`, before anything is written; none lets the move go on.
    fn refuse(&self, from: &RelPath) -> Option<Refusal> {
        let _ = from;
        None
    }

    /// The lines printed once the page is moved and renamed, last, `page` being its frontmatter at its new path and
    /// `old` and `new` its stems.
    fn renamed(&self, page: &Page, old: &str, new: &str) -> Vec<String> {
        let _ = (page, old, new);
        Vec::new()
    }
}
