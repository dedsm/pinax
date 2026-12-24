use std::collections::BTreeSet;
use std::sync::LazyLock;

use data_encoding::{Encoding, Specification};
use pinax_kernel::date::LocalDateTime;
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::stem;
use pinax_pages::schema::Bucket;
use sha2::{Digest, Sha256};

const ALPHABET: &str = "0123456789abcdefghjkmnpqrstvwxyz";

const LENGTH: usize = 6;

static CROCKFORD: LazyLock<Encoding> = LazyLock::new(|| {
    let mut spec = Specification::new();
    spec.symbols.push_str(ALPHABET);
    spec.encoding().expect("thirty-two distinct symbols")
});

pub fn is_neutral(stem: &str) -> bool {
    stem.strip_prefix("n-").is_some_and(|id| id.len() == LENGTH && id.chars().all(|c| ALPHABET.contains(c)))
}

pub fn taken(listed: &[RelPath]) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for path in listed {
        let text = path.as_str();
        if text.ends_with(".md") {
            names.insert(stem(text).to_owned());
        }
        let parts: Vec<&str> = text.split('/').collect();
        if let [first, folders @ .., _file] = parts.as_slice()
            && Bucket::of_dir(first).is_some()
        {
            names.extend(folders.iter().map(|f| (*f).to_owned()));
        }
    }
    names
}

pub fn derive(shape: &str, at: LocalDateTime, taken: &BTreeSet<String>) -> String {
    (0u64..)
        .map(|n| {
            let digest = Sha256::digest(format!("pinax.neutral/1\0{shape}\0{at}\0{n}"));
            format!("n-{}", &CROCKFORD.encode(&digest)[..LENGTH])
        })
        .find(|id| !taken.contains(id))
        .expect("an id no store has taken")
}

#[cfg(test)]
mod tests {
    use pinax_kernel::date::Date;

    use super::*;

    fn at(hour: u8) -> LocalDateTime {
        let day: Date = "2026-12-16".parse().expect("a date");
        LocalDateTime::new(day, hour, 0, 0).expect("a time")
    }

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    #[test]
    fn an_id_has_the_shape_and_the_same_input_gives_the_same_id() {
        let none = BTreeSet::new();
        let id = derive("series", at(9), &none);
        assert!(is_neutral(&id), "{id}");
        assert_eq!(derive("series", at(9), &none), id);
        assert_ne!(derive("series", at(10), &none), id);
        assert_ne!(derive("evidence", at(9), &none), id);
    }

    #[test]
    fn a_taken_id_is_passed_over() {
        let first = derive("series", at(9), &BTreeSet::new());
        let second = derive("series", at(9), &BTreeSet::from([first.clone()]));
        assert!(is_neutral(&second) && second != first);
    }

    #[test]
    fn the_shape_of_an_id() {
        assert!(is_neutral("n-0000a1") && is_neutral("n-zzzzzz"));
        for not in ["n-0000a", "n-0000a12", "n-0000i1", "n-0000A1", "x-0000a1", "n-0000u1"] {
            assert!(!is_neutral(not), "{not}");
        }
    }

    #[test]
    fn stems_and_bucket_folders_are_taken() {
        let listed = [path("resources/n-0000a1.md"), path("resources/n-0000a2/x.md"), path("raw/f/y.txt")];
        let names = taken(&listed);
        assert!(names.contains("n-0000a1") && names.contains("n-0000a2") && names.contains("x"));
        assert!(!names.contains("f"), "raw/ is no bucket");
    }
}
