use std::collections::BTreeMap;

use pinax_views::day_text::{GroupWords, PageWords, RowWords};
use schemars::JsonSchema;
use serde::Serialize;

use crate::shared::answer::Request;
use crate::shared::asks::Offer;
use crate::shared::curtain::{Shareable, Sight, shareable};
use crate::shared::following::Follows;

pub struct Asks<'a, S> {
    pub day: Box<dyn Fn(Sight<'_>) -> S + 'a>,
}

shareable! {
    PageWords => true,
}

impl<'a, S> Asks<'a, S> {
    pub(crate) fn offers(&self, request: &Request) -> Option<Offer<'_, 'a>>
    where
        S: Follows,
    {
        (request.path == "/api/day")
            .then(|| Offer::follows(|run, asked| run.shows(asked, || Some((self.day)(asked.sight).into()))))
    }
}

/// A row of the day that was not on the screen, or read differently there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct DayMark {
    pub id: String,
    pub new: bool,
}

pub(crate) fn told(was: &PageWords, stood: &PageWords, now: &PageWords) -> PageWords {
    let by_id = |words| rows(words).map(|row| (row.id.as_str(), row)).collect::<BTreeMap<&str, &RowWords>>();
    let (was, stood) = (by_id(was), by_id(stood));
    let told = |row: &RowWords| match stood.get(row.id.as_str()) {
        Some(stood) if stood.reads_as(row) => was.get(row.id.as_str()).map(|row| (*row).clone()),
        _ => Some(row.clone()),
    };
    let groups = |groups: &[GroupWords]| -> Vec<GroupWords> {
        let told = groups
            .iter()
            .map(|group| GroupWords { rows: group.rows.iter().filter_map(told).collect(), ..group.clone() });
        told.collect()
    };
    PageWords { groups: groups(&now.groups), lists: groups(&now.lists), ..now.clone() }
}

fn rows(words: &PageWords) -> impl Iterator<Item = &RowWords> {
    words.groups.iter().chain(&words.lists).flat_map(|group| &group.rows)
}

pub(crate) fn marked(was: &PageWords, now: &PageWords) -> Vec<DayMark> {
    let shown: BTreeMap<&str, &RowWords> = rows(was).map(|row| (row.id.as_str(), row)).collect();
    rows(now)
        .filter(|row| shown.get(row.id.as_str()).is_none_or(|was| !was.reads_as(row)))
        .map(|row| DayMark { id: row.id.clone(), new: !shown.contains_key(row.id.as_str()) })
        .collect()
}
