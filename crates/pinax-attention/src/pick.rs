//! The pick (brain.py 8001–8002 `REASONS`, 8447–8474 `_pick`, 8924–8930 `_badge`): ranked candidates, each item
//! once at its best reason; `day.pick_max` places, `day.focus_reserve` of them kept for the most urgent focus items
//! (capped by how many there are), lower ranks filling what is left; what did not fit, counted by reason.

use std::collections::BTreeSet;

use pinax_kernel::date::Date;
use strum::{IntoStaticStr, VariantArray};

use crate::item::Item;

/// Why an item is picked, in rank order (brain's `REASONS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "snake_case")]
pub enum Reason {
    Overdue,
    OwedAlert,
    DueLead,
    MeetingToday,
    Focus,
    Owed,
    DueSoon,
    Quiet,
}

impl Reason {
    pub fn name(self) -> &'static str {
        self.into()
    }

    /// Whether a pick for it needs the person today: what the app icon's badge counts.
    pub fn needs_today(self) -> bool {
        matches!(self, Reason::Overdue | Reason::OwedAlert | Reason::MeetingToday)
    }
}

/// What ranks candidates of one reason: a date (an undated one after every date, as brain's "9999-99-99"), or a
/// number (the most quiet first, as its negation).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rank {
    Date(Option<Date>),
    Number(i64),
}

/// A candidate: its reason, what ranks it within its reason, and its item.
#[derive(Clone, Debug)]
pub struct Candidate {
    pub reason: Reason,
    pub rank: Rank,
    pub item: Item,
}

/// A place in the pick: its rank from 1, its reason and its item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picked {
    pub rank: usize,
    pub reason: Reason,
    pub item: Item,
}

/// What did not fit, by reason, every reason listed.
pub type More = Vec<(Reason, usize)>;

/// The pick from `candidates`: `pick_max` places, `reserve` of them for the focus items; and what did not fit.
pub fn pick(candidates: Vec<Candidate>, pick_max: usize, reserve: usize) -> (Vec<Picked>, More) {
    let mut sorted = candidates;
    sorted.sort_by(|a, b| sort_key(a).cmp(&sort_key(b)));
    let mut seen = BTreeSet::new();
    let ranked: Vec<(Reason, Item)> =
        sorted.into_iter().filter(|c| seen.insert(c.item.id.clone())).map(|c| (c.reason, c.item)).collect();
    let focus: Vec<usize> = (0..ranked.len()).filter(|&i| ranked[i].0 == Reason::Focus).collect();
    let reserved: BTreeSet<usize> = focus.iter().take(reserve).copied().collect();
    let room = pick_max.saturating_sub(reserved.len());
    let mut chosen = reserved.clone();
    for i in 0..ranked.len() {
        if chosen.len() - reserved.len() >= room {
            break;
        }
        chosen.insert(i);
    }
    let mut more: More = Reason::VARIANTS.iter().map(|&r| (r, 0)).collect();
    let mut picked = Vec::new();
    for (i, (reason, item)) in ranked.into_iter().enumerate() {
        if chosen.contains(&i) {
            picked.push(Picked { rank: picked.len() + 1, reason, item });
        } else if let Some(slot) = more.iter_mut().find(|(r, _)| *r == reason) {
            slot.1 += 1;
        }
    }
    (picked, more)
}

/// A candidate's place in the ranking: its reason, its rank within it, then its id.
fn sort_key(c: &Candidate) -> (Reason, SortRank, &str) {
    (c.reason, SortRank(c.rank), c.item.id.as_str())
}

/// A rank, an undated one after every date.
#[derive(Clone, Copy, PartialEq, Eq)]
struct SortRank(Rank);

impl PartialOrd for SortRank {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SortRank {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self.0, other.0) {
            (Rank::Date(a), Rank::Date(b)) => match (a, b) {
                (Some(a), Some(b)) => a.cmp(&b),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            },
            (Rank::Number(a), Rank::Number(b)) => a.cmp(&b),
            // One reason's candidates rank alike.
            (Rank::Date(_), Rank::Number(_)) => std::cmp::Ordering::Less,
            (Rank::Number(_), Rank::Date(_)) => std::cmp::Ordering::Greater,
        }
    }
}

/// How many picks need the person today, as the app icon's text; none at 0. It never names anything.
pub fn badge(pick: &[Picked]) -> Option<String> {
    let n = pick.iter().filter(|p| p.reason.needs_today()).count();
    (n > 0).then(|| n.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::Item;

    fn date(text: &str) -> Option<Date> {
        Some(text.parse().expect("a date"))
    }

    fn c(reason: Reason, rank: Option<Date>, id: &str) -> Candidate {
        Candidate { reason, rank: Rank::Date(rank), item: Item::bare(id) }
    }

    fn over() -> Vec<Candidate> {
        ["2026-12-01", "2026-12-02", "2026-12-03"]
            .iter()
            .enumerate()
            .map(|(n, d)| c(Reason::Overdue, date(d), &format!("o{}", n + 1)))
            .collect()
    }

    /// The ids picked, and what did not fit, by reason, the reasons with none left out.
    fn run(candidates: Vec<Candidate>, pick_max: usize, reserve: usize) -> (Vec<String>, Vec<(&'static str, usize)>) {
        let (picked, more) = pick(candidates, pick_max, reserve);
        let ranks: Vec<usize> = picked.iter().map(|p| p.rank).collect();
        assert_eq!(ranks, (1..=picked.len()).collect::<Vec<_>>());
        let more = more.into_iter().filter(|(_, n)| *n > 0).map(|(r, n)| (r.name(), n)).collect();
        (picked.into_iter().map(|p| p.item.id).collect(), more)
    }

    #[test]
    fn the_places() {
        let focus = |d: Option<&str>, id: &str| c(Reason::Focus, d.and_then(date), id);
        let soon = |d: &str, id: &str| c(Reason::DueSoon, date(d), id);
        // the overflow keeps the reserved focus place
        let mut cands = over();
        cands.extend([focus(Some("2027-01-01"), "f1"), focus(None, "f2")]);
        assert_eq!(run(cands, 3, 1), (vec!["o1".into(), "o2".into(), "f1".into()], vec![("overdue", 1), ("focus", 1)]));
        // the reserve goes to the most urgent focus items
        let mut cands = over();
        cands.extend([focus(None, "aa"), focus(Some("2027-03-01"), "zb"), focus(Some("2026-12-20"), "za")]);
        assert_eq!(run(cands, 3, 2), (vec!["o1".into(), "za".into(), "zb".into()], vec![("overdue", 2), ("focus", 1)]));
        // no reserve lets the top ranks take every place
        let mut cands = over();
        cands.push(focus(None, "f1"));
        assert_eq!(run(cands, 3, 0), (vec!["o1".into(), "o2".into(), "o3".into()], vec![("focus", 1)]));
        // the reserve is capped by the number of focus items
        let mut cands = over();
        cands.push(focus(None, "f1"));
        assert_eq!(run(cands, 3, 2), (vec!["o1".into(), "o2".into(), "f1".into()], vec![("overdue", 1)]));
        // lower ranks fill what is left
        let cands = vec![over().remove(0), focus(None, "f1"), soon("2026-12-12", "s1"), soon("2026-12-13", "s2")];
        assert_eq!(run(cands, 4, 2), (vec!["o1".into(), "f1".into(), "s1".into(), "s2".into()], vec![]));
        // the pick is capped at pick_max
        let cands = (1..=4).map(|n| soon(&format!("2026-12-1{n}"), &format!("s{n}"))).collect();
        assert_eq!(run(cands, 2, 0), (vec!["s1".into(), "s2".into()], vec![("due_soon", 2)]));
        // ties break by date, then id
        let cands = ["b", "a", "c"].iter().map(|x| c(Reason::Overdue, date("2026-12-05"), x)).collect();
        assert_eq!(run(cands, 8, 0), (vec!["a".into(), "b".into(), "c".into()], vec![]));
        // each item once, at its best reason
        let (picked, _) = pick(vec![focus(None, "o1"), over().remove(0)], 8, 2);
        let reasons: Vec<Reason> = picked.iter().map(|p| p.reason).collect();
        assert_eq!(reasons, [Reason::Overdue]);
    }

    #[test]
    fn a_number_ranks_the_most_quiet_first_when_negated() {
        let quiet = |n: i64, id: &str| {
            let mut cand = c(Reason::Quiet, None, id);
            cand.rank = Rank::Number(-n);
            cand
        };
        assert_eq!(run(vec![quiet(30, "a"), quiet(60, "b")], 8, 0).0, ["b", "a"]);
    }

    #[test]
    fn the_badge_counts_what_needs_the_person_today() {
        let (picked, _) = pick(vec![over().remove(0), c(Reason::DueSoon, date("2026-12-12"), "s1")], 8, 0);
        assert_eq!(badge(&picked).as_deref(), Some("1"));
        assert_eq!(badge(&[]), None);
    }
}
