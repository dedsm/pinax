#![cfg_attr(test, allow(clippy::too_many_lines))]

pub mod change;
pub mod discover;
pub mod done;
pub mod event;
pub mod fields;
pub mod frontmatter;
pub mod horizon;
pub mod milestone_edits;
pub mod milestones;
pub mod new;
pub mod normalize;
pub mod page;
pub mod plan;
pub mod ports;
pub mod query;
pub mod resolve;
pub mod rules;
pub mod schema;
pub mod set;
pub mod shapes;
pub mod slug;
pub mod statelint;
pub mod tag;
pub mod texts;
pub mod validate;

mod field_findings;
mod personal;
mod py;
