//! What brain's frontmatter bytes rest on from Python's `str`: `strip`, and `repr` of a list of strings (what
//! `str(value)` gives when `normalize` reads a list where it expects text), over the kernel's `isspace` and `repr`
//! (D-003).

pub(crate) use pinax_kernel::py::{is_space, repr};

/// `s.strip()`.
pub(crate) fn strip(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// `s.lstrip()`.
pub(crate) fn lstrip(s: &str) -> &str {
    s.trim_start_matches(is_space)
}

/// `s.rstrip()`.
pub(crate) fn rstrip(s: &str) -> &str {
    s.trim_end_matches(is_space)
}

/// `str(items)`: Python's `repr` of a list of strings, `['a', 'b']`.
pub(crate) fn repr_list(items: &[String]) -> String {
    let inner: Vec<String> = items.iter().map(|s| repr(s)).collect();
    format!("[{}]", inner.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_s_strip() {
        assert_eq!(strip("\u{1c} a b\u{a0}"), "a b");
        assert_eq!(lstrip("  # x "), "# x ");
    }

    #[test]
    fn a_list_reads_as_python_prints_it() {
        let list = |items: &[&str]| repr_list(&items.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
        assert_eq!(list(&[]), "[]");
        assert_eq!(list(&["a", "b"]), "['a', 'b']");
        assert_eq!(list(&["it's"]), "[\"it's\"]");
        assert_eq!(list(&["'\""]), "['\\'\"']");
        assert_eq!(list(&["a\\b", "\u{1}", "é"]), "['a\\\\b', '\\x01', 'é']");
    }
}
