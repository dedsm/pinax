//! Pages: the page schema, the field registry, the frontmatter codec (byte for byte as brain v22 reads and writes
//! it), page discovery and resolution, page validation and its rules, and the writers that change pages, `normalize` first (brain.py 122–389,
//! 1436–1561, 1700–1721, 4662–4750).
//!
//! The domain is pure: it reads the store's files through the kernel's StoreFiles, learns which files git sees
//! through its own port (`ports::PageUniverse`), and returns what to write as a value (`normalize::WriteSet`), which
//! the caller applies.

pub mod discover;
pub mod fields;
pub mod frontmatter;
pub mod normalize;
pub mod page;
pub mod ports;
pub mod resolve;
pub mod rules;
pub mod schema;
pub mod validate;

mod field_findings;
mod personal;
mod py;
