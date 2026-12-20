//! Meetings and reviews: the pages about people and what keeps their names out of the store's paths (brain.py
//! 5213–5814, 4785–5048, 6043–6133, 3732–3770 and 8298–8332). A series (a recurring 1:1 or group meeting), each
//! meeting page under one, and a perf-review or evidence page whose `subject` is a person are *sensitive*: git never
//! hides a path, so each is named by a neutral id from its first commit on (`neutral`, `sensitive`). `new --series`
//! names a series so (`series`), `mv` never gives a sensitive page a readable stem and `mv --neutral` gives a readable
//! one its id (`relocate`), and N1 and N2 (`check` and the gate) refuse a sensitive page away from its neutral path,
//! or committed together with a person it names (`rules`). Whether any of it runs is `sensitive::switched_on`.
//!
//! Where a series stands (`state`: its meetings, last and next, overdue, the topics still open, read off its meeting
//! pages' Topics, `topics`) is computed, never stored, and shown by `pinax meet` (`meet`), by `mocs/meetings.md`
//! (`generated`, reindex's provider point) and by the day's and health's meeting items and `meetings` token (`items`,
//! Attention's ports).
//!
//! An evidence page collects dated lines about you or a person (`evidence`): `pinax evidence` prepends one, `--list`
//! reads them, and `check` and the gate keep them: their form, one page per subject, and in the gate prepend-only,
//! judged from HEAD (`successors`, `rules`).
//!
//! A performance review (`perf`) gathers its subject's evidence and milestones for its window and keeps them in a
//! generated region of its page; a declared review cycle (`cycles`) says when the next one is due, and the day and
//! health say when its page is missing (`prepare`).
//!
//! The domain is pure: it reads the store's files through the kernel's StoreFiles and is given the files git sees and
//! the clock's reading; what to write comes back as a value.

pub mod cycles;
pub mod evidence;
pub mod generated;
pub mod items;
pub mod meet;
pub mod neutral;
pub mod perf;
pub mod prepare;
pub mod relocate;
pub mod rules;
pub mod sensitive;
pub mod series;
pub mod state;
pub mod successors;
pub mod topics;
