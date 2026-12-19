//! Links: wikilinks and markdown links as pages write them, the verbatim spans that are never links, what the store's
//! links say (the link lint and a page's backlinks), the reference graph `parent` makes and the field inheritance it
//! carries (`inherit`), the generated regions the CLI writes, a page's texts as the lints of what the author wrote
//! read them (`blanking`), and the generated files reindex rewrites: index.md, the directories' column, and the
//! provider point other contexts add theirs through (brain.py 344–349, 1635–1660, 1739–1945, 2211–2265, 2326–2444,
//! 3455–3731, 6697–6701, 6834–6858, 10621–10636).
//!
//! The domain is pure: it reads the store's files through the kernel's StoreFiles and is given the files git sees
//! (what the Pages context's PageUniverse lists), which its caller reads; what reindex would write comes back as a
//! value. Relocation (`mv`) is computed the same way, with the RelocationHook other contexts add their part through.

pub mod blanking;
pub mod directory;
pub mod generated;
pub mod graph;
pub mod hooks;
pub mod index;
pub mod inherit;
pub mod lint;
pub mod region;
pub mod relocate;
pub mod verbatim;
pub mod wikilink;
