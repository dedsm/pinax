use serde::Serialize;

use crate::{Criterion, Story, is_day};

const BUILD: &str = "`- **Build**: <YYYY-MM-DD>` (docs/design/epics/index.md, Format)";

const CHECKED: &str =
    "`- **Checked**: <criterion>, <YYYY-MM-DD>: <what came of it>` (docs/design/epics/index.md, Format)";

#[derive(Serialize)]
pub struct Owed<'a> {
    label: &'a str,
    text: &'a str,
}

struct Look<'a> {
    label: &'a str,
    day: &'a str,
    outcome: &'a str,
}

fn look(line: &str) -> Look<'_> {
    let (label, rest) = line.split_once(',').unwrap_or((line, ""));
    let (day, outcome) = rest.split_once(':').unwrap_or((rest, ""));
    Look { label: label.trim(), day: day.trim(), outcome: outcome.trim() }
}

fn persons<'a>(story: &'a Story, criteria: &'a [Criterion]) -> impl Iterator<Item = Owed<'a>> {
    criteria.iter().filter(|c| c.tag == "person").filter_map(|c| {
        let (ids, text) = c.text.strip_prefix('(')?.split_once(')')?;
        ids.split([',', ' ']).any(|id| id == story.id).then(|| Owed { label: &c.label, text: text.trim() })
    })
}

pub fn labels<'a>(story: &'a Story, criteria: &'a [Criterion]) -> Vec<&'a str> {
    persons(story, criteria).map(|c| c.label).collect()
}

pub fn owed<'a>(story: &'a Story, criteria: &'a [Criterion]) -> Vec<Owed<'a>> {
    if story.status != "done" {
        return Vec::new();
    }
    let checked = |label: &str| story.checked.iter().any(|line| look(line).label == label);
    persons(story, criteria)
        .filter(|c| story.build.is_some() || story.owed.iter().any(|named| named == c.label))
        .filter(|c| !checked(c.label))
        .collect()
}

pub fn problems(story: &Story, criteria: &[Criterion]) -> Vec<String> {
    let id = &story.id;
    let known = |label: &str| persons(story, criteria).any(|c| c.label == label);
    let build = story
        .build
        .iter()
        .filter(|day| !is_day(day))
        .map(|day| format!("story {id}'s Build is no day: {day:?}: {BUILD}"));
    let checked = story.checked.iter().filter_map(|line| {
        let Look { label, day, outcome } = look(line);
        let why = if !known(label) {
            format!("names no criterion of it that a person checks: {label:?}")
        } else if !is_day(day) {
            format!("gives {label} no day: {day:?}")
        } else if outcome.is_empty() {
            format!("does not say what came of {label}")
        } else {
            return None;
        };
        Some(format!("story {id}'s Checked {why}: {CHECKED}"))
    });
    let owed = story
        .owed
        .iter()
        .filter(|label| !known(label))
        .map(|label| format!("story {id}'s Owed names no criterion of it that a person checks: {label:?}"));
    build.chain(checked).chain(owed).collect()
}
