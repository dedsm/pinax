use std::collections::BTreeSet;

use stop_words::{Language, get};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words(Vec<String>);

impl Words {
    pub fn of(asked: &str) -> Option<Words> {
        let asked = asked.to_lowercase().replace('’', "'");
        let mut seen = BTreeSet::new();
        let all: Vec<&str> = asked.unicode_words().filter(|word| seen.insert(*word)).collect();
        let small = get(Language::English);
        let telling: Vec<&str> = all.iter().copied().filter(|word| !small.contains(word)).collect();
        let kept = if telling.is_empty() { all } else { telling };
        (!kept.is_empty()).then(|| Words(kept.into_iter().map(str::to_owned).collect()))
    }

    pub fn only(&self, places: &BTreeSet<usize>) -> Words {
        let kept = self.0.iter().enumerate().filter(|(place, _)| places.contains(place));
        Words(kept.map(|(_, word)| word.clone()).collect())
    }

    pub fn as_slice(&self) -> &[String] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(asked: &str) -> Vec<String> {
        Words::of(asked).map(|words| words.0).unwrap_or_default()
    }

    #[test]
    fn the_small_words_are_passed_over_unless_they_are_all_there_is() {
        assert_eq!(words("What does the Ferry do, and the port doesn’t?"), ["ferry", "port"]);
        assert_eq!(words("to be"), ["to", "be"]);
        assert_eq!(words("work at home"), ["work", "home"]);
    }

    #[test]
    fn a_word_is_asked_once_and_signs_are_no_words() {
        assert_eq!(words("BOAT-1 \"boat\" (v1.2) *"), ["boat", "1", "v1.2"]);
        assert_eq!(words(" ?! "), Vec::<String>::new());
    }
}
