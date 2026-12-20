//! The RelocationHook: what another context adds to `mv` (brain.py 5034–5048 `_refuse_sensitive_move`, 4848–4892 N2's
//! `_mv_n2_conflict` and `_print_mv_commit_plan`, 5193–5208 `_retag_hints`). The move itself is Links' (`relocate`);
//! a context whose pages need more is a hook the composition root hands it: Meetings' `relocate::Guard` refuses a
//! sensitive page a readable name and works out N2's commit order, Tasks prints the dstask retag hints a renamed
//! person or series needs.

use pinax_kernel::refusal::Refusal;
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::Page;

/// A move as the hooks see it: computed, nothing written yet.
#[derive(Clone, Copy, Debug)]
pub struct Moving<'a> {
    /// The page's old path.
    pub from: &'a RelPath,
    /// Its new path (its stem the new one; a rename when it differs from `from`'s).
    pub to: &'a RelPath,
    /// Its frontmatter at its new path, `updated` stamped; none when it has none.
    pub page: Option<&'a Page>,
    /// The files whose links the move rewrites, by path (the moved page among them when it links itself).
    pub rewritten: &'a [RelPath],
}

/// The lines a hook prints once the move is written and index.md rebuilt: each on stdout or on stderr.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Said {
    pub out: Vec<String>,
    pub err: Vec<String>,
}

/// What a context adds to a move.
pub trait RelocationHook {
    /// A refusal of moving the page at `from`, first, before the destination is read; none lets the move go on.
    fn refuse(&self, from: &RelPath) -> Option<Refusal> {
        let _ = from;
        None
    }

    /// Once the move is computed and before anything is written: a refusal of it, or the lines it prints last.
    fn moving(&self, moving: &Moving<'_>) -> Result<Said, Refusal> {
        let _ = moving;
        Ok(Said::default())
    }
}
