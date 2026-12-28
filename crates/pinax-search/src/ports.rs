use std::collections::BTreeMap;

use pinax_kernel::relpath::RelPath;

use crate::passages::{Cut, Passage};
use crate::words::Words;

pub type Digest = [u8; 32];

pub struct Kept {
    pub path: RelPath,
    pub digest: Digest,
    pub cut: Cut,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weight {
    pub words: usize,
    pub much: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Speaks {
    pub path: String,
    pub weight: Weight,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Near {
    pub passage: Passage,
    pub weight: Weight,
}

pub trait Database {
    fn held(&self) -> Result<BTreeMap<String, Digest>, String>;

    fn keep(&self, read: &[Kept], gone: &[&str]) -> Result<(), String>;

    fn each_once(&self, words: &Words) -> Result<Words, String>;

    fn speaking(&self, words: &Words) -> Result<Vec<Speaks>, String>;

    fn nearest(&self, words: &Words, path: &RelPath) -> Result<Vec<Near>, String>;
}

#[cfg(test)]
pub(crate) mod memory {
    use std::cell::RefCell;
    use std::collections::BTreeSet;

    use super::*;

    #[derive(Default)]
    pub(crate) struct MemoryDatabase {
        pub(crate) held: RefCell<BTreeMap<String, (Digest, Cut)>>,
        pub(crate) read: RefCell<Vec<Vec<String>>>,
    }

    fn weight(text: &str, words: &Words) -> Option<Weight> {
        let text = text.to_lowercase();
        let words = words.as_slice().iter().filter(|word| text.contains(word.as_str())).count();
        (words > 0).then(|| Weight { words, much: words as f64 / text.len() as f64 })
    }

    impl Database for MemoryDatabase {
        fn held(&self) -> Result<BTreeMap<String, Digest>, String> {
            Ok(self.held.borrow().iter().map(|(path, (digest, _))| (path.clone(), *digest)).collect())
        }

        fn keep(&self, read: &[Kept], gone: &[&str]) -> Result<(), String> {
            let mut held = self.held.borrow_mut();
            held.retain(|path, _| !gone.contains(&path.as_str()));
            held.extend(read.iter().map(|kept| (kept.path.to_string(), (kept.digest, kept.cut.clone()))));
            self.read.borrow_mut().push(read.iter().map(|kept| kept.path.to_string()).collect());
            Ok(())
        }

        fn each_once(&self, words: &Words) -> Result<Words, String> {
            let mut seen = BTreeSet::new();
            let forms = words.as_slice().iter().map(|word| word.trim_end_matches('s')).enumerate();
            Ok(words.only(&forms.filter(|(_, form)| seen.insert(*form)).map(|(place, _)| place).collect()))
        }

        fn speaking(&self, words: &Words) -> Result<Vec<Speaks>, String> {
            let all = |cut: &Cut| {
                let texts = cut.passages.iter().map(|passage| passage.text.as_str()).chain([cut.title.as_str()]);
                texts.collect::<Vec<_>>().join(" ")
            };
            let held = self.held.borrow();
            let speaks = held.iter().filter_map(|(path, (_, cut))| Some((path.clone(), weight(&all(cut), words)?)));
            Ok(speaks.map(|(path, weight)| Speaks { path, weight }).collect())
        }

        fn nearest(&self, words: &Words, path: &RelPath) -> Result<Vec<Near>, String> {
            let held = self.held.borrow();
            let passages = held.get(path.as_str()).map(|(_, cut)| cut.passages.clone()).unwrap_or_default();
            let near = |passage: Passage| weight(&passage.text, words).map(|weight| Near { passage, weight });
            Ok(passages.into_iter().filter_map(near).collect())
        }
    }
}
