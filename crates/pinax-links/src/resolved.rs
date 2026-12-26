use std::collections::BTreeMap;
use std::ops::Range;

use pinax_kernel::relpath::RelPath;
use pinax_pages::page::strip;

use crate::lint::{Problem, Universe};
use crate::wikilink::{Written, is_bare_parent, written, written_in_body};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum To {
    File(RelPath),
    None,
    Several,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub at: Range<usize>,
    pub shown: String,
    pub to: To,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub at: Range<usize>,
    pub target: Range<usize>,
    pub to: To,
}

pub struct Files {
    universe: Universe,
    titles: BTreeMap<RelPath, String>,
}

impl Files {
    pub fn of(listed: &[RelPath]) -> Files {
        Files { universe: Universe::of(listed), titles: BTreeMap::new() }
    }

    pub fn titled(self, titles: BTreeMap<RelPath, String>) -> Files {
        Files { titles, ..self }
    }

    pub fn in_body(&self, body: &str) -> Vec<Link> {
        written_in_body(body).into_iter().map(|link| self.link(link, body)).collect()
    }

    pub fn in_text(&self, text: &str) -> Vec<Link> {
        written(text).into_iter().map(|link| self.link(link, text)).collect()
    }

    pub fn places(&self, text: &str) -> Vec<Place> {
        let place = |link: Written| Place { to: self.to(&link.target), target: link.to, at: link.at };
        written(text).into_iter().map(place).collect()
    }

    pub fn in_field(&self, key: &str, value: &str) -> Vec<Link> {
        let target = strip(value);
        if is_bare_parent(key, target) {
            let to = self.to(target);
            return vec![Link { at: 0..value.len(), shown: self.named(&to, target), to }];
        }
        self.in_text(value)
    }

    fn link(&self, link: Written, text: &str) -> Link {
        let to = self.to(&link.target);
        let shown = link.words(text).map_or_else(|| self.named(&to, link.name(text)), str::to_owned);
        Link { shown, to, at: link.at }
    }

    fn named(&self, to: &To, name: &str) -> String {
        let title = if let To::File(path) = to { self.titles.get(path) } else { None };
        title.map_or(name, String::as_str).to_owned()
    }

    fn to(&self, target: &str) -> To {
        match self.universe.file(target).map(|path| RelPath::new(&path)) {
            Ok(Ok(path)) => To::File(path),
            Err(Problem::Ambiguous { .. }) => To::Several,
            Ok(Err(_)) | Err(_) => To::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    #[test]
    fn a_link_goes_to_the_one_file_it_names() {
        let listed = ["projects/a.md", "areas/dup.md", "goals/dup.md", "log.md", "raw/x.md", "tmp/t.md", "raw/n.txt"];
        let files = Files::of(&listed.map(path));
        let body = "[[a]] [[areas/dup|d]] [[dup]] [[log]] [[raw/x#h]] [[t]] [[n]] `[[a]]`";
        let to: Vec<To> = files.in_body(body).into_iter().map(|link| link.to).collect();
        let file = |text: &str| To::File(path(text));
        let named = [file("projects/a.md"), file("areas/dup.md"), To::Several, file("log.md"), file("raw/x.md")];
        assert_eq!(to, [&named[..], &[To::None, To::None]].concat());
        assert_eq!(files.in_text("`[[a]]`").len(), 1, "a field has no verbatim span");
    }

    #[test]
    fn a_link_with_no_words_of_its_own_reads_as_the_title_of_its_page_when_one_is_given() {
        let titles = BTreeMap::from([(path("projects/a.md"), "The boat".to_owned())]);
        let files = Files::of(&["projects/a.md", "projects/b.md"].map(path)).titled(titles);
        let shown = |links: Vec<Link>| links.into_iter().map(|link| link.shown).collect::<Vec<_>>();
        let body = "[[a]] [[a#part]] [[a|her]] [[a| ]] [[b#part]] [[c]]";
        assert_eq!(shown(files.in_body(body)), ["The boat", "The boat", "her", "The boat", "b#part", "c"]);
        assert_eq!(shown(files.in_field("parent", "a")), ["The boat"]);
    }

    #[test]
    fn a_link_is_told_where_it_and_what_it_names_stand_in_code_too() {
        let files = Files::of(&[path("projects/a.md")]);
        let text = "é [[a#part|her]] `[[b]]`";
        let told = files.places(text).into_iter().map(|of| (text[of.at].to_owned(), text[of.target].to_owned(), of.to));
        let to = |at: &str, target: &str, to: To| (at.to_owned(), target.to_owned(), to);
        let named = [to("[[a#part|her]]", "a", To::File(path("projects/a.md"))), to("[[b]]", "b", To::None)];
        assert_eq!(told.collect::<Vec<_>>(), named);
    }

    #[test]
    fn a_bare_parent_is_a_link_and_no_other_bare_value_is() {
        let files = Files::of(&[path("projects/hub.md")]);
        let hub = Link { at: 0..4, shown: "hub".to_owned(), to: To::File(path("projects/hub.md")) };
        assert_eq!(files.in_field("parent", " hub"), [hub]);
        assert_eq!(files.in_field("source", "hub"), []);
        assert_eq!(files.in_field("parent", ""), []);
        assert_eq!(files.in_field("parent", "[[hub]]").len(), 1);
    }
}
