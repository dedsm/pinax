//! Links: wikilinks and markdown links as pages write them, the verbatim spans that are never links, what the store's
//! links say (the link lint and a page's backlinks), the reference graph `parent` makes, and the generated regions
//! the CLI writes (brain.py 344–349, 1739–1945, 2211–2265, 2326–2373, 6697–6701, 6834–6858, 10621–10636).
//!
//! The domain is pure: it reads the store's files through the kernel's StoreFiles and is given the files git sees
//! (what the Pages context's PageUniverse lists), which its caller reads. The generated files and relocation arrive with the
//! commands that need them.

pub mod graph;
pub mod lint;
pub mod region;
pub mod verbatim;
pub mod wikilink;
