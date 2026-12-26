use std::collections::BTreeSet;

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_links::resolved::Files;
use pinax_views::page::Dates;

use crate::shared::body::{Piece, Templates, laid_out, linked, names, text};
use crate::shared::known::{mention, words as in_words};

#[derive(Clone, Copy)]
pub struct Reading<'a> {
    pub files: &'a Files,
    pub templates: &'a Templates,
    pub dates: Dates,
    pub unsaid: &'a BTreeSet<RelPath>,
}

impl Reading<'_> {
    pub(crate) fn linked(&self, words: &str) -> Vec<Piece> {
        linked(words, &self.files.in_text(words))
    }

    pub fn summed_up(&self, words: &str) -> Option<String> {
        let said = self.linked(words);
        (!self.names_unsaid(&said)).then(|| in_words(&said))
    }

    pub fn told(&self, log: Vec<(Option<Date>, String)>) -> Vec<(Option<Date>, String)> {
        log.into_iter().filter(|(_, words)| !self.names_unsaid(&self.linked(words))).collect()
    }

    pub fn mention(&self, text: &str, path: &RelPath) -> Option<String> {
        mention(&self.laid_out(text), path, |said| !self.names_unsaid(said))
    }

    pub fn said_on(&self, path: &RelPath, words: &str) -> String {
        in_words(&about(self.linked(words), path.as_str()))
    }

    pub(crate) fn laid_out(&self, text: &str) -> Vec<Piece> {
        laid_out(text, self.files, self.templates)
    }

    pub(crate) fn uncommented(&self, text: &str) -> Vec<Piece> {
        laid_out(text, self.files, &Templates::every())
    }

    pub(crate) fn names_unsaid(&self, said: &[Piece]) -> bool {
        names(said, self.unsaid, self.files)
    }
}

pub(crate) fn about(line: Vec<Piece>, path: &str) -> Vec<Piece> {
    let [Piece::Page { path: to, .. }, Piece::Text { text: rest }, ..] = line.as_slice() else { return line };
    let rest = rest.trim_start();
    match rest.strip_prefix([':', '—']).map(str::trim_start) {
        Some(rest) if to == path && !(rest.is_empty() && line.len() == 2) => {
            std::iter::once(text(rest)).chain(line[2..].iter().cloned()).collect()
        }
        _ => line,
    }
}
