use std::collections::BTreeMap;
use std::ops::Range;

use pinax_kernel::difflib::{changes, ratio_of};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;

use crate::body::{Caption, Piece, is_inline};

const TRIED: usize = 2_500;

const EMPTY: &str = "\u{fffc}";

/// How a block reads against what the screen showed before: `was` is the whole block as it was.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "how", rename_all = "lowercase")]
pub enum Mark {
    New,
    Changed { was: Vec<Piece> },
    Gone { was: Vec<Piece> },
}

pub(crate) trait Block: Clone + std::hash::Hash + Ord {
    fn kin(&self, other: &Self) -> bool;
    fn words(&self) -> String;
    fn changed(self, was: &Self) -> Self;
    fn added(self) -> Self;
    fn gone(self) -> Self;

    fn merged(_was: &Self, _stood: &Self, now: &Self) -> Self {
        now.clone()
    }
}

pub(crate) fn compared<B: Block>(was: &[B], now: &[B]) -> Vec<B> {
    let mut marked = Vec::with_capacity(now.len());
    let mut from = 0;
    for (old, new) in changes(was, now) {
        marked.extend_from_slice(&now[from..new.start]);
        from = new.end;
        replaced(&was[old], &now[new], &mut marked);
    }
    marked.extend_from_slice(&now[from..]);
    marked
}

struct Edits<B> {
    on: BTreeMap<usize, Option<B>>,
    before: BTreeMap<usize, Vec<B>>,
}

fn edits<B: Block>(from: &[B], to: &[B]) -> Edits<B> {
    let mut edits = Edits { on: BTreeMap::new(), before: BTreeMap::new() };
    for (old, new) in changes(from, to) {
        let (mut left, mut added) = (old.start, new.start);
        let pairs = paired(&from[old.clone()], &to[new.clone()]);
        let pairs = pairs.into_iter().map(|(i, j)| (old.start + i, new.start + j));
        for (i, j) in pairs.chain([(old.end, new.end)]) {
            edits.on.extend((left..i).map(|at| (at, None)));
            if added < j {
                edits.before.insert(i, to[added..j].to_vec());
            }
            if i < old.end {
                edits.on.insert(i, Some(to[j].clone()));
            }
            (left, added) = (i + 1, j + 1);
        }
    }
    edits
}

pub(crate) fn merged<B: Block>(was: &[B], stood: &[B], now: &[B]) -> Vec<B> {
    let (mut own, mut theirs) = (edits(stood, now), edits(stood, was));
    let mut kept = Vec::with_capacity(was.len());
    for at in 0..=stood.len() {
        let mine = own.before.remove(&at).unwrap_or_default();
        let gone = theirs.before.remove(&at).unwrap_or_default();
        kept.extend(gone.into_iter().filter(|gone| !mine.iter().any(|mine| mine.kin(gone))));
        kept.extend(mine);
        let Some(stood) = stood.get(at) else { break };
        match (own.on.remove(&at), theirs.on.remove(&at)) {
            (Some(Some(now)), Some(Some(was))) => kept.push(B::merged(&was, stood, &now)),
            (Some(now), _) => kept.extend(now),
            (None, Some(was)) => kept.extend(was),
            (None, None) => kept.push(stood.clone()),
        }
    }
    kept
}

pub(crate) fn one<B: Block>(was: Option<&B>, now: Option<&B>) -> Option<B> {
    let slice = |one: Option<&B>| one.cloned().into_iter().collect::<Vec<_>>();
    compared(&slice(was), &slice(now)).pop()
}

fn replaced<B: Block>(was: &[B], now: &[B], marked: &mut Vec<B>) {
    let (mut old, mut new) = (0, 0);
    let between = |was: &[B], now: &[B]| {
        let gone = was.iter().cloned().map(B::gone);
        gone.chain(now.iter().cloned().map(B::added)).collect::<Vec<_>>()
    };
    for (i, j) in paired(was, now) {
        marked.extend(between(&was[old..i], &now[new..j]));
        marked.push(now[j].clone().changed(&was[i]));
        (old, new) = (i + 1, j + 1);
    }
    marked.extend(between(&was[old..], &now[new..]));
}

// D-031
fn paired<B: Block>(was: &[B], now: &[B]) -> Vec<(usize, usize)> {
    if was.len() * now.len() > TRIED {
        return (0..was.len().min(now.len())).filter(|&at| was[at].kin(&now[at])).map(|at| (at, at)).collect();
    }
    let said = |blocks: &[B]| blocks.iter().map(B::words).collect::<Vec<_>>();
    let (old, new) = (said(was), said(now));
    let words = |said: &[String], at: usize| said[at].split_whitespace().map(str::to_owned).collect::<Vec<_>>();
    let alike = |i: usize, j: usize| was[i].kin(&now[j]).then(|| 0.01 + ratio_of(&words(&old, i), &words(&new, j)));
    let alike: Vec<Vec<Option<f32>>> = (0..was.len()).map(|i| (0..now.len()).map(|j| alike(i, j)).collect()).collect();
    let mut best = vec![vec![0.0_f32; now.len() + 1]; was.len() + 1];
    for i in (0..was.len()).rev() {
        for j in (0..now.len()).rev() {
            let kept = alike[i][j].map_or(0.0, |alike| alike + best[i + 1][j + 1]);
            best[i][j] = kept.max(best[i + 1][j]).max(best[i][j + 1]);
        }
    }
    let (mut i, mut j, mut pairs) = (0, 0, Vec::new());
    while i < was.len() && j < now.len() {
        if best[i][j] == best[i + 1][j] {
            i += 1;
        } else if best[i][j] == best[i][j + 1] {
            j += 1;
        } else {
            pairs.push((i, j));
            (i, j) = (i + 1, j + 1);
        }
    }
    pairs
}

impl Piece {
    fn holds(&self) -> Option<&[Piece]> {
        match self {
            Piece::Block { holds }
            | Piece::Line { holds }
            | Piece::Paragraph { holds }
            | Piece::Heading { holds, .. }
            | Piece::Quote { holds }
            | Piece::List { holds, .. }
            | Piece::Item { holds }
            | Piece::Steps { holds }
            | Piece::Step { holds, .. }
            | Piece::Decision { holds, .. }
            | Piece::Topics { holds }
            | Piece::Topic { holds, .. }
            | Piece::Table { holds }
            | Piece::Row { holds }
            | Piece::Cell { holds, .. }
            | Piece::Stress { holds }
            | Piece::Strong { holds }
            | Piece::Struck { holds }
            | Piece::Outside { holds, .. }
            | Piece::Marked { holds, .. }
            | Piece::Fresh { holds } => Some(holds),
            _ => None,
        }
    }

    pub(crate) fn holding(&self, holds: Vec<Piece>) -> Piece {
        let mut held = self.clone();
        match &mut held {
            Piece::Block { holds: held }
            | Piece::Line { holds: held }
            | Piece::Paragraph { holds: held }
            | Piece::Heading { holds: held, .. }
            | Piece::Quote { holds: held }
            | Piece::List { holds: held, .. }
            | Piece::Item { holds: held }
            | Piece::Steps { holds: held }
            | Piece::Step { holds: held, .. }
            | Piece::Decision { holds: held, .. }
            | Piece::Topics { holds: held }
            | Piece::Topic { holds: held, .. }
            | Piece::Table { holds: held }
            | Piece::Row { holds: held }
            | Piece::Cell { holds: held, .. }
            | Piece::Stress { holds: held }
            | Piece::Strong { holds: held }
            | Piece::Struck { holds: held }
            | Piece::Outside { holds: held, .. }
            | Piece::Marked { holds: held, .. }
            | Piece::Fresh { holds: held } => *held = holds,
            _ => {}
        }
        held
    }

    fn atom(&self) -> &str {
        match self {
            Piece::Text { text } | Piece::Yet { text } => text,
            Piece::Code { text } | Piece::Page { text, .. } | Piece::Nowhere { text, .. } if !text.is_empty() => text,
            Piece::Break => "\n",
            Piece::Tick { done: false } => "☐",
            Piece::Tick { done: true } => "☑",
            _ => EMPTY,
        }
    }

    fn whole(self) -> Vec<Piece> {
        vec![match self {
            Piece::Item { .. } => Piece::List { start: None, holds: vec![self] },
            Piece::Step { .. } => Piece::Steps { holds: vec![self] },
            Piece::Topic { .. } => Piece::Topics { holds: vec![self] },
            Piece::Row { .. } => Piece::Table { holds: vec![self] },
            _ => self,
        }]
    }

    fn with_mark(self, mark: Mark) -> Piece {
        match self {
            Piece::Item { holds } => Piece::Item { holds: vec![Piece::Marked { mark, holds }] },
            Piece::Step { reached, next, at, holds } => {
                Piece::Step { reached, next, at, holds: vec![Piece::Marked { mark, holds }] }
            }
            Piece::Topic { ref holds, .. } => self.holding(vec![Piece::Marked { mark, holds: holds.clone() }]),
            Piece::Row { mut holds } => {
                match holds.last_mut() {
                    Some(Piece::Cell { holds, .. }) => {
                        *holds = vec![Piece::Marked { mark, holds: std::mem::take(holds) }];
                    }
                    _ => {
                        holds.push(Piece::Cell { head: false, holds: vec![Piece::Marked { mark, holds: Vec::new() }] })
                    }
                }
                Piece::Row { holds }
            }
            block => Piece::Marked { mark, holds: vec![block] },
        }
    }

    pub(crate) fn inner(&self) -> &[Piece] {
        self.holds().unwrap_or_default()
    }
}

impl Block for Piece {
    fn merged(was: &Piece, stood: &Piece, now: &Piece) -> Piece {
        let is_of_parts = matches!(
            now,
            Piece::List { .. }
                | Piece::Item { .. }
                | Piece::Quote { .. }
                | Piece::Table { .. }
                | Piece::Steps { .. }
                | Piece::Topics { .. }
        );
        if is_of_parts && was.kin(now) && stood.kin(now) {
            return now.holding(merged(was.inner(), stood.inner(), now.inner()));
        }
        now.clone()
    }

    fn kin(&self, other: &Piece) -> bool {
        match (self, other) {
            (Piece::List { start, .. }, Piece::List { start: other, .. }) => start == other,
            (Piece::Topic { topic, .. }, Piece::Topic { topic: other, .. }) => topic == other,
            _ => std::mem::discriminant(self) == std::mem::discriminant(other),
        }
    }

    fn words(&self) -> String {
        match self.holds() {
            Some(holds) => holds.iter().map(|held| held.words() + " ").collect(),
            None => self.atom().to_owned(),
        }
    }

    fn changed(self, was: &Piece) -> Piece {
        let highlighted = match &self {
            Piece::Item { holds } => return self.holding(compared(&spaced_as(was.inner(), holds), holds)),
            Piece::List { .. }
            | Piece::Quote { .. }
            | Piece::Table { .. }
            | Piece::Steps { .. }
            | Piece::Topics { .. } => {
                return self.holding(compared(was.inner(), self.inner()));
            }
            Piece::Heading { holds, caption: Some(Caption { part: Some(_), .. }), .. } if holds == was.inner() => {
                return self;
            }
            Piece::Step { reached, at, holds, .. } => {
                let old = spaced_as(was.inner(), holds);
                let marked = compared(&old, holds);
                match was {
                    Piece::Step { reached: before, at: on, .. } if (before, on) == (reached, at) => {
                        return self.holding(marked);
                    }
                    _ => self.holding(unmarked(marked)),
                }
            }
            Piece::Topic { ticked, struck, carried, holds, .. } => {
                let marked = compared(was.inner(), holds);
                match was {
                    Piece::Topic { ticked: before, struck: then, carried: from, .. }
                        if (before, then, from) == (ticked, struck, carried) =>
                    {
                        return self.holding(marked);
                    }
                    _ => self.holding(unmarked(marked)),
                }
            }
            Piece::Decision { holds, .. } => self.holding(unmarked(compared(was.inner(), holds))),
            Piece::Row { holds } => {
                let mut old = was.inner().iter();
                let cells = holds.iter().map(|cell| {
                    let old = old.next().map(Piece::inner).unwrap_or_default();
                    cell.holding(fresh(old, cell.inner()))
                });
                self.holding(cells.collect())
            }
            Piece::Block { holds } => {
                let lines = |text: &str| ends(text.split_inclusive('\n'));
                self.holding(differing(was.inner(), holds, &lines))
            }
            _ => self.holding(fresh(was.inner(), self.inner())),
        };
        highlighted.with_mark(Mark::Changed { was: was.clone().whole() })
    }

    fn added(self) -> Piece {
        self.with_mark(Mark::New)
    }

    fn gone(self) -> Piece {
        let shell = match &self {
            Piece::Item { .. } | Piece::Row { .. } => self.holding(Vec::new()),
            Piece::Topic { .. } => {
                Piece::Topic { topic: String::new(), ticked: false, struck: false, carried: None, holds: Vec::new() }
            }
            Piece::Step { .. } => Piece::Step { reached: None, next: false, at: None, holds: Vec::new() },
            _ => return Piece::Marked { mark: Mark::Gone { was: vec![self] }, holds: Vec::new() },
        };
        shell.with_mark(Mark::Gone { was: self.whole() })
    }
}

fn freshened(new: &Piece) -> Piece {
    if new.inner().iter().all(is_inline) {
        return new.holding(fresh(&[], new.inner()));
    }
    new.holding(new.inner().iter().map(freshened).collect())
}

fn unmarked(marked: Vec<Piece>) -> Vec<Piece> {
    let mut held = Vec::with_capacity(marked.len());
    for piece in marked {
        match piece {
            Piece::Marked { mark: Mark::Gone { .. }, .. } => {}
            Piece::Marked { mark: Mark::Changed { .. }, holds } => held.extend(holds),
            Piece::Marked { mark: Mark::New, holds } => {
                held.extend(holds.iter().map(freshened));
            }
            _ => {
                let holds = unmarked(piece.inner().to_vec());
                held.push(piece.holding(holds));
            }
        }
    }
    held
}

pub(crate) fn fresh(was: &[Piece], now: &[Piece]) -> Vec<Piece> {
    differing(was, now, &|text| {
        ends(text.split_sentence_bounds().flat_map(|sentence| {
            let said = sentence.trim_end();
            [said, &sentence[said.len()..]].into_iter().filter(|part| !part.is_empty())
        }))
    })
}

fn spaced_as(was: &[Piece], now: &[Piece]) -> Vec<Piece> {
    let is_loose = now.iter().any(|piece| matches!(piece, Piece::Paragraph { .. }));
    let spaced = |piece: &Piece| match piece {
        Piece::Line { holds } if is_loose => Piece::Paragraph { holds: holds.clone() },
        Piece::Paragraph { holds } if !is_loose => Piece::Line { holds: holds.clone() },
        _ => piece.clone(),
    };
    was.iter().map(spaced).collect()
}

fn ends<'t>(parts: impl Iterator<Item = &'t str>) -> Vec<usize> {
    parts
        .scan(0, |end, part| {
            *end += part.len();
            Some(*end)
        })
        .collect()
}

fn differing(was: &[Piece], now: &[Piece], cut: &dyn Fn(&str) -> Vec<usize>) -> Vec<Piece> {
    let parts = |pieces: &[Piece]| {
        let mut text = String::new();
        said(pieces, &mut text);
        let mut from = 0;
        cut(&text)
            .into_iter()
            .map(|end| within(pieces, &mut 0, &(std::mem::replace(&mut from, end)..end)))
            .collect::<Vec<_>>()
    };
    let (old, new) = (parts(was), parts(now));
    let mut told = Vec::new();
    let mut from = 0;
    for (_, differs) in changes(&old, &new) {
        told.extend(new[from..differs.start].concat());
        from = differs.end;
        let holds = new[differs].concat();
        if !holds.is_empty() {
            told.push(Piece::Fresh { holds });
        }
    }
    told.extend(new[from..].concat());
    told
}

pub(crate) fn said(pieces: &[Piece], text: &mut String) {
    for piece in pieces {
        match piece.holds() {
            Some(holds) => said(holds, text),
            None => text.push_str(piece.atom()),
        }
    }
}

pub(crate) fn within(pieces: &[Piece], at: &mut usize, wanted: &Range<usize>) -> Vec<Piece> {
    let mut found = Vec::new();
    for piece in pieces {
        if let Some(holds) = piece.holds() {
            let held = within(holds, at, wanted);
            if !held.is_empty() {
                found.push(piece.holding(held));
            }
            continue;
        }
        let (from, said) = (*at, piece.atom());
        *at += said.len();
        match piece {
            Piece::Text { .. } => {
                let (start, end) = (wanted.start.max(from), wanted.end.min(*at));
                if start < end {
                    found.push(Piece::Text { text: said[start - from..end - from].to_owned() });
                }
            }
            _ if wanted.contains(&from) => found.push(piece.clone()),
            _ => {}
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use pinax_links::resolved::Files;

    use super::*;
    use crate::body::{Templates, laid_out, text};

    fn read(body: &str) -> Vec<Piece> {
        laid_out(body, &Files::of(&[]), &Templates::default())
    }

    fn told(pieces: &[Piece]) -> String {
        let mut told = String::new();
        for piece in pieces {
            let within = |holds: &[Piece]| self::told(holds);
            told += &match piece {
                Piece::Marked { mark: Mark::New, holds } => format!("+({})", within(holds)),
                Piece::Marked { mark: Mark::Changed { was }, holds } => {
                    format!("~({} < {})", within(holds), within(was))
                }
                Piece::Marked { mark: Mark::Gone { was }, .. } => format!("-({})", within(was)),
                Piece::Fresh { holds } => format!("[{}]", within(holds)),
                Piece::Cell { holds, .. } => format!("{}|", within(holds)),
                Piece::Strong { holds } => format!("*{}*", within(holds)),
                Piece::Break => "/".to_owned(),
                _ => piece.holds().map_or_else(|| piece.atom().to_owned(), within),
            };
        }
        told
    }

    fn since(was: &str, now: &str) -> String {
        told(&compared(&read(was), &read(now)))
    }

    #[test]
    fn a_change_of_one_s_own_takes_no_mark_but_that_of_the_block_it_changed() {
        let own = |was: &str, stood: &str, now: &str| {
            let now = read(now);
            told(&compared(&merged(&read(was), &read(stood), &now), &now))
        };
        let since = |was: &str, now: &str| self::since(was, now);
        let (was, stood) =
            ("Next: a\n\nIt holds.\n\nOld.\n\n- one\n- two\n", "Next: a\n\nIt leaks.\n\n- one\n- 2\n\nEnd.\n");
        let moved = |body: &str| body.replace("Next: a", "Next: b");
        assert_eq!(own(was, stood, &moved(stood)), since(&moved(was), &moved(stood)));
        assert_ne!(own(was, stood, &moved(stood)), told(&read(&moved(stood))));
        assert_eq!(own(was, stood, stood), since(was, stood));
        assert_eq!(
            own("- Next: a\n- one\n", "- Next: a\n- 1\n", "- Next: b\n- 1\n"),
            since("- one\n", "- 1\n").replacen("", "Next: b", 1)
        );
        assert_eq!(own("Next: a\n", "Next: b\n", "Next: c\n"), "Next: c", "the same block, changed by both");
    }

    #[test]
    fn the_sentences_that_differ_are_the_fresh_ones() {
        for (was, now, marked) in [
            ("A is. B is. C is.", "A is. B was. C is.", "~(A is. [B was.] C is. < A is. B is. C is.)"),
            ("A is. B is. C is.", "A was. B is. C was.", "~([A was.] B is. [C was.] < A is. B is. C is.)"),
            ("A is.", "A is. B is.", "~(A is.[ B is.] < A is.)"),
            ("A is. B is.", "A is.", "~(A is. < A is. B is.)"),
            ("A is. B is.", "A is. **B** is.", "~(A is. [*B* is.] < A is. B is.)"),
            ("**A is. B is.** C.", "**A is. B was.** C.", "~(*A is.** *[*B was.*] C. < *A is. B is.* C.)"),
            ("A `x. y` is. B.", "A `x. z` is. B.", "~([A x. z is.] B. < A x. y is. B.)"),
            ("- [ ] A. B.", "- [x] A. B.", "~([☑A.] B. < ☐A. B.)"),
            ("## A", "# A", "~(A < A)"),
            ("```\na\nb\n```", "```\na\nc\n```", "~(a\n[c] < a\nb)"),
        ] {
            assert_eq!(since(was, now), marked, "{was:?} to {now:?}");
        }
    }

    #[test]
    fn a_block_is_marked_where_it_stands() {
        for (was, now, marked) in [
            ("a\n\nb", "a\n\nb", "ab"),
            ("a\n\nb", "a\n\nx y\n\nb", "a+(x y)b"),
            ("a\n\nx\n\nb", "a\n\nb", "a-(x)b"),
            ("- a\n- b\n  - c\n", "- a\n- d\n  - c\n", "a~([d] < b)c"),
            ("- a\n", "- a\n- b\n  - c\n", "a+(bc)"),
            ("- a\n- b\n", "- b\n", "-(a)b"),
            ("- a\n- b\n", "- a\n- b\n\n- c\n", "ab+(c)"),
            ("- a\n\n- b\n", "- a\n- c\n", "a~([c] < b)"),
            ("> a\n>\n> b", "> a\n>\n> c", "a~([c] < b)"),
            ("a", "- a", "-(a)+(a)"),
            ("- a", "1. a", "-(a)+(a)"),
            ("|a|b|\n|-|-|\n|c|d|\n", "|a|b|\n|-|-|\n|c|e|\n", "a|b|c|~([e] < c|d|)|"),
            ("|a|b|\n|-|-|\n|c|d|\n", "|a|b|\n|-|-|\n|c|d|\n|e|f|\n", "a|b|c|d|e|+(f)|"),
            ("|a|b|\n|-|-|\n|c|d|\n", "|a|b|\n|-|-|\n", "a|b|-(c|d|)|"),
            ("---", "a", "-(\u{fffc})+(a)"),
        ] {
            assert_eq!(since(was, now), marked, "{was:?} to {now:?}");
        }
    }

    #[test]
    fn a_block_is_told_from_an_added_one_by_what_it_says() {
        assert_eq!(since("one two three", "new here\n\none two four"), "+(new here)~([one two four] < one two three)");
        assert_eq!(
            since("one two three\n\nfour five six", "one two 3\n\nnew\n\nfour five 6"),
            "~([one two 3] < one two three)+(new)~([four five 6] < four five six)"
        );
    }

    #[test]
    fn a_body_rewritten_whole_is_paired_in_its_order() {
        let body = |word: &str| (0..60).map(|n| format!("{word} {n}")).collect::<Vec<_>>().join("\n\n");
        let marked = compared(&read(&body("a")), &read(&body("b")));
        assert_eq!(told(&marked[59..]), "~([b 59] < a 59)");
    }

    #[test]
    fn nothing_to_say_is_still_a_piece() {
        assert_eq!(compared(&[Piece::Rule], &[Piece::Rule]), [Piece::Rule]);
        assert_eq!(fresh(&[], &[]), []);
        assert_eq!(fresh(&[], &[text("a")]), [Piece::Fresh { holds: vec![text("a")] }]);
    }
}
