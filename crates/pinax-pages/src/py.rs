//! Our own code: D-031, "Python string semantics".

pub(crate) use pinax_kernel::py::{is_space, repr};

pub(crate) fn strip(s: &str) -> &str {
    s.trim_matches(is_space)
}

pub(crate) fn lstrip(s: &str) -> &str {
    s.trim_start_matches(is_space)
}

pub(crate) fn rstrip(s: &str) -> &str {
    s.trim_end_matches(is_space)
}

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
