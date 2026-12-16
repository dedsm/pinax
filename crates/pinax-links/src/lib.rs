//! Links: wikilinks and markdown links as pages write them, the verbatim spans that are never links, and what the
//! store's links say: the link lint and a page's backlinks (brain.py 1739–1945, 2211–2265, 10621–10636).
//!
//! The domain is pure: it reads the store's files through the kernel's StoreFiles and is given the files git sees
//! (what the Pages context's PageUniverse lists), which its caller reads. The reference graph, generated regions and relocation arrive with the
//! commands that need them.

pub mod lint;
pub mod verbatim;
pub mod wikilink;
