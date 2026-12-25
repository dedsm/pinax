use std::collections::BTreeSet;

use pinax_kernel::relpath::RelPath;
use pinax_links::resolved::Files;
use pinax_views::changed::{Parts, is_never_news};
use pinax_views::work::ListName;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::body::{Piece, laid_out, linked, names, text};
use crate::marks::{Block, Mark, compared, fresh, merged};
use crate::sheet::Sheet;

pub use crate::body::Templates;
use crate::body::headings;

/// A markdown file of the store as its screen shows it: `tab` is all the browser keeps of it beside its address, the
/// app's name when there is none. `version` is what the browser names to say that it was seen, when that is kept.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PageScreen {
    pub title: String,
    pub retitled: Option<Mark>,
    pub tab: Option<String>,
    pub list: Option<ListName>,
    pub is_page: bool,
    pub takes_notes: bool,
    pub version: Option<String>,
    pub laid: Laid,
}

/// How a page is laid out: as its fields, its body and what is beside it, or as a sheet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Laid {
    Plain(Plain),
    Sheet(Box<Sheet>),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Plain {
    pub fields: Vec<FieldShown>,
    pub body: Vec<Piece>,
    pub beside: Beside,
}

/// A field of the page's frontmatter.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct FieldShown {
    pub key: String,
    pub name: String,
    pub value: Vec<Piece>,
    pub mark: Option<Mark>,
}

/// What stands beside a page: the pages that link to it, those above it, the nearest first, and its log.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Beside {
    pub linked: Vec<Linked>,
    pub above: Vec<Above>,
    pub log: Vec<Logged>,
}

/// A page by its title.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Titled {
    pub path: String,
    pub title: String,
}

/// A page above this one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Above {
    pub page: Titled,
    pub mark: Option<Mark>,
}

/// A line of the log that names this page.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Logged {
    pub line: Vec<Piece>,
    pub mark: Option<Mark>,
}

/// A page that links to this one: the fields that hold the link, then the lines of its body that do.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Linked {
    pub from: Titled,
    pub fields: Vec<String>,
    pub lines: Vec<String>,
    pub mark: Option<Mark>,
}

impl Titled {
    pub fn new(path: &RelPath, title: &str) -> Titled {
        Titled { path: path.to_string(), title: title.to_owned() }
    }
}

impl FieldShown {
    pub fn new(name: String, values: &[String], files: &Files) -> FieldShown {
        FieldShown::named(&name.clone(), name, values, files)
    }

    pub(crate) fn named(key: &str, name: String, values: &[String], files: &Files) -> FieldShown {
        let shown = values.iter().map(|value| linked(value, &files.in_field(key, value)));
        let mut value: Vec<Piece> = Vec::new();
        for piece in shown.collect::<Vec<_>>().join(&Piece::Text { text: ", ".to_owned() }) {
            match (value.last_mut(), piece) {
                (Some(Piece::Text { text }), Piece::Text { text: more }) => text.push_str(&more),
                (_, piece) => value.push(piece),
            }
        }
        FieldShown { key: key.to_owned(), name, value, mark: None }
    }
}

impl Beside {
    pub fn without(mut self, unsaid: &BTreeSet<RelPath>, files: &Files) -> Beside {
        self.linked.retain(|linked| unsaid.iter().all(|page| page.as_str() != linked.from.path));
        for linked in &mut self.linked {
            linked.lines.retain(|line| !names(&[text(line.as_str())], unsaid, files));
        }
        self.log.retain(|logged| !names(&logged.line, unsaid, files));
        self
    }
}

impl Logged {
    pub fn new(line: &str, files: &Files) -> Logged {
        let entry = line.strip_prefix("- ").unwrap_or(line);
        Logged { line: linked(entry, &files.in_text(entry)), mark: None }
    }
}

impl Titled {
    pub(crate) fn link(&self) -> Piece {
        Piece::Page { path: self.path.clone(), text: self.title.clone() }
    }
}

impl Block for FieldShown {
    fn kin(&self, other: &FieldShown) -> bool {
        self.name == other.name
    }

    fn words(&self) -> String {
        self.name.clone()
    }

    fn changed(self, was: &FieldShown) -> FieldShown {
        let mark = Some(Mark::Changed { was: was.value.clone() });
        FieldShown { value: fresh(&was.value, &self.value), mark, ..self }
    }

    fn added(self) -> FieldShown {
        FieldShown { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> FieldShown {
        FieldShown { value: Vec::new(), mark: Some(Mark::Gone { was: self.value }), ..self }
    }
}

impl Block for Above {
    fn kin(&self, other: &Above) -> bool {
        self.page.path == other.page.path
    }

    fn words(&self) -> String {
        self.page.path.clone()
    }

    fn changed(self, was: &Above) -> Above {
        Above { mark: Some(Mark::Changed { was: vec![was.page.link()] }), ..self }
    }

    fn added(self) -> Above {
        Above { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> Above {
        Above { mark: Some(Mark::Gone { was: vec![self.page.link()] }), ..self }
    }
}

impl Block for Logged {
    fn kin(&self, _: &Logged) -> bool {
        false
    }

    fn words(&self) -> String {
        String::new()
    }

    fn changed(self, _: &Logged) -> Logged {
        self
    }

    fn added(self) -> Logged {
        Logged { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> Logged {
        Logged { mark: Some(Mark::Gone { was: self.line }), line: Vec::new() }
    }
}

impl Linked {
    fn whole(&self) -> Vec<Piece> {
        let mut whole = vec![Piece::Paragraph { holds: vec![self.from.link()] }];
        let said = self.fields.iter().chain(&self.lines);
        whole.extend(said.map(|said| Piece::Paragraph { holds: vec![Piece::Text { text: said.clone() }] }));
        whole
    }
}

impl Block for Linked {
    fn kin(&self, other: &Linked) -> bool {
        self.from.path == other.from.path
    }

    fn words(&self) -> String {
        self.from.path.clone()
    }

    fn changed(self, was: &Linked) -> Linked {
        Linked { mark: Some(Mark::Changed { was: was.whole() }), ..self }
    }

    fn added(self) -> Linked {
        Linked { mark: Some(Mark::New), ..self }
    }

    fn gone(self) -> Linked {
        Linked { mark: Some(Mark::Gone { was: self.whole() }), ..self }
    }
}

impl PageScreen {
    pub(crate) fn since(&self, was: &PageScreen) -> PageScreen {
        let retitled = Mark::Changed { was: vec![Piece::Text { text: was.title.clone() }] };
        PageScreen {
            title: self.title.clone(),
            retitled: (self.title != was.title).then_some(retitled),
            tab: self.tab.clone(),
            list: self.list,
            is_page: self.is_page,
            takes_notes: self.takes_notes,
            version: self.version.clone(),
            laid: match (&was.laid, &self.laid) {
                (Laid::Plain(was), Laid::Plain(now)) => Laid::Plain(now.since(was)),
                (Laid::Sheet(was), Laid::Sheet(now)) => Laid::Sheet(Box::new(now.since(was))),
                _ => self.laid.clone(),
            },
        }
    }
}

pub(crate) fn told<T: Clone + PartialEq>(was: T, stood: &T, now: &T) -> T {
    if stood == now { was } else { now.clone() }
}

impl PageScreen {
    pub(crate) fn told(&self, was: PageScreen, stood: &PageScreen) -> PageScreen {
        PageScreen {
            title: told(was.title, &stood.title, &self.title),
            laid: match (was.laid, &stood.laid, &self.laid) {
                (Laid::Plain(was), Laid::Plain(stood), Laid::Plain(now)) => Laid::Plain(now.told(&was, stood)),
                (Laid::Sheet(was), Laid::Sheet(stood), Laid::Sheet(now)) => {
                    Laid::Sheet(Box::new(now.told(*was, stood)))
                }
                _ => self.laid.clone(),
            },
            ..self.clone()
        }
    }
}

pub(crate) fn fields_since(was: &[FieldShown], now: &[FieldShown]) -> Vec<FieldShown> {
    let as_it_is = |field: FieldShown| match is_never_news(&field.key) {
        true => now.iter().find(|now| now.name == field.name).cloned(),
        false => Some(field),
    };
    compared(was, now).into_iter().filter_map(as_it_is).collect()
}

impl Plain {
    fn told(&self, was: &Plain, stood: &Plain) -> Plain {
        let (before, stand, beside) = (&was.beside, &stood.beside, &self.beside);
        Plain {
            fields: merged(&was.fields, &stood.fields, &self.fields),
            body: merged(&was.body, &stood.body, &self.body),
            beside: Beside {
                linked: merged(&before.linked, &stand.linked, &beside.linked),
                above: merged(&before.above, &stand.above, &beside.above),
                log: merged(&before.log, &stand.log, &beside.log),
            },
        }
    }

    fn since(&self, was: &Plain) -> Plain {
        Plain {
            fields: fields_since(&was.fields, &self.fields),
            body: compared(&was.body, &self.body),
            beside: Beside {
                linked: compared(&was.beside.linked, &self.beside.linked),
                above: compared(&was.beside.above, &self.beside.above),
                log: compared(&was.beside.log, &self.beside.log),
            },
        }
    }
}

pub fn body(text: &str, title: &str, files: &Files, templates: &Templates) -> Vec<Piece> {
    laid_out(past_title(text, title), files, templates)
}

pub fn parts(text: &str, title: &str) -> Parts {
    let from = text.len() - past_title(text, title).len();
    let headings = headings(text).into_iter().filter(|heading| heading.at >= from).collect();
    Parts { from, headings }
}

fn past_title<'t>(text: &'t str, title: &str) -> &'t str {
    let opening = text.trim_start_matches(['\r', '\n']);
    let (first, rest) = opening.split_once('\n').unwrap_or((opening, ""));
    if first.strip_prefix("# ").is_some_and(|heading| heading.trim() == title.trim()) { rest } else { text }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_s_parts_begin_after_its_title_whatever_names_it() {
        let named = |text: &str, title: &str| {
            let parts = parts(text, title);
            (parts.from, parts.headings.into_iter().map(|heading| heading.name).collect::<Vec<_>>())
        };
        assert_eq!(named("# port\nIn.\n\n## One\n", "port"), (7, vec!["One".to_owned()]));
        assert_eq!(named("# port\nIn.\n\n## One\n", "The port"), (0, vec!["port".to_owned(), "One".to_owned()]));
    }

    #[test]
    fn a_heading_that_only_repeats_the_title_is_left_out() {
        for (text, past) in [
            ("\n# A b\n\ntext\n", "\ntext\n"),
            ("# A b", ""),
            ("\n# A bc\n", "\n# A bc\n"),
            ("\n## A b\n", "\n## A b\n"),
            ("text\n# A b\n", "text\n# A b\n"),
        ] {
            assert_eq!(past_title(text, "A b"), past, "{text:?}");
        }
    }

    #[test]
    fn a_fields_values_are_told_apart_and_each_link_is_its_own() {
        let files = Files::of(&[RelPath::new("projects/a.md").expect("a path")]);
        let shown = FieldShown::new("links".to_owned(), &["[[a".to_owned(), "a]]".to_owned()], &files);
        let text = |text: &str| Piece::Text { text: text.to_owned() };
        assert_eq!(shown.value, [text("[[a, a]]")]);
    }

    #[test]
    fn a_field_never_news_is_known_in_a_screen_that_came_back_from_the_browser() {
        let files = Files::of(&[]);
        let field = |key: &str, name: &str| FieldShown::named(key, name.to_owned(), &["1".to_owned()], &files);
        let drawn = vec![field("review_cycle", "Reviewed every"), field("tags", "Tags")];
        let sent = serde_json::to_string(&drawn).expect("JSON");
        let back: Vec<FieldShown> = serde_json::from_str(&sent).expect("the same");
        assert_eq!(back, drawn);
        let marked = fields_since(&back, &[]);
        assert_eq!(marked.iter().map(|field| field.name.as_str()).collect::<Vec<_>>(), ["Tags"]);
    }

    #[test]
    fn what_stands_around_a_body_is_marked_by_its_name() {
        let text = |text: &str| vec![Piece::Text { text: text.to_owned() }];
        let field = |name: &str, value: &str| FieldShown {
            key: name.to_owned(),
            name: name.to_owned(),
            value: text(value),
            mark: None,
        };
        let titled = |path: &str, title: &str| Titled { path: path.to_owned(), title: title.to_owned() };
        let above = |path: &str, title: &str| Above { page: titled(path, title), mark: None };
        let linked = |path: &str, line: &str| Linked {
            from: titled(path, "L"),
            fields: Vec::new(),
            lines: vec![line.to_owned()],
            mark: None,
        };
        let logged = |line: &str| Logged { line: text(line), mark: None };
        let screen = |title: &str, plain: &Plain| PageScreen {
            title: title.to_owned(),
            retitled: None,
            tab: None,
            list: None,
            is_page: true,
            takes_notes: true,
            version: None,
            laid: Laid::Plain(plain.clone()),
        };
        let was = Plain {
            fields: vec![field("next", "a"), field("due", "b")],
            body: Vec::new(),
            beside: Beside {
                linked: vec![linked("l", "x"), linked("m", "y")],
                above: vec![above("p", "P")],
                log: vec![logged("one")],
            },
        };
        let now = Plain {
            fields: vec![field("due", "c"), field("tags", "d")],
            beside: Beside {
                linked: vec![linked("l", "z"), linked("n", "y")],
                above: vec![above("p", "Q")],
                log: vec![logged("two"), logged("one")],
            },
            ..was.clone()
        };
        assert_eq!(screen("A", &was).since(&screen("A", &was)), screen("A", &was));
        let PageScreen { retitled, laid: Laid::Plain(marked), .. } = screen("B", &now).since(&screen("A", &was)) else {
            panic!("a plain page stays one")
        };
        let changed = |was: &str| Some(Mark::Changed { was: text(was) });
        assert_eq!(retitled, changed("A"));
        let fields: Vec<_> = marked.fields.iter().map(|field| (field.name.as_str(), field.mark.clone())).collect();
        assert_eq!(
            fields,
            [("next", Some(Mark::Gone { was: text("a") })), ("due", changed("b")), ("tags", Some(Mark::New))]
        );
        let how = |mark: &Option<Mark>| match mark {
            None => "same",
            Some(Mark::New) => "new",
            Some(Mark::Changed { .. }) => "changed",
            Some(Mark::Gone { .. }) => "gone",
        };
        let linked: Vec<_> = marked.beside.linked.iter().map(|at| (at.from.path.as_str(), how(&at.mark))).collect();
        assert_eq!(linked, [("l", "changed"), ("m", "gone"), ("n", "new")]);
        assert_eq!(how(&marked.beside.above[0].mark), "changed");
        assert_eq!(marked.beside.log.iter().map(|line| how(&line.mark)).collect::<Vec<_>>(), ["new", "same"]);
    }
}
