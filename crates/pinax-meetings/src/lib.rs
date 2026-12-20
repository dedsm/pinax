//! Meetings and reviews: the pages about people and what keeps their names out of the store's paths (brain.py
//! 5213–5331, 4785–5048 and 6043–6133). A series (a recurring 1:1 or group meeting), each meeting page under one, and
//! a perf-review or evidence page whose `subject` is a person are *sensitive*: git never hides a path, so each is named
//! by a neutral id from its first commit on (`neutral`, `sensitive`). `new --series` names a series so (`series`),
//! `mv` never gives a sensitive page a readable stem and `mv --neutral` gives a readable one its id (`relocate`), and
//! N1 and N2 (`check` and the gate) refuse a sensitive page away from its neutral path, or committed together with a
//! person it names (`rules`). Whether any of it runs is `sensitive::switched_on`.
//!
//! The domain is pure: it reads the store's files through the kernel's StoreFiles and is given the files git sees and
//! the clock's reading; what to write comes back as a value.

pub mod neutral;
pub mod relocate;
pub mod rules;
pub mod sensitive;
pub mod series;
