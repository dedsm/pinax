use pinax_kernel::date::{LocalDateTime, in_words};
use pinax_views::words::{capital, day, listed_in_words};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::updates::{Update, UpdateWords};

const GUIDE: &str = "https://dedsm.github.io/pinax/guides/look-after-the-store/#after-you-install-a-newer-pinax";

const OF_A_PROFILE: &str = "nix --extra-experimental-features \"nix-command flakes\" profile upgrade --all";

const TOLD: usize = 3;

pub struct Newest {
    pub looked: Option<LocalDateTime>,
    pub now: LocalDateTime,
    pub running: String,
    pub newer: Option<Newer>,
    pub daily: bool,
    pub kept: Option<String>,
}

pub struct Newer {
    pub version: String,
    pub new: Vec<String>,
    pub rest: Option<String>,
    pub page: String,
    pub had: Had,
    pub update: Option<Update>,
}

pub enum Had {
    WithNix,
    ByTheLine(String),
    ByNeither,
}

/// What is known of the newest Pinax: when it was `looked` for with an answer, the `newer` one there is, whether it is
/// looked for `daily`, and the file that says so when it cannot be written, where it is `kept`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NewestWords {
    pub looked: Option<String>,
    pub newer: Option<NewerWords>,
    pub daily: bool,
    pub kept: Option<String>,
}

/// A newer Pinax: what is `new` in it, how much besides, the page of its `notes`, whom this one was installed `by`, and how
/// it is had: the `update` this page does, or the `ways` to have it and where the `guide` is of what is left to do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NewerWords {
    pub version: String,
    pub new: Vec<String>,
    pub rest: Option<String>,
    pub notes: String,
    pub by: Option<String>,
    pub update: Option<UpdateWords>,
    pub ways: Vec<WayWords>,
    pub guide: Option<GuideWords>,
}

/// One way to have the newer Pinax, and the command to `run` for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct WayWords {
    pub said: String,
    pub run: Option<String>,
}

/// What the guide has, and its address.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GuideWords {
    pub said: String,
    pub to: String,
}

/// Whether a look that was asked for was `answered`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct LookTold {
    pub answered: bool,
}

/// The daily look is to be `on`, or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DailyAsked {
    pub on: bool,
}

/// Why the setting of the daily look was not written, when it was `refused`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct DailyTold {
    pub refused: Option<String>,
}

/// The message of this `version` was closed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ToldAsked {
    pub version: String,
}

pub fn rest(changed: usize, removed: usize, fixed: usize) -> Option<String> {
    let counts = [
        (changed, "change", "changes"),
        (removed, "thing taken away", "things taken away"),
        (fixed, "mended fault", "mended faults"),
    ];
    let said = |&(count, one, more): &(usize, &str, &str)| {
        (count > 0).then(|| format!("{} {}", in_words(count), if count == 1 { one } else { more }))
    };
    let said: Vec<String> = counts.iter().filter_map(said).collect();
    (!said.is_empty()).then(|| format!("{}.", capital(&listed_in_words(&said))))
}

pub fn message(new: &[String], rest: Option<String>) -> Option<String> {
    let (first, others) = new.split_at(new.len().min(TOLD));
    let more = (!others.is_empty()).then(|| format!("And {} more.", in_words(others.len())));
    let said: Vec<String> = first.iter().cloned().chain(more).collect();
    if said.is_empty() { rest } else { Some(format!("New: {}", said.join(" "))) }
}

fn looked(at: LocalDateTime, now: LocalDateTime) -> String {
    let on = if (0..=1).contains(&now.date().days_since(at.date())) { "" } else { "on " };
    let day = day(at.date(), now.date());
    format!("Looked {on}{day} at {:02}:{:02}.", at.hour(), at.minute())
}

impl Had {
    fn ways(self) -> Vec<WayWords> {
        let way = |said: &str, run: Option<String>| WayWords { said: said.to_owned(), run };
        match self {
            Had::WithNix => vec![
                way("To get the newer one, update Pinax in your configuration and rebuild.", None),
                way(
                    "If you installed it with `nix profile`, run this in place of that. It upgrades everything you installed that way:",
                    Some(OF_A_PROFILE.to_owned()),
                ),
            ],
            Had::ByTheLine(line) => {
                vec![way("To get the newer one, run in a terminal the line you installed it with:", Some(line))]
            }
            Had::ByNeither => Vec::new(),
        }
    }
}

impl Newer {
    fn words(self, running: &str) -> NewerWords {
        let Newer { version, new, rest, page, had, update } = self;
        if let Some(update) = update {
            let update = Some(update.words((running, &version)));
            return NewerWords { version, new, rest, notes: page, by: None, update, ways: Vec::new(), guide: None };
        }
        let by = matches!(had, Had::WithNix).then(|| "Installed by Nix".to_owned());
        let ways = had.ways();
        let said = if ways.is_empty() {
            "How to get the newer one, and what to do after it, is in"
        } else {
            "If you connected your agents, the reminders or the app with `pinax setup`, there is more to do after the update. \
             Every step is in"
        };
        let guide = GuideWords { said: said.to_owned(), to: GUIDE.to_owned() };
        NewerWords { version, new, rest, notes: page, by, update: None, ways, guide: Some(guide) }
    }
}

impl From<Newest> for NewestWords {
    fn from(newest: Newest) -> NewestWords {
        NewestWords {
            looked: newest.looked.map(|at| looked(at, newest.now)),
            newer: newest.newer.map(|newer| newer.words(&newest.running)),
            daily: newest.daily,
            kept: newest.kept,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_tells_the_first_new_things_and_how_many_more_or_the_rest_when_nothing_is_new() {
        let new = ["A.", "B.", "C.", "D.", "E."].map(str::to_owned);
        let rest = || Some("Two mended faults.".to_owned());
        for (count, said) in
            [(0, "Two mended faults."), (1, "New: A."), (3, "New: A. B. C."), (4, "New: A. B. C. And one more.")]
        {
            assert_eq!(message(&new[..count], rest()).as_deref(), Some(said), "{count}");
        }
        assert_eq!(message(&new, rest()).as_deref(), Some("New: A. B. C. And two more."));
        assert_eq!(message(&[], None), None);
    }

    #[test]
    fn with_nix_both_ways_are_told_and_by_neither_the_guide_alone() {
        let told = |had| {
            let (version, page) = ("0.8.0".to_owned(), String::new());
            Newer { version, new: Vec::new(), rest: None, page, had, update: None }.words("0.7.0")
        };
        let with_nix = told(Had::WithNix);
        let runs: Vec<_> = with_nix.ways.iter().map(|way| way.run.as_deref()).collect();
        assert_eq!(runs, [None, Some(OF_A_PROFILE)]);
        assert!(with_nix.ways[0].said.contains("rebuild") && with_nix.by.is_some());
        let by_neither = told(Had::ByNeither);
        assert_eq!((by_neither.ways, by_neither.by), (Vec::new(), None));
        assert_eq!(by_neither.guide.map(|guide| guide.to).as_deref(), Some(GUIDE));
    }
}
