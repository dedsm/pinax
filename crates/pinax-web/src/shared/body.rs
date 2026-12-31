use std::collections::BTreeSet;

use pinax_kernel::relpath::RelPath;
use pinax_links::headings::headings;
use pinax_links::resolved::{Files, Link, To};
use pinax_links::wikilink::as_we_read;
use pinax_views::change::milestone::MilestoneShown;
use pinax_views::changed::Parts;
use pinax_views::page::{Day, MeetingPart, has_the_name_of_one_of, leads_to_one_of, names_one_of, shown_of};
use pulldown_cmark::{CowStr, Event, LinkType, Parser, Tag, TextMergeWithOffset};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::shared::known::opens;
use crate::shared::marks::Mark;

const DEEPEST: usize = 16;

const PRIVATE: &str = "a private page";

const OPENS: &str = "<!--";

const CLOSES: &str = "-->";

const OUTSIDE: [&str; 3] = ["http://", "https://", "mailto:"];

/// What a section says beside its heading: how many of its milestones are reached, and of how many, or when its page
/// was last checked.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Caption {
    pub said: String,
    pub part: Option<Part>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Part {
    pub done: usize,
    pub of: usize,
}

/// A piece of a text, laid out as markdown says. What it holds is text, never markup. A `line` is an item's words, a
/// `marked` one a block that changed, and a `fresh` one what of it differs. The `steps` are a list of milestones, in
/// which a step that is no milestone is `reached` neither way and one that can be changed says which `milestone` it is,
/// and a `decision` holds its title, a heading, then its
/// reason. The `topics` are those of a meeting, each a `topic` by its words as written, `carried` from an earlier
/// meeting when it says so. A `yet` stands where nothing is written, and says so.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "is", rename_all = "lowercase")]
pub enum Piece {
    Text { text: String },
    Code { text: String },
    Break,
    Tick { done: bool },
    Rule,
    Block { holds: Vec<Piece> },
    Line { holds: Vec<Piece> },
    Paragraph { holds: Vec<Piece> },
    Heading { level: u8, part: Option<MeetingPart>, caption: Option<Caption>, holds: Vec<Piece> },
    Quote { holds: Vec<Piece> },
    List { start: Option<u64>, holds: Vec<Piece> },
    Item { holds: Vec<Piece> },
    Steps { holds: Vec<Piece> },
    Step { reached: Option<bool>, next: bool, at: Option<Day>, milestone: Option<MilestoneShown>, holds: Vec<Piece> },
    Decision { struck: bool, at: Option<Day>, holds: Vec<Piece> },
    Topics { holds: Vec<Piece> },
    Topic { topic: String, ticked: bool, struck: bool, stays: bool, carried: Option<String>, holds: Vec<Piece> },
    Table { holds: Vec<Piece> },
    Row { holds: Vec<Piece> },
    Cell { head: bool, holds: Vec<Piece> },
    Stress { holds: Vec<Piece> },
    Strong { holds: Vec<Piece> },
    Struck { holds: Vec<Piece> },
    Outside { to: String, holds: Vec<Piece> },
    Page { path: String, text: String },
    Nowhere { text: String, why: String },
    Yet { text: String },
    Kept { part: MeetingPart },
    Marked { mark: Mark, holds: Vec<Piece> },
    Fresh { holds: Vec<Piece> },
}

#[derive(Clone, Debug, Default)]
pub struct Templates {
    known: BTreeSet<String>,
    is_every: bool,
}

pub(crate) fn spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

// D-052
fn comment(text: &str) -> Option<std::ops::Range<usize>> {
    let from = text.find(OPENS)?;
    let to = text[from..].find(CLOSES)?;
    Some(from..from + to + CLOSES.len())
}

impl Templates {
    pub fn of<'t>(texts: impl IntoIterator<Item = &'t str>) -> Templates {
        let mut found = BTreeSet::new();
        for mut text in texts {
            while let Some(at) = comment(text) {
                found.insert(spaced(&text[at.clone()]));
                text = &text[at.end..];
            }
        }
        Templates { known: found, is_every: false }
    }

    pub(crate) fn every() -> Templates {
        Templates { known: BTreeSet::new(), is_every: true }
    }

    fn cut(&self, marked: &str, as_written: impl Fn(&str) -> String) -> String {
        let mut kept = String::new();
        let mut rest = marked;
        while let Some(at) = comment(rest) {
            kept.push_str(&rest[..at.start]);
            if !self.is_every && !self.known.contains(&spaced(&as_written(&rest[at.clone()]))) {
                kept.push_str(&rest[at.clone()]);
            }
            rest = &rest[at.end..];
        }
        kept + rest
    }
}

pub(crate) fn names(pieces: &[Piece], pages: &BTreeSet<RelPath>, files: &Files) -> bool {
    !pages.is_empty()
        && pieces.iter().any(|piece| match piece {
            Piece::Page { path, .. } => pages.iter().any(|page| page.as_str() == path),
            Piece::Text { text } | Piece::Code { text } => names_one_of(pages, text, files),
            _ => names(piece.inner(), pages, files),
        })
}

pub(crate) fn text(text: impl Into<String>) -> Piece {
    Piece::Text { text: text.into() }
}

fn link(link: &Link) -> Piece {
    let shown = link.shown.clone();
    let nowhere = |why: &str| Piece::Nowhere { text: shown.clone(), why: why.to_owned() };
    match &link.to {
        To::File(path) => Piece::Page { path: path.to_string(), text: shown.clone() },
        To::None => nowhere("no such page"),
        To::Several => nowhere("more than one page"),
    }
}

pub fn linked(value: &str, links: &[Link]) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut from = 0;
    for found in links {
        pieces.extend([text(&value[from..found.at.start]), link(found)]);
        from = found.at.end;
    }
    pieces.push(text(&value[from..]));
    pieces.retain(|piece| *piece != text(""));
    pieces
}

struct Marked<'a> {
    source: &'a str,
    links: &'a [Link],
    private: &'a BTreeSet<RelPath>,
    mark: char,
}

impl<'a> Marked<'a> {
    fn new(source: &'a str, links: &'a [Link], private: &'a BTreeSet<RelPath>) -> Marked<'a> {
        let used: BTreeSet<char> = source.chars().collect();
        let mark = ('\u{e000}'..='\u{f8ff}').find(|mark| !used.contains(mark)).unwrap_or('\u{e000}');
        Marked { source, links, private, mark }
    }

    fn is_private(&self, link: &Link) -> bool {
        leads_to_one_of(self.private, link, self.source)
    }

    fn text(&self) -> String {
        let mut marked = String::with_capacity(self.source.len());
        let mut from = 0;
        for (n, link) in self.links.iter().enumerate() {
            marked.push_str(&self.source[from..link.at.start]);
            marked.push_str(&format!("{0}{n}{0}", self.mark));
            from = link.at.end;
        }
        marked.push_str(&self.source[from..]);
        marked
    }

    fn told(&self, marked: &str, link: impl Fn(&Link) -> Piece) -> Vec<Piece> {
        let mut told: Vec<Piece> = Vec::new();
        for (at, part) in marked.split(self.mark).enumerate() {
            let named = if at % 2 == 1 { part.parse().ok().and_then(|n: usize| self.links.get(n)) } else { None };
            told.push(match named {
                Some(named) if self.is_private(named) => text(PRIVATE),
                Some(named) => link(named),
                None => text(part),
            });
        }
        told.retain(|piece| *piece != text(""));
        told
    }

    fn as_written(&self, marked: &str) -> String {
        self.told(marked, |link| text(&self.source[link.at.clone()])).iter().map(words).collect()
    }
}

fn words(piece: &Piece) -> &str {
    match piece {
        Piece::Text { text } => text,
        _ => "",
    }
}

struct Open<'a> {
    tag: Option<Tag<'a>>,
    holds: Vec<Piece>,
}

pub(crate) fn is_inline(piece: &Piece) -> bool {
    use Piece::{Break, Code, Nowhere, Outside, Page, Stress, Strong, Struck, Text, Tick};
    matches!(
        piece,
        Text { .. }
            | Code { .. }
            | Break
            | Tick { .. }
            | Stress { .. }
            | Strong { .. }
            | Struck { .. }
            | Outside { .. }
            | Page { .. }
            | Nowhere { .. }
    )
}

fn in_lines(holds: Vec<Piece>) -> Vec<Piece> {
    let mut lines = Vec::new();
    for piece in holds {
        match lines.last_mut() {
            Some(Piece::Line { holds }) if is_inline(&piece) => holds.push(piece),
            _ if is_inline(&piece) => lines.push(Piece::Line { holds: vec![piece] }),
            _ => lines.push(piece),
        }
    }
    lines
}

struct Builder<'a> {
    marked: &'a Marked<'a>,
    templates: &'a Templates,
    open: Vec<Open<'a>>,
    markup: String,
}

fn says_nothing(piece: &Piece) -> bool {
    match piece {
        Piece::Text { text } => text.trim().is_empty(),
        Piece::Break => true,
        _ => false,
    }
}

fn is_link(tag: &Tag<'_>) -> bool {
    matches!(tag, Tag::Link { .. } | Tag::Image { .. })
}

impl<'a> Builder<'a> {
    fn within(&self, wanted: impl Fn(&Tag<'_>) -> bool) -> bool {
        self.open.iter().filter_map(|open| open.tag.as_ref()).any(wanted)
    }

    fn on_top(&self) -> &[Piece] {
        self.open.first().map_or(&[], |open| &open.holds)
    }

    fn add(&mut self, pieces: impl IntoIterator<Item = Piece>) {
        if let Some(open) = self.open.last_mut() {
            open.holds.extend(pieces);
        }
    }

    fn say(&mut self, marked: &str) {
        let told = if self.within(|tag| matches!(tag, Tag::CodeBlock(_))) {
            vec![text(self.marked.as_written(marked))]
        } else if self.within(is_link) {
            self.marked.told(marked, |link| text(&*link.shown))
        } else {
            self.marked.told(marked, link)
        };
        self.add(told);
    }

    fn read(&mut self, event: Event<'a>) {
        match event {
            Event::Start(tag) => {
                let tag = (self.open.len() <= DEEPEST).then_some(tag);
                self.open.push(Open { tag, holds: Vec::new() });
            }
            Event::End(_) => self.close(),
            Event::Text(said) => self.say(&said),
            Event::InlineHtml(said) => {
                let kept = self.kept(&said);
                self.say(&kept);
            }
            Event::Html(said) => self.markup.push_str(&said),
            Event::Code(said) => self.add([Piece::Code { text: self.marked.as_written(&said) }]),
            Event::SoftBreak => self.add([text(" ")]),
            Event::HardBreak => self.add([Piece::Break]),
            Event::Rule => self.add([Piece::Rule]),
            Event::TaskListMarker(done) => self.add([Piece::Tick { done }]),
            Event::FootnoteReference(_) | Event::InlineMath(_) | Event::DisplayMath(_) => {}
        }
    }

    fn kept(&self, marked: &str) -> String {
        self.templates.cut(marked, |written| self.marked.as_written(written))
    }

    fn say_markup(&mut self) {
        let markup = std::mem::take(&mut self.markup);
        let kept = self.kept(&markup);
        for (n, line) in kept.trim().lines().enumerate() {
            if n > 0 {
                self.add([Piece::Break]);
            }
            self.say(line);
        }
    }

    fn close(&mut self) {
        self.say_markup();
        let Some(Open { tag, mut holds }) = self.open.pop() else { return };
        let is_block = matches!(
            tag,
            Some(Tag::Paragraph | Tag::HtmlBlock | Tag::Heading { .. } | Tag::BlockQuote(_) | Tag::List(_) | Tag::Item)
        );
        if is_block && holds.iter().all(says_nothing) {
            return;
        }
        let made = match tag {
            Some(Tag::Paragraph | Tag::HtmlBlock) => Piece::Paragraph { holds },
            Some(Tag::Heading { level, .. }) => Piece::Heading { level: level as u8, part: None, caption: None, holds },
            Some(Tag::BlockQuote(_)) => Piece::Quote { holds },
            Some(Tag::CodeBlock(_)) => {
                let code: String = holds.iter().map(words).collect();
                Piece::Block { holds: vec![text(code.strip_suffix('\n').unwrap_or(&code))] }
            }
            Some(Tag::List(start)) => Piece::List { start, holds },
            Some(Tag::Item) => Piece::Item { holds: in_lines(holds) },
            Some(Tag::Table(_)) => Piece::Table { holds },
            Some(Tag::TableHead | Tag::TableRow) => Piece::Row { holds },
            Some(Tag::TableCell) => Piece::Cell { head: self.within(|tag| *tag == Tag::TableHead), holds },
            Some(Tag::Emphasis) => Piece::Stress { holds },
            Some(Tag::Strong) => Piece::Strong { holds },
            Some(Tag::Strikethrough) => Piece::Struck { holds },
            Some(Tag::Link { link_type, dest_url, .. }) => return self.goes(link_type, &dest_url, holds),
            Some(Tag::Image { link_type, dest_url, .. }) => {
                if holds.is_empty() {
                    holds.push(text(self.marked.as_written(&dest_url)));
                }
                return self.goes(link_type, &dest_url, holds);
            }
            _ => return self.add(holds),
        };
        self.add([made]);
    }

    fn goes(&mut self, link_type: LinkType, to: &CowStr<'_>, mut holds: Vec<Piece>) {
        let to = self.marked.as_written(to);
        let to = if link_type == LinkType::Email { format!("mailto:{to}") } else { to };
        if self.within(is_link) {
            return self.add(holds);
        }
        if OUTSIDE.iter().any(|scheme| to.get(..scheme.len()).is_some_and(|start| start.eq_ignore_ascii_case(scheme))) {
            return self.add([Piece::Outside { to, holds }]);
        }
        if has_the_name_of_one_of(self.marked.private, &to) {
            return self.add([text(PRIVATE)]);
        }
        if !to.is_empty() && holds != [text(&*to)] {
            holds.push(text(format!(" ({to})")));
        }
        self.add(holds);
    }
}

pub fn laid_out(body: &str, files: &Files, templates: &Templates) -> Vec<Piece> {
    laid_out_without(&BTreeSet::new(), body, files, templates)
}

pub(crate) fn laid_out_without(
    private: &BTreeSet<RelPath>,
    body: &str,
    files: &Files,
    templates: &Templates,
) -> Vec<Piece> {
    laid(private, body, files, templates).pieces
}

pub(crate) struct Laid {
    pub(crate) pieces: Vec<Piece>,
    pub(crate) ticks: Vec<usize>,
    pub(crate) headings: Vec<usize>,
}

fn laid(private: &BTreeSet<RelPath>, body: &str, files: &Files, templates: &Templates) -> Laid {
    let body = &*shown_of(body);
    let links = files.in_body(body);
    let marked = Marked::new(body, &links, private);
    let source = marked.text();
    let open = vec![Open { tag: None, holds: Vec::new() }];
    let mut builder = Builder { marked: &marked, templates, open, markup: String::new() };
    let (mut ticks, mut headings) = (Vec::new(), Vec::new());
    let line = |at: usize| source[..at].matches('\n').count() + 1;
    for (event, at) in TextMergeWithOffset::new(Parser::new_ext(&source, as_we_read()).into_offset_iter()) {
        if matches!(event, Event::TaskListMarker(_)) {
            ticks.push(line(at.start));
        }
        let before = builder.on_top().len();
        builder.read(event);
        if let [heading] = &builder.on_top()[before..]
            && opens(heading)
        {
            headings.push(line(at.start));
        }
    }
    Laid { pieces: builder.open.pop().map(|open| open.holds).unwrap_or_default(), ticks, headings }
}

pub fn body(text: &str, title: &str, files: &Files, templates: &Templates) -> Vec<Piece> {
    past_its_title(text, title, files, templates).pieces
}

pub(crate) fn past_its_title(text: &str, title: &str, files: &Files, templates: &Templates) -> Laid {
    let body = past_title(text, title);
    let above = text[..text.len() - body.len()].matches('\n').count();
    let Laid { pieces, ticks, headings } = laid(&BTreeSet::new(), body, files, templates);
    let in_the_text = |lines: Vec<usize>| lines.into_iter().map(|line| line + above).collect();
    Laid { pieces, ticks: in_the_text(ticks), headings: in_the_text(headings) }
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
    use pinax_kernel::relpath::RelPath;
    use pinax_links::headings::SECTION;
    use pinax_links::resolved::Files;

    use super::*;

    fn read(body: &str) -> Vec<Piece> {
        let files = Files::of(&[RelPath::new("projects/a.md").expect("a path")]);
        laid_out(body, &files, &Templates::default())
    }

    fn page(shown: &str) -> Piece {
        Piece::Page { path: "projects/a.md".to_owned(), text: shown.to_owned() }
    }

    fn paragraph(holds: Vec<Piece>) -> Piece {
        Piece::Paragraph { holds }
    }

    #[test]
    fn a_link_to_a_private_page_says_neither_its_words_nor_its_name_however_it_is_written() {
        let path = |text: &str| RelPath::new(text).expect("a path");
        let files = Files::of(&["resources/pay.md", "resources/two/pay.md", "projects/a.md"].map(path));
        let private = BTreeSet::from([path("resources/pay.md")]);
        for written in [
            "[[pay]]",
            "[[pay|her pay]]",
            "[[resources/pay|her pay]]",
            "[[resources/pay.md|her pay]]",
            "[[resources/pay.md]]",
            "[[old/pay|her pay]]",
            "[[old/pay #talk|her pay]]",
            "[[pay #talk]]",
            "[[ old/Pay.md #talk | her pay ]]",
            "[[old/pay\\|her pay]]",
            "[her pay](/resources/pay.md)",
            "[her pay](../resources/pay.md#the-talk)",
            "[her pay](pay)",
            "![her pay](resources/pay.md)",
        ] {
            let laid = laid_out_without(&private, &format!("{written} [[a]]"), &files, &Templates::default());
            assert_eq!(laid, [paragraph(vec![text(PRIVATE), text(" "), page("a")])], "{written}");
        }
    }

    #[test]
    fn the_headings_are_those_the_page_is_laid_out_by() {
        let body = "In.\n\n  ## One ##\n\n```\n## Not\n```\n\nRisks\n-----\n\n> ## Quoted\n\n<!--\n## Hidden\n-->\n\n# Two `x`\n\n### Deep\n\n##\n";
        let found = headings(body);
        let named: Vec<&str> = found.iter().map(|heading| heading.name.as_str()).collect();
        assert_eq!(named, ["One", "Risks", "Two `x`"]);
        let starts: Vec<&str> =
            found.iter().map(|heading| body[heading.at..].lines().next().unwrap_or_default()).collect();
        assert_eq!(starts, ["  ## One ##", "Risks", "# Two `x`"]);
        let laid = laid_out(body, &Files::of(&[]), &Templates::default());
        let opens = |piece: &&Piece| matches!(piece, Piece::Heading { level, .. } if *level <= SECTION);
        assert_eq!(laid.iter().filter(opens).count(), found.len());
    }

    #[test]
    fn a_wikilink_is_whole_whatever_markdown_makes_of_its_characters() {
        let cell = |head, piece| Piece::Cell { head, holds: vec![piece] };
        let row = |holds| Piece::Row { holds };
        assert_eq!(
            read("| x |\n|-|\n| [[a|*A*]] |\n"),
            [Piece::Table { holds: vec![row(vec![cell(true, text("x"))]), row(vec![cell(false, page("*A*"))])] }]
        );
        assert_eq!(read("*[[a|_b]]*"), [paragraph(vec![Piece::Stress { holds: vec![page("_b")] }])]);
        assert_eq!(read("    [[a]]\n"), [Piece::Block { holds: vec![text("[[a]]")] }]);
        assert_eq!(read("``[[a]]``"), [paragraph(vec![Piece::Code { text: "[[a]]".to_owned() }])]);
    }

    #[test]
    fn a_wikilink_inside_a_link_is_its_words_and_in_an_address_as_written() {
        let outside = |to: &str, holds| Piece::Outside { to: to.to_owned(), holds };
        assert_eq!(
            read("[see [[a|A]] **[[a]]**](https://x/[[a]])"),
            [paragraph(vec![outside(
                "https://x/[[a]]",
                vec![text("see "), text("A"), text(" "), Piece::Strong { holds: vec![text("a")] }]
            )])]
        );
        assert_eq!(read("<me@x.org>"), [paragraph(vec![outside("mailto:me@x.org", vec![text("me@x.org")])])]);
        assert_eq!(
            read("[![b](i.png)](HTTPS://x)"),
            [paragraph(vec![outside("HTTPS://x", vec![text("b")])])],
            "an image inside a link is its words"
        );
        assert_eq!(read("![](i.png)"), [paragraph(vec![text("i.png")])]);
    }

    #[test]
    fn a_mark_the_body_already_holds_is_not_taken_for_a_link() {
        let body = "\u{e000}0\u{e000} [[a]]";
        assert_eq!(read(body), [paragraph(vec![text("\u{e000}0\u{e000} "), page("a")])]);
    }

    #[test]
    fn markup_is_text_line_by_line() {
        assert_eq!(
            read("<div>\n[[a]]\n</div>\n"),
            [paragraph(vec![text("<div>"), Piece::Break, page("a"), Piece::Break, text("</div>")])]
        );
    }

    #[test]
    fn a_template_s_comment_is_left_out_with_what_held_it_alone_and_no_other() {
        let files = Files::of(&[RelPath::new("projects/a.md").expect("a path")]);
        let templates = Templates::of(["\n<!-- One [[a]]\n     line. -->\n<!-- Two -->\n"]);
        let read = |body: &str| laid_out(body, &files, &templates);
        for gone in [
            "<!-- One [[a]] line. -->\n",
            "<!--  Two  -->",
            "- <!-- Two -->\n",
            "> <!-- One [[a]]\n> line. -->\n",
            "<!-- Two --> <!-- Two -->\n",
        ] {
            assert_eq!(read(gone), [], "{gone:?}");
        }
        assert_eq!(read("a <!-- Two -->b"), [paragraph(vec![text("a "), text("b")])]);
        assert_eq!(read("<!-- Two. -->"), [paragraph(vec![text("<!-- Two. -->")])]);
        assert_eq!(read("<!-- Two -->\n<!-- Three"), [paragraph(vec![text("<!-- Three")])]);
        assert_eq!(read("`<!-- Two -->`"), [paragraph(vec![Piece::Code { text: "<!-- Two -->".to_owned() }])]);
    }

    #[test]
    fn an_item_s_words_are_a_line_and_its_box_stands_before_them() {
        let line = |holds| Piece::Line { holds };
        let item = |holds| Piece::Item { holds };
        let list = |holds| Piece::List { start: None, holds };
        assert_eq!(
            read("- [x] a *b*\n  - c\n"),
            [list(vec![item(vec![
                line(vec![Piece::Tick { done: true }, text("a "), Piece::Stress { holds: vec![text("b")] }]),
                list(vec![item(vec![line(vec![text("c")])])]),
            ])])]
        );
        assert_eq!(
            read("- [ ] a\n\n- b\n"),
            [list(vec![
                item(vec![paragraph(vec![Piece::Tick { done: false }, text("a")])]),
                item(vec![paragraph(vec![text("b")])]),
            ])]
        );
    }

    #[test]
    fn a_body_nests_no_deeper_than_a_screen_can_show() {
        let mut held = &read(&format!("{}x\n", "> ".repeat(5_000)))[0];
        let mut depth = 1;
        while let Piece::Quote { holds } = held {
            held = &holds[0];
            depth += 1;
        }
        assert_eq!((depth, held), (DEEPEST + 1, &text("x")));
    }

    #[test]
    fn a_value_is_its_text_with_its_links() {
        let files = Files::of(&[RelPath::new("projects/a.md").expect("a path")]);
        let value = "see [[a|A]], *[[gone]]*";
        let gone = Piece::Nowhere { text: "gone".to_owned(), why: "no such page".to_owned() };
        assert_eq!(linked(value, &files.in_text(value)), [text("see "), page("A"), text(", *"), gone, text("*")]);
        assert_eq!(linked("", &[]), []);
    }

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
}
