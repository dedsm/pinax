//! git's `-z` listings, split here once: the NUL-separated paths of `ls-files`, `diff --name-only` and `diff-files`,
//! and the records of `ls-files -s` and `ls-tree`. Every path is a raw name, never quoted (no port of brain's
//! `_git_unquote`, D-003).

use pinax_kernel::relpath::RelPath;

/// The fields of a `-z` listing, less the empty one its closing NUL leaves.
pub(crate) fn fields(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    bytes.split(|b| *b == 0).filter(|f| !f.is_empty())
}

/// The paths of a `-z` listing as text, a byte that is not UTF-8 replaced.
pub(crate) fn names(bytes: &[u8]) -> impl Iterator<Item = String> + '_ {
    fields(bytes).map(|n| String::from_utf8_lossy(n).into_owned())
}

/// The store paths of a `-z` listing: a path that is not UTF-8 or not a store path names no page and holds no sign
/// Pinax reads.
pub(crate) fn store_paths(bytes: &[u8]) -> impl Iterator<Item = RelPath> + '_ {
    fields(bytes).filter_map(|p| std::str::from_utf8(p).ok()).filter_map(|p| RelPath::new(p).ok())
}

/// One entry of `git ls-tree -z` (`<mode> SP <type> SP <id> TAB <path>`) or `git ls-files -s -z`
/// (`<mode> SP <id> SP <stage> TAB <path>`): its three words and its path.
pub(crate) fn entries(bytes: &[u8]) -> impl Iterator<Item = ([&str; 3], &str)> {
    fields(bytes).filter_map(|record| {
        let record = std::str::from_utf8(record).ok()?;
        let (meta, path) = record.split_once('\t')?;
        let mut words = meta.split(' ');
        Some(([words.next()?, words.next()?, words.next()?], path))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_listing_is_split_once_into_its_paths() {
        let out = b"a.md\0caf\xe9.md\0tab\tname.md\0../out\0";
        assert_eq!(names(out).collect::<Vec<_>>(), ["a.md", "caf\u{fffd}.md", "tab\tname.md", "../out"]);
        let paths: Vec<String> = store_paths(out).map(|p| p.to_string()).collect();
        assert_eq!(paths, ["a.md", "tab\tname.md"], "not UTF-8, or no store path: no page");
        assert_eq!(fields(b"").count(), 0);
    }

    #[test]
    fn an_entry_is_three_words_and_a_path() {
        let out = b"100644 blob 1111 0\ta b.md\0no tab\x00100644 2222 0\tc.md\0";
        let found: Vec<([&str; 3], &str)> = entries(out).collect();
        assert_eq!(found, [(["100644", "blob", "1111"], "a b.md"), (["100644", "2222", "0"], "c.md")]);
    }
}
