use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::rc::Rc;
use std::sync::LazyLock;

use percent_encoding::percent_decode_str;
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles, is_ciphertext};
use pinax_links::directory::PEOPLE;
use pinax_links::generated::MEETINGS;
use pinax_links::resolved::{Files, To};
use pinax_links::wikilink::{is_external, markdown_links};
use pinax_meetings::evidence::is_review_or_evidence;
use pinax_meetings::meet::notes::notes_of;
use pinax_meetings::meet::title;
use pinax_meetings::state::{Meeting, meeting_of, people_of};
use pinax_meetings::topics::SECTIONS as SECTIONS_OF_A_MEETING;
use pinax_pages::discover;
use pinax_pages::frontmatter::{parse, serialize};
use pinax_pages::new::skeletons;
use pinax_pages::page::{Value, stem};
use pinax_pages::ports::PageUniverse;
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_pages::schema::ShapeTag;
use regex::{Regex, RegexBuilder};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

use crate::page::{
    DoneTold, MeetingPage, MovedTold, NewsTold, Others, Owing, Promise, SinceTold, Together, TopicWritten,
};
use crate::words::capital;
use crate::work::{Node, PageKind};

pub const SOMEONE: &str = "someone";

pub const A_PRIVATE_PAGE: &str = "a private page";

pub const CANNOT_CHANGE: &str = "This cannot be changed now.";

fn may_be_shown(shape: ShapeTag) -> bool {
    match shape {
        ShapeTag::Org | ShapeTag::Event | ShapeTag::Digest => true,
        ShapeTag::Person | ShapeTag::Series | ShapeTag::PerfReview | ShapeTag::Evidence => false,
    }
}

const LISTS_OF_PEOPLE: [RelPath; 2] = [PEOPLE, MEETINGS];

const NAMES_AT_MOST: usize = 1 << 30;

type Stands = BTreeMap<String, String>;

struct Names {
    pattern: Option<Regex>,
    stands: Stands,
}

fn as_one(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ").nfc().collect()
}

fn spelled(name: &str) -> BTreeSet<String> {
    let words = |name: String| name.split(' ').map(regex::escape).collect::<Vec<_>>().join(r"\s+");
    [name.to_owned(), name.nfd().collect()].map(words).into()
}

impl Names {
    fn of(stands: Stands) -> Names {
        let mut longest: Vec<&String> = stands.keys().collect();
        longest.sort_by_key(|name| std::cmp::Reverse(name.len()));
        let every: Vec<String> = longest.into_iter().flat_map(|name| spelled(name)).collect();
        let pattern = (!every.is_empty()).then(|| {
            let pattern = format!(r"(?:^|[\W_])({})(?:$|[\W_])", every.join("|"));
            RegexBuilder::new(&pattern).size_limit(NAMES_AT_MOST).build().expect("names are escaped")
        });
        Names { pattern, stands }
    }

    fn in_text(&self, text: &str) -> Vec<(Range<usize>, String)> {
        let Some(pattern) = &self.pattern else { return Vec::new() };
        let (mut found, mut from) = (Vec::new(), 0);
        while let Some(name) = pattern.captures_at(text, from).and_then(|caps| caps.get(1)) {
            from = name.end();
            if let Some(instead) = self.stands.get(&as_one(name.as_str())) {
                found.push((name.range(), instead.clone()));
            }
        }
        found
    }
}

#[derive(Default)]
pub struct NamesKept(RefCell<Option<Rc<Names>>>);

impl NamesKept {
    fn of(&self, stands: Stands) -> Rc<Names> {
        let mut kept = self.0.borrow_mut();
        match &*kept {
            Some(names) if names.stands == stands => names.clone(),
            _ => kept.insert(Rc::new(Names::of(stands))).clone(),
        }
    }
}

#[derive(Default)]
struct Alone {
    meeting: Option<RelPath>,
    around: BTreeMap<RelPath, String>,
}

impl Alone {
    fn of(asked: Option<&str>, pages: &[Node], index: &RefIndex<'_>) -> Alone {
        let node = asked.and_then(|asked| pages.iter().find(|(path, _)| path.as_str() == asked));
        let meeting = node.filter(|node| !is_review_or_evidence(&node.1));
        let Some((of, (series, with))) = meeting.and_then(|node| meeting_of(node, index)) else {
            return Alone::default();
        };
        let named = |(path, page): &Node| (path.clone(), title(path, page).to_owned());
        let mut around: BTreeMap<RelPath, String> = people_of(with, index).into_iter().map(named).collect();
        around.insert(series.clone(), A_PRIVATE_PAGE.to_owned());
        Alone { meeting: Some(of.path.clone()), around }
    }

    fn holds(&self, path: &RelPath) -> bool {
        self.meeting.as_ref() == Some(path) || self.around.contains_key(path)
    }
}

struct Kept {
    files: Files,
    pages: Vec<Node>,
    private: BTreeSet<RelPath>,
    shown: BTreeSet<RelPath>,
    alone: Alone,
    paths: Stands,
    stems: Stands,
    names: Rc<Names>,
}

fn is_private_itself(node: &Node, index: &RefIndex<'_>) -> bool {
    let is_of_a_private_shape = ShapeTag::ALL.iter().any(|shape| !may_be_shown(*shape) && shape.is_said_of(&node.1));
    is_of_a_private_shape || !PageKind::of(node, index).may_be_shown() || LISTS_OF_PEOPLE.contains(&node.0)
}

fn half_written(path: &RelPath, files: &dyn StoreFiles) -> Option<Node> {
    let text = files.read_text(path).ok()?;
    let head = text.lines().skip_while(|line| line.trim().is_empty()).take_while(|line| !line.trim().is_empty());
    let head: Vec<&str> = head.filter(|line| *line != "---").collect();
    let page = parse(&format!("---\n{}\n---\n", head.join("\n")))?;
    page.text("title").is_some().then(|| (path.clone(), page))
}

fn folders(path: &RelPath) -> impl Iterator<Item = RelPath> {
    let ends = path.as_str().match_indices('/').map(|(at, _)| at);
    ends.filter_map(|end| RelPath::new(&format!("{}.md", &path.as_str()[..end])).ok())
}

fn is_under(node: &Node, index: &RefIndex<'_>, is_private: &dyn Fn(&RelPath) -> bool) -> bool {
    let (path, page) = node;
    let is_kept_under = page.get("parent").is_some_and(|parent| !parent.is_falsy())
        && index.parent_of(page).is_none_or(|(above, _)| above != path && is_private(above));
    is_kept_under || folders(path).any(|above| is_private(&above))
}

fn private(listed: &BTreeSet<RelPath>, pages: &[Node], index: &RefIndex<'_>) -> BTreeSet<RelPath> {
    let read: BTreeSet<&RelPath> = pages.iter().map(|(path, _)| path).collect();
    let mut private: BTreeSet<RelPath> = listed.iter().filter(|path| !read.contains(path)).cloned().collect();
    private.extend(pages.iter().filter(|node| is_private_itself(node, index)).map(|(path, _)| path.clone()));
    loop {
        let left = pages.iter().filter(|(path, _)| !private.contains(path));
        let under: Vec<RelPath> = left
            .filter(|node| is_under(node, index, &|path| private.contains(path)))
            .map(|(path, _)| path.clone())
            .collect();
        if under.is_empty() {
            return private;
        }
        private.extend(under);
    }
}

fn is_a_word(text: &str) -> bool {
    text.chars().any(char::is_alphabetic)
}

fn first_word(name: &str) -> &str {
    name.split_whitespace().next().unwrap_or_default().trim_end_matches([',', ';', ':'])
}

static SECTIONS: LazyLock<BTreeSet<String>> = LazyLock::new(|| {
    let headings = skeletons().flat_map(str::lines).filter(|line| line.starts_with('#'));
    let named = headings.map(|line| line.trim_start_matches('#').trim()).chain(SECTIONS_OF_A_MEETING);
    named.map(str::to_owned).collect()
});

fn stands_for_names<'n>(
    pages: impl Iterator<Item = &'n Node>,
    private: &BTreeSet<RelPath>,
    people: &BTreeSet<&RelPath>,
    alone: &Alone,
) -> Stands {
    let (hidden, shown): (Vec<&Node>, Vec<&Node>) = pages.partition(|(path, _)| private.contains(path));
    let named = |(path, page): &&Node| as_one(title(path, page));
    let is_there = |(path, _): &&&Node| alone.holds(path);
    let (with, around): (Vec<&Node>, Vec<&Node>) =
        hidden.iter().filter(is_there).partition(|(path, _)| people.contains(path));
    let with: BTreeSet<String> = with.iter().map(named).collect();
    let with_words: BTreeSet<&str> = with.iter().map(|name| first_word(name)).collect();
    let titles: BTreeSet<String> = shown.iter().chain(&around).map(named).collect();
    let mut stands = Stands::new();
    for node @ (path, _) in hidden.iter().filter(|(path, _)| !LISTS_OF_PEOPLE.contains(path)) {
        let name = named(node);
        if people.contains(path) {
            let first = first_word(&name).to_owned();
            if !with_words.contains(first.as_str()) {
                stands.insert(first, SOMEONE.to_owned());
            }
            if !with.contains(&name) {
                stands.insert(name, SOMEONE.to_owned());
            }
        } else if !titles.contains(&name) && !SECTIONS.contains(&name) {
            stands.entry(name).or_insert_with(|| A_PRIVATE_PAGE.to_owned());
        }
    }
    stands.retain(|name, _| is_a_word(name));
    stands
}

fn stands_for_paths_with_spaces(told: &[(&RelPath, String)]) -> Stands {
    let spaced = |(path, instead): &(&RelPath, String)| {
        let whole = path.as_str();
        let bare = whole.strip_suffix(".md").filter(|bare| bare.contains('/'));
        let name = whole.rsplit('/').next().filter(|name| name.contains('.'));
        let named = [Some(whole), bare, name].into_iter().flatten().filter(|name| name.contains(char::is_whitespace));
        named.map(|name| (as_one(name), instead.clone())).collect::<Vec<_>>()
    };
    told.iter().flat_map(spaced).collect()
}

impl Kept {
    fn of(files: &dyn StoreFiles, universe: &dyn PageUniverse, alone: Option<&str>, names: &NamesKept) -> Kept {
        let listed: BTreeSet<RelPath> = universe.files().into_iter().collect();
        let every: Vec<RelPath> = listed.iter().cloned().collect();
        let pages = store_pages(&every, files);
        let index = RefIndex::of(&pages);
        let private = private(&listed, &pages, &index);
        let alone = Alone::of(alone, &pages, &index);
        let read: BTreeSet<&RelPath> = pages.iter().map(|(path, _)| path).collect();
        let unread = discover::pages(&every).into_iter().filter(|path| !read.contains(path));
        let half: Vec<Node> = unread.filter_map(|path| half_written(&path, files)).collect();
        let people = |(_, page): &&Node| ShapeTag::Person.is_said_of(page);
        let people: BTreeSet<&RelPath> = pages.iter().chain(&half).filter(people).map(|(path, _)| path).collect();
        let instead = |path: &RelPath| match alone.around.get(path) {
            Some(named) => named.clone(),
            None if people.contains(path) => SOMEONE.to_owned(),
            None => A_PRIVATE_PAGE.to_owned(),
        };
        let told = private.iter().filter(|path| path.as_str().contains('/') || path.as_str().ends_with(".md"));
        let told: Vec<(&RelPath, String)> = told.map(|path| (path, instead(path))).collect();
        let mut stands = stands_for_names(pages.iter().chain(&half), &private, &people, &alone);
        stands.extend(stands_for_paths_with_spaces(&told));
        let bare = |path: &RelPath| path.as_str().strip_suffix(".md").unwrap_or(path.as_str()).to_owned();
        Kept {
            files: Files::of(&every),
            shown: discover::pages(&every).into_iter().filter(|path| !private.contains(path)).collect(),
            paths: told.iter().map(|(path, instead)| (bare(path), instead.clone())).collect(),
            stems: told.iter().map(|(path, instead)| (stem(path.as_str()).to_owned(), instead.clone())).collect(),
            names: names.of(stands),
            alone,
            private,
            pages,
        }
    }

    fn may_be_read(&self, path: &RelPath) -> bool {
        self.shown.contains(path) || self.alone.holds(path)
    }

    fn link_to(&self, target: &str) -> Option<&String> {
        let target = target.split('#').next().unwrap_or_default().trim();
        let target = target.strip_suffix(".md").unwrap_or(target);
        self.path_ending(target).or_else(|| self.stems.get(target.rsplit('/').next()?))
    }

    fn path_ending(&self, target: &str) -> Option<&String> {
        let parts: Vec<&str> = target.split('/').filter(|part| !["", ".", ".."].contains(part)).collect();
        (0..parts.len()).filter(|from| parts.len() - from > 1).find_map(|from| self.paths.get(&parts[from..].join("/")))
    }

    fn goes_to_one_shown(&self, target: &str) -> bool {
        let target = target.split('#').next().unwrap_or_default();
        let parts: Vec<&str> = target.split('/').filter(|part| ![".", ".."].contains(part)).collect();
        RelPath::new(&parts.join("/")).is_ok_and(|path| self.shown.contains(&path))
    }

    fn named_in_passing(&self, word: &str) -> Option<&String> {
        let whole = percent_decode_str(word).decode_utf8_lossy().into_owned();
        let whole = whole.trim_end_matches('.');
        let word = whole.split('#').next().unwrap_or_default().trim_end_matches('.');
        let is_a_file = word.ends_with(".md");
        let word = word.strip_suffix(".md").unwrap_or(word);
        let last = || word.rsplit('/').next().filter(|_| is_a_file && !self.goes_to_one_shown(whole));
        let is_told_apart = |part: &&str| part.contains('-') && is_a_word(part) && part.parse::<Date>().is_err();
        self.path_ending(word)
            .or_else(|| whole.split(['/', '#']).filter(is_told_apart).find_map(|part| self.stems.get(part)))
            .or_else(|| self.stems.get(last()?))
    }

    fn links(&self, text: &str) -> Vec<Link> {
        let wikilinks = self.files.places(text).into_iter().filter_map(|place| {
            let instead = match &place.to {
                To::File(path) if self.shown.contains(path) => {
                    return Some(Link { at: place.at.start..place.target.end, instead: None });
                }
                To::File(path) => self.link_to(path.as_str()),
                To::None | To::Several => self.link_to(&text[place.target.clone()]),
            };
            Some(Link { at: place.at, instead: Some(instead?.clone()) })
        });
        let markdown = markdown_links(text).into_iter().filter_map(|link| {
            let target = percent_decode_str(&link.to).decode_utf8_lossy().into_owned();
            let is_outside = is_external(&target) && !target.starts_with('#');
            let label = || self.reworded(&text[link.label.clone()]);
            if is_outside && !self.keeps(&target) {
                return Some(Link { instead: Some(label()), at: link.at.clone() });
            }
            if !is_outside && !self.goes_to_one_shown(&target) {
                return self.link_to(&target).map(|instead| Link { instead: Some(instead.clone()), at: link.at });
            }
            if !self.keeps(&link.title) {
                let mark = if text[link.at.clone()].starts_with('!') { "!" } else { "" };
                return Some(Link { instead: Some(format!("{mark}[{}](<{}>)", label(), link.to)), at: link.at });
            }
            Some(Link { at: link.label.end..link.at.end, instead: None })
        });
        let mut links: Vec<Link> = wikilinks.chain(markdown).collect();
        links.sort_by_key(|link| (link.at.start, std::cmp::Reverse(link.at.end)));
        links
    }

    fn put_in_words(&self, text: &str, from: Range<usize>, out: &mut String) {
        let words = &text[from.clone()];
        let paths = WORD.find_iter(words).filter_map(|word| {
            let instead = self.named_in_passing(word.as_str())?;
            let kept = word.as_str().trim_end_matches('.').len();
            Some((word.start()..word.start() + kept, instead.clone()))
        });
        let mut found: Vec<(Range<usize>, String)> = self.names.in_text(words).into_iter().chain(paths).collect();
        found.sort_by_key(|(at, _)| (at.start, std::cmp::Reverse(at.end)));
        let mut done = 0;
        for (at, instead) in found {
            if at.start < done {
                done = done.max(at.end);
                continue;
            }
            out.push_str(&words[done..at.start]);
            out.push_str(&as_it_stands(&instead, &text[..from.start + at.start]));
            done = at.end;
        }
        out.push_str(&words[done..]);
    }

    fn reworded(&self, text: &str) -> String {
        let (mut out, mut done) = (String::with_capacity(text.len()), 0);
        for Link { at, instead } in self.links(text) {
            if at.start < done {
                continue;
            }
            self.put_in_words(text, done..at.start, &mut out);
            match instead {
                Some(instead) => out.push_str(&as_it_stands(&instead, &text[..at.start])),
                None => out.push_str(&text[at.clone()]),
            }
            done = at.end;
        }
        self.put_in_words(text, done..text.len(), &mut out);
        out
    }

    fn keeps(&self, text: &str) -> bool {
        self.reworded(text) == text
    }

    fn page_text(&self, path: &RelPath, text: &str) -> String {
        let Some(page) = parse(text) else { return self.reworded(text) };
        let is_told_alone = self.alone.holds(path);
        let mut told = page.clone();
        for key in page.order().iter().filter(|key| !is_told_alone || key.as_str() == "title") {
            let value = page.get(key).map(|value| match value {
                Value::Text(said) => Value::Text(self.reworded(said)),
                Value::List(items) => Value::List(items.iter().map(|item| self.reworded(item)).collect()),
            });
            value.into_iter().for_each(|value| told.set(key, value));
        }
        let all = serialize(&told);
        let head = all.strip_suffix(page.body()).unwrap_or(&all);
        let body = if self.alone.around.contains_key(path) { String::new() } else { self.reworded(page.body()) };
        format!("{head}{body}")
    }

    fn was_private(&self, path: &RelPath, text: &str) -> bool {
        let Some(page) = parse(text) else { return true };
        let (node, index) = ((path.clone(), page), RefIndex::of(&self.pages));
        is_private_itself(&node, &index) || is_under(&node, &index, &|path| self.private.contains(path))
    }

    fn is_a_meeting(&self, asked: &str) -> bool {
        Alone::of(Some(asked), &self.pages, &RefIndex::of(&self.pages)).meeting.is_some()
    }
}

struct Link {
    at: Range<usize>,
    instead: Option<String>,
}

static WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"[^\s\[\]()<>{}"'`|,;:!?=*“”‘’«»—–]+"#).expect("a valid pattern"));

// D-076
static OPENS_A_LINE: LazyLock<Regex> = LazyLock::new(|| {
    let mark = r"(?:[-*+]|\d+[.)]|#{1,6}|>|\[[ xX]\])\s+";
    let dated = r"(?:↩\s*)?\d{4}-\d{2}-\d{2}(?:#\w+)?\s*(?:—|–|-|:)\s*";
    Regex::new(&format!(r"^\s*(?:{mark}|~~)*(?:{dated})?$")).expect("a valid pattern")
});

static LABELLED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"!?\[\[[^\]|\n]*\|\s*$").expect("a valid pattern"));

const OPENERS: [char; 13] = ['*', '_', '~', '"', '\'', '“', '‘', '«', '(', '[', '`', '<', '>'];

fn ends_a_sentence(before: &str) -> bool {
    let before = before.trim_end().replace(['*', '_', '~', '`'], "").replace('…', ".");
    let before = format!("{before} ");
    format!("{before}A").split_sentence_bound_indices().any(|(at, _)| at == before.len())
}

fn begins_a_sentence(before: &str) -> bool {
    let before = LABELLED.find(before).map_or(before, |label| &before[..label.start()]);
    let (above, line) = before.rsplit_once('\n').map_or(("", before), |(above, line)| (above, line));
    let line = line.trim_end_matches(OPENERS);
    if line.trim().is_empty() {
        let last = above.rsplit('\n').next().unwrap_or_default().trim();
        return last.is_empty() || last.starts_with(['#', '|']) || last.starts_with("---") || ends_a_sentence(last);
    }
    let is_a_cell = line.trim_start().starts_with('|') && line.trim_end().ends_with('|');
    is_a_cell || OPENS_A_LINE.is_match(line) || line.ends_with(char::is_whitespace) && ends_a_sentence(line)
}

fn as_it_stands(words: &str, before: &str) -> String {
    let mut chars = words.chars();
    match chars.next() {
        Some(first) if begins_a_sentence(before) => first.to_uppercase().chain(chars).collect(),
        _ => words.to_owned(),
    }
}

// D-076
pub struct Veil<'a> {
    pub files: &'a dyn StoreFiles,
    pub universe: &'a dyn PageUniverse,
    alone: Option<&'a str>,
    names: &'a NamesKept,
    kept: OnceCell<Kept>,
    told: RefCell<BTreeMap<RelPath, String>>,
}

impl<'a> Veil<'a> {
    pub fn over(
        files: &'a dyn StoreFiles,
        universe: &'a dyn PageUniverse,
        alone: Option<&'a str>,
        names: &'a NamesKept,
    ) -> Veil<'a> {
        Veil { files, universe, alone, names, kept: OnceCell::new(), told: RefCell::default() }
    }

    fn kept(&self) -> &Kept {
        self.kept.get_or_init(|| Kept::of(self.files, self.universe, self.alone, self.names))
    }

    pub fn is_alone(&self) -> bool {
        self.alone.is_some()
    }

    pub fn shows(&self, path: &RelPath) -> bool {
        match self.alone {
            Some(_) => self.kept().alone.meeting.as_ref() == Some(path),
            None => self.kept().shown.contains(path),
        }
    }

    pub fn is_a_meeting(&self, path: &str) -> bool {
        self.kept().is_a_meeting(path)
    }

    pub fn reworded(&self, text: &str) -> String {
        self.kept().reworded(text)
    }

    pub fn keeps(&self, text: &str) -> bool {
        self.kept().keeps(text)
    }

    pub fn keeps_the_step(&self, path: &RelPath) -> bool {
        let page = self.kept().pages.iter().find(|(at, _)| at == path);
        page.and_then(|(_, page)| page.text("next")).is_none_or(|step| self.keeps(step))
    }

    fn of_the_meeting<T>(&self, path: &RelPath, read: impl Fn(&Meeting<'_>) -> T) -> Option<[T; 2]> {
        let pages = &self.kept().pages;
        let index = RefIndex::of(pages);
        let node = pages.iter().find(|(at, _)| at == path)?;
        let told = parse(&self.read_text(path).ok()?)?;
        let (meeting, _) = meeting_of(node, &index)?;
        Some([read(&meeting), read(&Meeting { page: &told, ..meeting })])
    }

    pub fn keeps_the_topic(&self, path: &RelPath, said: &str) -> bool {
        let words =
            |meeting: &Meeting<'_>| meeting.written().topics.into_iter().map(|listed| listed.topic.text).collect();
        let Some([held, told]): Option<[Vec<String>; 2]> = self.of_the_meeting(path, words) else { return false };
        let is_kept = |(held, told): (&String, &String)| held == told || (said != held && said != told);
        held.len() == told.len() && held.iter().zip(&told).all(is_kept)
    }

    pub fn keeps_the_notes(&self, path: &RelPath) -> bool {
        let notes = self.of_the_meeting(path, |meeting| notes_of(meeting.page.body()));
        notes.is_some_and(|[held, told]| held == told)
    }

    pub fn meeting(&self, shown: MeetingPage) -> MeetingPage {
        let stays = |topic: &TopicWritten| !self.keeps_the_topic(&shown.path, &topic.words);
        let topics = shown.topics.into_iter().map(|topic| TopicWritten { stays: stays(&topic), ..topic }).collect();
        let writes = shown.writes.filter(|_| self.keeps_the_notes(&shown.path));
        MeetingPage { topics, writes, ..shown }
    }

    fn between(&self, side: Owing) -> Owing {
        let read_alone =
            |promise: Promise| Promise { said: self.reworded(&promise.said), path: None, settles: None, ..promise };
        Owing { promises: side.promises.into_iter().map(read_alone).collect(), ..side }
    }

    pub fn together(&self, of: Together) -> Together {
        let read_alone = |sides: Vec<Owing>| sides.into_iter().map(|side| self.between(side)).collect();
        let done = |done: DoneTold| DoneTold { said: capital(&self.reworded(&done.said)), ..done };
        let news = |news: NewsTold| NewsTold { said: news.said.map(|said| self.reworded(&said)), ..news };
        let moved = |page: MovedTold| MovedTold {
            title: self.reworded(&page.title),
            news: page.news.into_iter().map(news).collect(),
            ..page
        };
        let since = |since: SinceTold| SinceTold {
            pages: since.pages.into_iter().map(moved).collect(),
            done: since.done.into_iter().map(done).collect(),
            ..since
        };
        Together {
            since: of.since.map(since),
            between: read_alone(of.between),
            others: of.others.map(|others| Others { between: read_alone(others.between), ..others }),
            ..of
        }
    }

    pub fn steps_that_stay(&self) -> BTreeSet<RelPath> {
        let kept = self.kept();
        let shown = kept.pages.iter().map(|(path, _)| path).filter(|path| kept.shown.contains(*path));
        shown.filter(|path| !self.keeps_the_step(path)).cloned().collect()
    }

    pub fn as_it_was(&self, path: &RelPath, text: &[u8]) -> Option<String> {
        let text = std::str::from_utf8(text).ok().filter(|text| !self.kept().was_private(path, text))?;
        Some(self.kept().page_text(path, text))
    }
}

fn is_a_setting(path: &RelPath) -> bool {
    !path.as_str().contains('/') && !path.as_str().ends_with(".md")
}

impl StoreFiles for Veil<'_> {
    fn read_raw(&self, path: &RelPath) -> Result<Vec<u8>, ReadError> {
        if is_a_setting(path) {
            return self.files.read_raw(path);
        }
        if let Some(told) = self.told.borrow().get(path) {
            return Ok(told.clone().into_bytes());
        }
        if !self.kept().may_be_read(path) {
            return Err(ReadError::Missing);
        }
        let bytes = self.files.read_raw(path)?;
        if is_ciphertext(&bytes) {
            return Ok(bytes);
        }
        let text = String::from_utf8(bytes).map_err(|_| ReadError::NotText)?;
        let told = self.kept().page_text(path, &text);
        self.told.borrow_mut().insert(path.clone(), told.clone());
        Ok(told.into_bytes())
    }
}

impl PageUniverse for Veil<'_> {
    fn files(&self) -> Vec<RelPath> {
        let kept = self.kept();
        let alone = kept.alone.meeting.iter().chain(kept.alone.around.keys());
        kept.shown.iter().chain(alone).cloned().collect::<BTreeSet<_>>().into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;
    use pinax_pages::ports::MemoryUniverse;

    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn page(title: &str, more: &str) -> String {
        format!("---\ntitle: {title}\nkind: resource\nstatus: active\n{more}---\n\nIts text.\n")
    }

    fn store() -> Vec<(&'static str, String)> {
        let project = |title: &str, more: &str| page(title, more).replace("resource", "project");
        vec![
            ("resources/noor-haddad.md", page("Noor Haddad", "tags: [person]\n")),
            ("resources/ines-carvalho.md", page("Ines Carvalho", "tags: [person]\n")),
            ("resources/ines-pohl.md", page("Ines Pohl", "tags: [person]\n")),
            ("resources/kaj.md", page("Kaj Lind", "tags: person\n")),
            ("resources/n-abc123.md", page("With Ines Carvalho", "tags: [series]\nwith: [\"[[ines-carvalho]]\"]\n")),
            (
                "resources/n-abc123/2026-12-09-n-abc123.md",
                page("With Ines Carvalho — 2026-12-09", "tags: [event]\nparent: \"[[n-abc123]]\"\n"),
            ),
            ("resources/n-abc123/kept.md", page("Kept beside", "")),
            ("projects/deep.md", project("Deep", "parent: \"[[under]]\"\n")),
            ("projects/under.md", project("Under", "parent: \"[[noor-haddad]]\"\n")),
            ("projects/lost.md", project("Lost", "parent: \"[[nowhere]]\"\n")),
            ("projects/notes.md", project("Notes", "parent: \"[[noor-haddad]]\"\n")),
            ("projects/bare.md", "No front matter.\n".to_owned()),
            ("projects/route.md", project("Route", "parent: \"[[sail]]\"\nnext: ask Noor\n")),
            ("projects/sail.md", project("Sail", "")),
            ("raw/2026-12-09.md", "A day.\n".to_owned()),
            ("raw/a b.md", "Two.\n".to_owned()),
            ("mocs/people.md", page("People", "")),
            ("log.md", "# Log\n".to_owned()),
        ]
    }

    fn with_a_veil(alone: Option<&str>, check: impl FnOnce(&Veil<'_>)) {
        let store = store();
        let files = store.iter().fold(MemoryStore::new(), |files, (at, text)| files.with(path(at), text.as_str()));
        let universe = MemoryUniverse(store.iter().map(|(at, _)| path(at)).collect());
        check(&Veil::over(&files, &universe, alone, &NamesKept::default()));
    }

    #[test]
    fn only_pages_that_may_be_shown_are_there_and_no_file_that_is_no_page() {
        with_a_veil(None, |veil| {
            assert_eq!(PageUniverse::files(veil), ["projects/route.md", "projects/sail.md"].map(path));
            assert_eq!(veil.read_text(&path("resources/noor-haddad.md")), Err(ReadError::Missing));
            assert_eq!(veil.read_text(&path("log.md")), Err(ReadError::Missing));
            assert!(veil.read_text(&path("projects/route.md")).is_ok_and(|text| text.contains("next: ask someone\n")));
        });
    }

    #[test]
    fn a_name_a_link_and_a_path_read_as_what_stands_for_them_and_a_sentence_keeps_its_capital() {
        let read = [
            ("Noor and Kaj row.", "Someone and someone row."),
            ("So.\nNoor rows", "So.\nSomeone rows"),
            ("So it is\nNoor rows", "So it is\nsomeone rows"),
            ("- 2026-12-09 — Noor rows", "- 2026-12-09 — Someone rows"),
            ("- [ ] ↩ 2026-12-09#abc — Noor rows", "- [ ] ↩ 2026-12-09#abc — Someone rows"),
            ("On 2026-12-09, in raw.", "On 2026-12-09, in raw."),
            ("## Noor\nNoor", "## Someone\nSomeone"),
            ("(Noor) says \"Noor\"", "(Someone) says \"someone\""),
            ("Noor\u{a0}Haddad, NOOR, Noorish", "Someone, NOOR, Noorish"),
            ("Noor Noor Haddad", "Someone someone"),
            ("Of Notes, Deep and Route", "Of Notes, a private page and Route"),
            ("[[route|Noor's]] and [[route#Noor]]", "[[route|Someone's]] and [[route#someone]]"),
            ("[Noor](../projects/route.md)", "[Someone](../projects/route.md)"),
            ("[x](../resources/noor%2Dhaddad.md#a)", "Someone"),
            ("[Noor](https://x.y/Noor) [Noor](https://x.y/z)", "Someone [someone](https://x.y/z)"),
            ("![x](kept.md) [y](a%20b.md)", "A private page a private page"),
            ("[[Noor]] [[raw/a b]] [[none]]", "[[Someone]] a private page [[none]]"),
            ("At /home/p/resources/noor-haddad.md.", "At someone."),
            ("Of n-abc123/x and #n-abc123", "Of a private page and a private page"),
            ("In ../raw/a b.md, a  b.md or raw/a b", "In ../a private page, a private page or a private page"),
            (
                "[x](<../raw/a b.md>) `[x][1]`\n\n[y][1]\n\n[1]: <../raw/a b.md>",
                "A private page `[x][1]`\n\nA private page\n\n[1]: <../a private page>",
            ),
            (
                "Dr. Noor said “So.” Noor rows, etc. **Noor** 5. Noor",
                "Dr. Someone said “So.” Someone rows, etc. **Someone** 5. Someone",
            ),
            ("In letters/log.md and ../projects/route.md", "In a private page and ../projects/route.md"),
            (
                "[x](../projects/route.md 'Of Noor') ![Noor](https://x.y 'Noor')",
                "[x](<../projects/route.md>) ![Someone](<https://x.y>)",
            ),
            ("See log.md, the log", "See a private page, the log"),
        ];
        with_a_veil(None, |veil| {
            for (written, said) in read {
                assert_eq!(veil.reworded(written), said, "{written}");
            }
        });
    }

    #[test]
    fn a_meeting_alone_is_there_with_those_it_is_with_who_are_named_and_no_one_else_is() {
        let meeting = "resources/n-abc123/2026-12-09-n-abc123.md";
        with_a_veil(Some(meeting), |veil| {
            let there = PageUniverse::files(veil);
            let with = ["resources/ines-carvalho.md", "resources/n-abc123.md", meeting].map(path);
            assert!(with.iter().all(|path| there.contains(path)) && there.len() == 5, "{there:?}");
            assert!(
                veil.read_text(&with[0]).is_ok_and(|text| !text.contains("Its text.")),
                "what is said of them is not"
            );
            let told = "Ines and [[ines-carvalho]] ask Noor, Ines Pohl and [[n-abc123]].";
            assert_eq!(veil.reworded(told), "Ines and Ines Carvalho ask someone, someone and a private page.");
            assert!(veil.read_text(&with[2]).is_ok_and(|text| text.contains("With Ines Carvalho — 2026-12-09")));
        });
        with_a_veil(Some("resources/n-abc123.md"), |veil| assert!(!veil.shows(&path("resources/n-abc123.md"))));
    }

    #[test]
    fn a_page_as_it_was_is_told_only_when_it_could_be_shown_then() {
        with_a_veil(None, |veil| {
            let route = path("projects/route.md");
            assert_eq!(veil.as_it_was(&route, page("Noor", "tags: [person]\n").as_bytes()), None);
            assert_eq!(veil.as_it_was(&route, page("X", "parent: \"[[noor-haddad]]\"\n").as_bytes()), None);
            assert_eq!(veil.as_it_was(&route, b"Noor"), None);
            let was = veil.as_it_was(&route, page("Noor's", "").as_bytes());
            assert!(was.is_some_and(|was| was.contains("title: Someone's\n")));
        });
    }
}
