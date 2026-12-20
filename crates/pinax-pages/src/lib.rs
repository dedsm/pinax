//! Pages: the schema, field registry, frontmatter codec, discovery, validation, lints and the page writers (brain.py
//! 122–389, 1436–1561, 1700–1721, 1946–2210, 2301–2324, 3771–4750, 6689–6843).

pub mod discover;
pub mod done;
pub mod event;
pub mod fields;
pub mod frontmatter;
pub mod horizon;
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
