use std::sync::LazyLock;

use data_encoding::{Encoding, Specification};
use sha2::{Digest, Sha256};

const ALPHABET: &str = "0123456789abcdefghjkmnpqrstvwxyz";

static CROCKFORD: LazyLock<Encoding> = LazyLock::new(|| {
    let mut spec = Specification::new();
    spec.symbols.push_str(ALPHABET);
    spec.encoding().expect("thirty-two distinct symbols")
});

pub fn is_an_id(text: &str, length: usize) -> bool {
    text.len() == length && text.chars().all(|c| ALPHABET.contains(c))
}

pub fn first_free(of: &str, length: usize, is_taken: impl Fn(&str) -> bool) -> String {
    (0u64..)
        .map(|n| CROCKFORD.encode(&Sha256::digest(format!("{of}\0{n}")))[..length].to_owned())
        .find(|id| !is_taken(id))
        .expect("an id that is not taken")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_is_made_from_what_it_is_of_and_again_while_it_is_taken() {
        let first = first_free("a", 6, |_| false);
        assert!(is_an_id(&first, 6), "{first}");
        assert_eq!(first_free("a", 6, |_| false), first);
        assert_ne!(first_free("b", 6, |_| false), first);
        let second = first_free("a", 6, |id| id == first);
        assert!(is_an_id(&second, 6) && second != first, "{second}");
    }

    #[test]
    fn an_id_has_its_length_and_no_letter_that_reads_as_another() {
        assert!(is_an_id("0000a1", 6) && is_an_id("zzzz", 4));
        for not in ["0000a", "0000a12", "0000i1", "0000A1", "0000u1"] {
            assert!(!is_an_id(not, 6), "{not}");
        }
    }
}
