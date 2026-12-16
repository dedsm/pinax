//! PERSONAL.md, the owner's standing instructions to agents (brain.py 2666–2695, `_personal_findings`): present (a
//! warning when it is not), small (it is loaded in every session: a warning past 8 KiB), and no page (frontmatter is
//! an error). Its links are the link lint's, with every page's.

use pinax_kernel::finding::Finding;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};

use crate::rules;

/// The owner's standing instructions, at the store's root.
pub const PERSONAL_FILE: RelPath = RelPath::from_static("PERSONAL.md");

/// The largest PERSONAL.md that is not a warning, in bytes (brain's `PERSONAL_MAX_BYTES`).
const PERSONAL_MAX_BYTES: usize = 8 * 1024;

/// What PERSONAL.md, read from `files`, breaks.
pub fn personal(files: &dyn StoreFiles) -> Vec<Finding> {
    let at = &PERSONAL_FILE;
    let text = match files.read_text(at) {
        Ok(text) => text,
        Err(ReadError::Missing) => {
            let why = "missing — `pinax sync` creates it from the template; it holds your own standing instructions \
                       to agents";
            return vec![Finding::warning(rules::PERSONAL, at, why)];
        }
        Err(e) => return vec![Finding::error(rules::PERSONAL, at, format!("cannot be read: {e}"))],
    };
    let mut found = Vec::new();
    let size = text.len();
    if size > PERSONAL_MAX_BYTES {
        let why = format!(
            "{size} bytes (> {PERSONAL_MAX_BYTES}) — it is loaded in every session; keep the instructions short and \
             link to pages for facts"
        );
        found.push(Finding::warning(rules::PERSONAL, at, why));
    }
    if text.starts_with("---\n") {
        let why = "has YAML frontmatter — it is instructions, not a page: remove the block";
        found.push(Finding::error(rules::PERSONAL, at, why));
    }
    found
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::{CRYPT_HEADER, MemoryStore};

    use super::*;

    fn said(files: &MemoryStore) -> Vec<String> {
        personal(files).iter().map(ToString::to_string).collect()
    }

    #[test]
    fn personal_md_is_small_and_no_page() {
        assert_eq!(said(&MemoryStore::new().with(PERSONAL_FILE, "hi\n")), Vec::<String>::new());
        assert_eq!(said(&MemoryStore::new()).len(), 1);
        assert_eq!(
            said(&MemoryStore::new().with(PERSONAL_FILE, CRYPT_HEADER)),
            ["PERSONAL.md: cannot be read: still ciphertext"]
        );
        assert_eq!(said(&MemoryStore::new().with(PERSONAL_FILE, "x".repeat(8192))), Vec::<String>::new());
        let big = format!("---\n{}", "x".repeat(8192));
        assert_eq!(said(&MemoryStore::new().with(PERSONAL_FILE, big)).len(), 2);
    }
}
