use std::hash::Hash;
use std::ops::Range;

use similar::DiffOp;

pub fn ratio_of<T: Hash + Eq + Ord>(a: &[T], b: &[T]) -> f32 {
    let ops = similar::capture_diff_slices(similar::Algorithm::RawMyers, a, b);
    similar::diff_ratio(&ops, a.len(), b.len())
}

pub fn changes<T: Hash + Eq + Ord>(a: &[T], b: &[T]) -> Vec<(Range<usize>, Range<usize>)> {
    similar::capture_diff_slices(similar::Algorithm::RawMyers, a, b)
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
        assert!((ratio_of(&lines("a\nb\nc\nd\n"), &lines("w\nx\ny\nz\n")) - 0.2).abs() < 1e-6);
        assert!((ratio_of::<&str>(&[], &[]) - 1.0).abs() < f32::EPSILON);
        assert!((ratio_of(&["a", "b"], &["a", "c", "b"]) - 0.8).abs() < 1e-6);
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
