//! Attention: what the day, health and review briefings say (brain.py 7927–8003, 8155–8297, 8360–8484, 8514–8526,
//! 8617–8921): the one pass over the pages, their milestones, the activity clock and the task read that gives the
//! dated items and their due states, quiet work against its resolved threshold, stalled and orphaned goals, the limit
//! groups and the balance, the ranked pick, the sections and the tokens (`briefing`).
//!
//! The domain is pure: the caller reads the store (the pages, the configuration, the clock's dates, the tasks, the
//! crypt state, whether git runs) and hands the values in; the rules are functions over them: the token table
//! (`token`), an item and its flags (`item`), the limit groups (`limits`), the pick's ranking and places (`pick`), the
//! store tokens from the store's upkeep (`hygiene`), what `health` prints and its exit status (`health`), the review's view and its weekly cut (`review`), and the notification schedule and its repeat
//! policy (`notify`) over the notify ledger, its one port (`ports`).

pub mod briefing;
pub mod health;
pub mod hygiene;
pub mod item;
pub mod limits;
pub mod notify;
pub mod pick;
pub mod ports;
pub mod review;
pub mod token;
