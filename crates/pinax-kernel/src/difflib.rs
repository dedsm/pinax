//! The sequence matcher behind every "did you mean" (brain's `difflib.SequenceMatcher` and `get_close_matches`), over
//! the `similar` crate (D-003) rather than a port of CPython's: a suggestion may differ from brain's in an edge case,
//! never in whether a near name is offered for a plain typo. Each caller passes its own cutoff (0.6 for config keys,
//! 0.8 for fields, 0.5 for renames).

use std::hash::Hash;
use std::ops::Range;

use similar::DiffOp;

/// How alike `a` and `b` are, character by character: 2·M / T, where M is the number of characters the two have in
/// common in order and T the characters in both (1.0 for two equal strings, two empty ones included).
pub fn ratio(a: &str, b: &str) -> f32 {
    similar::TextDiff::from_chars(a, b).ratio()
}

/// How alike the sequences `a` and `b` are, item by item (brain's `SequenceMatcher(None, a, b,
/// autojunk=False).ratio()` over lines, as the activity clock pairs renames): 2·M / T, where M is the number of items
/// the two have in common in order and T the items in both (1.0 for two empty sequences).
pub fn ratio_of<T: Hash + Eq + Ord>(a: &[T], b: &[T]) -> f32 {
    let ops = similar::capture_diff_slices(similar::Algorithm::Myers, a, b);
    similar::get_diff_ratio(&ops, a.len(), b.len())
}

/// What turns `a` into `b`, line by line (brain's `SequenceMatcher.get_opcodes()` less its equal runs): each change
/// as the range of `a` it removes and the range of `b` it adds, in order, either empty for a pure insertion or
/// deletion. `similar`'s Myers diff may pair a change differently from CPython's matcher in an edge case; the lines
/// removed and added come out the same.
pub fn changes<T: Hash + Eq + Ord>(a: &[T], b: &[T]) -> Vec<(Range<usize>, Range<usize>)> {
    similar::capture_diff_slices(similar::Algorithm::Myers, a, b)
        .into_iter()
        .filter_map(|op| match op {
            DiffOp::Equal { .. } => None,
            DiffOp::Delete { old_index, old_len, new_index } => {
                Some((old_index..old_index + old_len, new_index..new_index))
            }
            DiffOp::Insert { old_index, new_index, new_len } => {
                Some((old_index..old_index, new_index..new_index + new_len))
            }
            DiffOp::Replace { old_index, old_len, new_index, new_len } => {
                Some((old_index..old_index + old_len, new_index..new_index + new_len))
            }
        })
        .collect()
}

/// The `n` candidates most like `word` whose ratio is at least `cutoff` (between 0 and 1), the closest first.
pub fn close_matches<'a>(word: &str, candidates: &[&'a str], n: usize, cutoff: f32) -> Vec<&'a str> {
    similar::get_close_matches(word, candidates, n, cutoff)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_changes_name_what_is_removed_and_added() {
        let (a, b) = (["x", "a", "b", "c"], ["a", "B", "c", "d"]);
        assert_eq!(changes(&a, &b), [(0..1, 0..0), (2..3, 1..2), (4..4, 3..4)]);
        assert!(changes(&a, &a).is_empty());
    }

    #[test]
    fn the_ratio_of_sequences_counts_common_items() {
        let lines = |t: &'static str| t.split('\n').collect::<Vec<_>>();
        assert!((ratio_of(&lines("a\nb\nc\n"), &lines("a\nb\nc\n")) - 1.0).abs() < f32::EPSILON);
        // 2·1 / 10, the empty last line alike: brain's SequenceMatcher over the same lines gives the same.
        assert!((ratio_of(&lines("a\nb\nc\nd\n"), &lines("w\nx\ny\nz\n")) - 0.2).abs() < 1e-6);
        assert!((ratio_of::<&str>(&[], &[]) - 1.0).abs() < f32::EPSILON);
        assert!((ratio_of(&["a", "b"], &["a", "c", "b"]) - 0.8).abs() < 1e-6);
    }

    #[test]
    fn the_ratio_counts_common_characters() {
        assert!((ratio("abc", "abc") - 1.0).abs() < f32::EPSILON);
        assert!((ratio("", "") - 1.0).abs() < f32::EPSILON);
        assert!(ratio("abc", "xyz").abs() < f32::EPSILON);
        // 2·3 / 7: brain's SequenceMatcher gives the same.
        assert!((ratio("max", "maxx") - 6.0 / 7.0).abs() < 1e-6);
    }

    #[test]
    fn the_closest_candidate_above_the_cutoff_comes_first() {
        let tables = ["day", "due", "limits", "meetings", "notify", "quiet", "reviews", "schema", "tasks", "verify"];
        assert_eq!(close_matches("limit", &tables, 1, 0.6), ["limits"]);
        assert_eq!(close_matches("ordinry", &["focus", "ordinary", "tracking"], 1, 0.6), ["ordinary"]);
        assert_eq!(close_matches("revews", &tables, 3, 0.6), ["reviews"]);
    }

    #[test]
    fn two_thirds_alike_passes_a_cutoff_of_0_6_and_not_0_8() {
        // `dew` and `due`: 2·2 / 6, two thirds.
        assert!((ratio("dew", "due") - 2.0 / 3.0).abs() < 1e-6);
        assert_eq!(close_matches("dew", &["day", "due"], 1, 0.6), ["due"]);
        assert!(close_matches("dew", &["day", "due"], 1, 0.8).is_empty());
    }

    #[test]
    fn nothing_close_enough_is_no_match() {
        let tables = ["day", "due", "limits", "meetings", "notify", "quiet", "reviews", "schema", "tasks", "verify"];
        assert!(close_matches("zzz", &tables, 1, 0.6).is_empty());
        assert!(close_matches("encrypt", &tables, 1, 0.6).is_empty());
        assert!(close_matches("anything", &[], 1, 0.0).is_empty());
    }
}
