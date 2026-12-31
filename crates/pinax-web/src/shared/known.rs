use pinax_kernel::relpath::RelPath;
use pinax_links::headings::{PART, SECTION};
use pinax_views::change::milestone::{MilestoneShown, MilestonesShown, NONE_YET};
use pinax_views::page::{self, BECAUSE, DECISIONS, Dates, Day, MILESTONES, Reached, STATE};
use unicode_segmentation::UnicodeSegmentation;

use crate::shared::body::{Caption, Laid, Part, Piece, spaced, text};
use crate::shared::marks::{said, within};
use crate::shared::reading::Reading;

pub(crate) fn words(pieces: &[Piece]) -> String {
    let mut text = String::new();
    said(pieces, &mut text);
    text
}

pub(crate) fn opens(piece: &Piece) -> bool {
    matches!(piece, Piece::Heading { level, .. } if *level <= SECTION)
}

pub(crate) fn is_named(piece: &Piece, name: &str) -> bool {
    matches!(piece, Piece::Heading { level: SECTION, holds, .. } if words(holds).trim() == name)
}

pub(crate) fn sections(pieces: Vec<Piece>) -> Vec<Vec<Piece>> {
    let mut found = vec![Vec::new()];
    for piece in pieces {
        if opens(&piece) {
            found.push(Vec::new());
        }
        if let Some(section) = found.last_mut() {
            section.push(piece);
        }
    }
    found
}

fn level(section: &[Piece]) -> u8 {
    match section.first() {
        Some(Piece::Heading { level, .. }) if *level <= SECTION => *level,
        _ => 0,
    }
}

pub(crate) fn filled(sections: Vec<Vec<Piece>>) -> Vec<Vec<Piece>> {
    let mut kept: Vec<Vec<Piece>> = Vec::new();
    for section in sections.into_iter().rev() {
        let holds = section.len() > usize::from(level(&section) > 0);
        if holds || level(&section) > 0 && kept.last().is_some_and(|below| level(below) > level(&section)) {
            kept.push(section);
        }
    }
    kept.reverse();
    kept
}

#[derive(Default)]
pub(crate) struct Know<'a> {
    pub(crate) checked: Option<String>,
    pub(crate) reached: Option<&'a Reached>,
    pub(crate) milestones: Option<&'a MilestonesShown>,
}

pub(crate) fn known(laid: Laid, dates: Dates, of: Know<'_>) -> Vec<Piece> {
    let Know { checked, reached, milestones } = of;
    let mut lines = laid.ticks.into_iter();
    let mut sections = sections(laid.pieces);
    let milestones = match milestones {
        Some(MilestonesShown::Held(held)) => held.as_slice(),
        Some(MilestonesShown::NoneAt(line)) => {
            none_yet(&mut sections, sections_before(&laid.headings, Some(*line)), laid.headings.contains(line));
            &[]
        }
        Some(MilestonesShown::NoneBefore(line)) => {
            none_yet(&mut sections, sections_before(&laid.headings, *line), false);
            &[]
        }
        None => &[],
    };
    let mut sections = filled(sections);
    for section in &mut sections {
        let held: Vec<usize> = lines.by_ref().take(ticks(section)).collect();
        let Some((heading, rest)) = section.split_first_mut() else { continue };
        if is_named(heading, MILESTONES) {
            let Some(reached) = reached else { continue };
            stepped(rest, dates, &held, milestones);
            captioned(heading, Some(captions(reached)));
        } else if is_named(heading, STATE) {
            captioned(heading, checked.clone().map(|said| Caption { said, part: None }));
        } else if is_named(heading, DECISIONS) {
            let blocks = section.split_off(1);
            section.extend(decided(blocks, dates));
        }
    }
    let mut known = sections.concat();
    if let Some(reached) = reached {
        next(&mut known, reached, dates);
    }
    known
}

fn ticks(pieces: &[Piece]) -> usize {
    pieces.iter().map(|piece| usize::from(matches!(piece, Piece::Tick { .. })) + ticks(piece.inner())).sum()
}

fn none_yet(sections: &mut Vec<Vec<Piece>>, at: usize, is_there: bool) {
    if !is_there {
        let holds = vec![text(MILESTONES)];
        sections.insert(at, vec![Piece::Heading { level: SECTION, part: None, caption: None, holds }]);
    }
    sections[at].push(Piece::Yet { text: NONE_YET.to_owned() });
}

fn sections_before(headings: &[usize], line: Option<usize>) -> usize {
    1 + headings.iter().filter(|heading| line.is_none_or(|line| **heading < line)).count()
}

pub(crate) fn milestones_stand(pieces: &[Piece]) -> Option<usize> {
    pieces.iter().position(|piece| through(piece).is_some_and(|head| is_named(&head, MILESTONES)))
}

fn captioned(heading: &mut Piece, said: Option<Caption>) {
    if let Piece::Heading { caption, .. } = heading {
        *caption = said;
    }
}

pub(crate) fn says_checked(pieces: &[Piece]) -> bool {
    pieces.iter().any(|piece| matches!(piece, Piece::Heading { caption: Some(Caption { part: None, .. }), .. }))
}

fn captions(reached: &Reached) -> Caption {
    let (done, of) = (reached.done, reached.of);
    Caption { said: format!("{done} of {of} reached"), part: Some(Part { done, of }) }
}

fn tick_of(item: &Piece) -> Option<bool> {
    match item.inner().first()?.inner().first()? {
        Piece::Tick { done } => Some(*done),
        _ => None,
    }
}

fn stepped(pieces: &mut [Piece], dates: Dates, mut lines: &[usize], milestones: &[(usize, MilestoneShown)]) {
    let mut first_of = |piece: &Piece| {
        let (held, rest) = lines.split_at(ticks(std::slice::from_ref(piece)));
        lines = rest;
        milestones.iter().find(|(line, _)| held.first() == Some(line)).map(|(_, of)| of.clone())
    };
    for piece in pieces {
        if let Piece::List { start: None, holds } = piece
            && holds.iter().any(|item| tick_of(item).is_some())
        {
            let steps = std::mem::take(holds).into_iter().map(|item| {
                let first = first_of(&item);
                step(item, dates, first)
            });
            *piece = Piece::Steps { holds: steps.collect() };
        } else {
            first_of(piece);
        }
    }
}

fn step(item: Piece, dates: Dates, first: Option<MilestoneShown>) -> Piece {
    let reached = tick_of(&item);
    let milestone = first.filter(|_| reached.is_some());
    let mut holds = item.inner().to_vec();
    let mut at = None;
    if reached.is_some()
        && let Some(first) = holds.first_mut()
    {
        let rest = &first.inner()[1..];
        let text = words(rest);
        let opening = dates.opening(&text);
        let from = opening.as_ref().map_or(0, |(_, from)| *from);
        *first = first.holding(within(rest, &mut 0, &(from..text.len())));
        at = opening.map(|(day, _)| day);
    }
    Piece::Step { reached, next: false, at, milestone, holds }
}

fn awaits(piece: &Piece, reached: &Reached, dates: Dates) -> bool {
    let is_next = |said: &str| dates.opening(said).is_some_and(|(day, _)| reached.is_next(&day));
    let is_here = match piece {
        Piece::Step { reached: Some(false), at: Some(day), .. } => reached.is_next(day),
        Piece::Item { holds } => {
            let first = holds.first().map(Piece::inner).unwrap_or_default();
            tick_of(piece) == Some(false) && is_next(&words(first.get(1..).unwrap_or_default()))
        }
        _ => false,
    };
    is_here || piece.inner().iter().any(|held| awaits(held, reached, dates))
}

fn next(pieces: &mut [Piece], reached: &Reached, dates: Dates) {
    let steps = pieces.iter_mut().filter_map(|piece| match piece {
        Piece::Steps { holds } => Some(holds),
        _ => None,
    });
    if let Some(Piece::Step { next, .. }) = steps.flatten().find(|step| awaits(step, reached, dates)) {
        *next = true;
    }
}

fn decided(pieces: Vec<Piece>, dates: Dates) -> Vec<Piece> {
    let mut blocks: Vec<Vec<Piece>> = vec![Vec::new()];
    for piece in pieces {
        if matches!(piece, Piece::Heading { level: PART, .. }) {
            blocks.push(Vec::new());
        }
        if let Some(block) = blocks.last_mut() {
            block.push(piece);
        }
    }
    let read: Vec<Option<Piece>> = blocks.iter().map(|block| decision(block, dates)).collect();
    let mut decisions: Vec<Piece> = read.iter().flatten().cloned().collect();
    decisions.sort_by_key(|decision| match decision {
        Piece::Decision { struck, at, .. } => (*struck, std::cmp::Reverse(at.as_ref().map(|at| at.on.clone()))),
        _ => (true, std::cmp::Reverse(None)),
    });
    let mut decisions = decisions.into_iter();
    let placed = blocks.into_iter().zip(read).map(|(block, read)| match read {
        Some(_) => decisions.next().into_iter().collect(),
        None => block,
    });
    placed.collect::<Vec<_>>().concat()
}

fn decision(block: &[Piece], dates: Dates) -> Option<Piece> {
    let (Piece::Heading { level: PART, holds, .. }, reason) = block.split_first()? else { return None };
    let (at, end) = dates.closing(&words(holds))?;
    Some(titled(within(holds, &mut 0, &(0..end)), Some(at), reason))
}

fn titled(mut title: Vec<Piece>, at: Option<Day>, reason: &[Piece]) -> Piece {
    let struck = matches!(title.as_slice(), [Piece::Struck { .. }]);
    if struck {
        title = title.iter().flat_map(Piece::inner).cloned().collect();
    }
    let title = Piece::Heading { level: PART, part: None, caption: None, holds: title };
    Piece::Decision { struck, at, holds: [&[title], reason].concat() }
}

fn with_its_reason(item: &Piece) -> Option<Piece> {
    let (Piece::Line { holds } | Piece::Paragraph { holds }, more) = item.inner().split_first()? else { return None };
    let said = words(holds);
    let end = said.find(BECAUSE);
    let title = within(holds, &mut 0, &(0..end.unwrap_or(said.len())));
    let because = end.map(|end| within(holds, &mut 0, &(end + BECAUSE.len()..said.len())));
    let reason: Vec<Piece> = because.map(|holds| Piece::Paragraph { holds }).into_iter().chain(more.to_vec()).collect();
    Some(titled(title, None, &reason))
}

pub(crate) fn decided_there(section: &str, read: &Reading<'_>) -> Vec<Piece> {
    let whole = |item: &Piece, start| Piece::List { start, holds: vec![item.clone()] };
    let each = |piece: Piece| match &piece {
        Piece::List { start, holds } => {
            let written = holds.iter().filter(|item| !item.inner().is_empty());
            written.map(|item| with_its_reason(item).unwrap_or_else(|| whole(item, *start))).collect()
        }
        _ => vec![piece],
    };
    read.uncommented(section).into_iter().flat_map(each).collect()
}

fn blocks<'p>(pieces: &'p [Piece], found: &mut Vec<&'p Piece>) {
    for piece in pieces {
        match piece {
            Piece::Paragraph { .. }
            | Piece::Line { .. }
            | Piece::Heading { .. }
            | Piece::Cell { .. }
            | Piece::Block { .. } => found.push(piece),
            _ => blocks(piece.inner(), found),
        }
    }
}

fn goes(pieces: &[Piece], path: &str, at: &mut usize) -> Option<std::ops::Range<usize>> {
    for piece in pieces {
        let from = *at;
        if !piece.inner().is_empty() {
            if let Some(found) = goes(piece.inner(), path, at) {
                return Some(found);
            }
            continue;
        }
        *at += words(std::slice::from_ref(piece)).len();
        if matches!(piece, Piece::Page { path: to, .. } if to == path) {
            return Some(from..*at);
        }
    }
    None
}

pub(crate) fn mention(pieces: &[Piece], path: &RelPath, is_told: impl Fn(&[Piece]) -> bool) -> Option<String> {
    let mut read = Vec::new();
    blocks(pieces, &mut read);
    read.into_iter().find_map(|block| {
        let holds = untold(block.inner());
        let link = goes(&holds, path.as_str(), &mut 0)?;
        let text = words(&holds);
        let sentences = text.split_sentence_bound_indices();
        let mut around = sentences.filter(|(from, said)| *from < link.end && from + said.len() > link.start);
        let (from, first) = around.next()?;
        let to = around.last().map_or(from + first.len(), |(at, said)| at + said.len());
        is_told(&within(&holds, &mut 0, &(from..to))).then(|| spaced(&text[from..to]))
    })
}

fn untold(holds: &[Piece]) -> Vec<Piece> {
    holds.iter().filter(|piece| !matches!(piece, Piece::Tick { .. })).cloned().collect()
}

pub(crate) fn inline(words: &str, read: &Reading<'_>) -> Vec<Piece> {
    match read.uncommented(words).as_slice() {
        [Piece::Paragraph { holds }] => holds.clone(),
        _ => read.linked(words),
    }
}

pub(crate) fn decisions(section: &str, read: &Reading<'_>) -> Vec<Vec<Piece>> {
    let laid = read.uncommented(section);
    let whole = laid.iter().flat_map(|piece| match piece {
        Piece::List { holds, .. } => holds.iter().collect(),
        _ => vec![piece],
    });
    let mut decided = Vec::new();
    for piece in whole.filter(|piece| !read.names_unsaid(std::slice::from_ref(piece))) {
        blocks(std::slice::from_ref(piece), &mut decided);
    }
    let said = decided.into_iter().map(|block| untold(block.inner()));
    said.filter(|decision| !words(decision).trim().is_empty()).collect()
}

pub(crate) fn opens_with(pieces: &[Piece], summary: &str) -> bool {
    let Some(Piece::Paragraph { holds }) = pieces.first() else { return false };
    let (text, summary) = (spaced(&words(holds)), spaced(summary));
    text.strip_prefix(&summary).is_some_and(|rest| !rest.starts_with(char::is_alphanumeric))
}

pub(crate) fn through(piece: &Piece) -> Option<Piece> {
    match piece {
        Piece::Marked { holds, .. } => holds.first().cloned(),
        _ => Some(piece.clone()),
    }
}

pub(crate) fn evidence_stands(pieces: &[Piece]) -> Option<usize> {
    let is_it = |piece: &Piece| through(piece).is_some_and(|head| is_named(&head, page::Part::Evidence.name()));
    pieces.iter().position(is_it)
}

pub(crate) fn work_stands(pieces: &[Piece], first: bool) -> usize {
    let heads: Vec<(usize, Piece)> =
        pieces.iter().enumerate().filter_map(|(at, piece)| Some((at, through(piece).filter(opens)?))).collect();
    let has_some = |at: usize| !matches!(pieces.get(at + 1).and_then(through), Some(Piece::Yet { .. }));
    let steps = heads.iter().position(|(at, heading)| is_named(heading, MILESTONES) && has_some(*at));
    let steps = steps.filter(|_| !first);
    heads.get(steps.map_or(0, |at| at + 1)).map_or(pieces.len(), |(at, _)| *at)
}

#[cfg(test)]
mod tests {
    use pinax_links::resolved::Files;

    use super::*;
    use crate::shared::body::{Templates, past_its_title};

    fn dates() -> Dates {
        Dates::new("2026-12-09".parse().expect("a date"))
    }

    fn read(body: &str) -> Laid {
        let files = Files::of(&[RelPath::new("projects/a.md").expect("a path")]);
        past_its_title(body, "A", &files, &Templates::default())
    }

    fn told(pieces: &[Piece]) -> Vec<String> {
        let one = |piece: &Piece| match piece {
            Piece::Heading { caption: Some(caption), holds, .. } => format!("{} ({})", words(holds), caption.said),
            Piece::Decision { struck, at, holds } => {
                format!(
                    "{}{} [{}]",
                    if *struck { "~" } else { "" },
                    holds.iter().map(|held| words(held.inner())).collect::<Vec<_>>().join("/"),
                    at.as_ref().map_or("", |at| &at.on)
                )
            }
            _ => words(std::slice::from_ref(piece)),
        };
        pieces.iter().map(one).collect()
    }

    #[test]
    fn a_section_that_holds_nothing_is_left_out_and_text_before_the_first_stays() {
        let body = "a\n\n## B\n\n## C\n\n### D\n\n# E\n\n## F\nf\n";
        assert_eq!(told(&known(read(body), dates(), Know::default())), ["a", "C", "D", "E", "F", "f"]);
        assert_eq!(told(&known(read("# A\n\n## B\n\n# C\n\n# D\nd\n"), dates(), Know::default())), ["D", "d"]);
        assert_eq!(known(read(""), dates(), Know::default()), []);
    }

    #[test]
    fn the_steps_of_every_list_of_milestones_have_one_next() {
        let body = "## Milestones\n\n- [ ] 2026-12-20 — a\n- [x] 2026-12-01 — b\n  - [ ] c\n\nand\n\n- [ ] 2026-12-13 — d\n  - [ ] 2026-12-12 — e\n\n1. [ ] f\n";
        let next = Some(("2026-12-12".parse().expect("a date"), "e".to_owned()));
        let reached = Reached { done: 1, of: 5, next };
        let known = known(read(body), dates(), Know { reached: Some(&reached), ..Know::default() });
        assert_eq!(told(&known)[0], "Milestones (1 of 5 reached)");
        assert_eq!(told(&known).last().map(String::as_str), Some("☐f"), "a numbered list stays one");
        let none = super::known(read("## Milestones\n\n1. [ ] a\n"), dates(), Know::default());
        assert_eq!(told(&none), ["Milestones", "☐a"]);
        let steps = known.iter().filter(|piece| matches!(piece, Piece::Steps { .. })).flat_map(Piece::inner);
        let is: Vec<(Option<bool>, bool, String)> = steps
            .map(|step| match step {
                Piece::Step { reached, next, holds, .. } => (*reached, *next, words(&holds[..1])),
                _ => panic!("a step, not {step:?}"),
            })
            .collect();
        assert_eq!(
            is,
            [
                (Some(false), false, "a".to_owned()),
                (Some(true), false, "b".to_owned()),
                (Some(false), true, "d".to_owned())
            ]
        );
    }

    #[test]
    fn a_decision_is_read_from_its_heading_and_what_is_none_keeps_its_place() {
        let body = "## Decisions\n\nx\n\n### ~~a~~ — 2026-12-08\n\nr\n\n#### s\n\n### b\n\n### **c** d — 2026-12-01\n\n### ~~e — 2026-12-09~~\n\n### — 2026-12-01\n\n### f — 2026-13-01\n\n### ~~g~~ h — 2026-12-02\n";
        assert_eq!(
            told(&known(read(body), dates(), Know::default()))[1..],
            [
                "x",
                "g h [2026-12-02]",
                "b",
                "c d [2026-12-01]",
                "~e [2026-12-09]",
                "— 2026-12-01",
                "f — 2026-13-01",
                "~a/r/s [2026-12-08]"
            ]
        );
    }

    #[test]
    fn a_mention_is_the_sentence_that_holds_the_link() {
        let path = RelPath::new("projects/a.md").expect("a path");
        for (body, sentence) in [
            ("One. Two [[a|St. Ann]] here. Three.", Some("Two St. Ann here.")),
            ("- [x] **see [[a]]** now", Some("see a now")),
            ("| x |\n|-|\n| of [[a]] |\n", Some("of a")),
            ("`[[a]]`", None),
        ] {
            assert_eq!(mention(&read(body).pieces, &path, |_| true).as_deref(), sentence, "{body:?}");
        }
    }
}
