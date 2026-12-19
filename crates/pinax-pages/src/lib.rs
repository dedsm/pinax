//! Pages: the page schema, the field registry, the frontmatter codec (byte for byte as brain v22 reads and writes
//! it), page discovery and resolution, page validation and its rules, the state lint, milestones and horizon nesting,
//! the writers that change pages (`normalize`, `new`, `set`, `unset`, `done`, `tag`) and their body skeletons, and
//! `q`'s filters and page JSON (brain.py 122–389, 1436–1561, 1700–1721, 1946–2210, 2301–2324, 3771–4750, 6689–6843).
//!
//! The domain is pure: it reads the store's files through the kernel's StoreFiles, learns which files git sees
//! through its own port (`ports::PageUniverse`), and returns what to write as a value (`plan::WriteSet`, in a writer's
//! `plan::Plan`), which the caller applies.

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
