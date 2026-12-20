//! `pinax evidence [<person>] --list`, as text and as pinax.evidence/1: one computed view, the Meetings context's
//! listing, rendered twice (brain.py 10795–10838 `_evidence_lines_of`, `_evidence_body` and `_evidence_doc`; 6229–6233
//! `cmd_evidence`'s `--list`). A store the document cannot read has no subject, no page and no lines.

use pinax_kernel::relpath::RelPath;
use pinax_meetings::evidence::Listing;
use pinax_meetings::meet::title;
use pinax_pages::page::{Page, stem};
use schemars::JsonSchema;
use serde::Serialize;

use crate::contract::{Contract, SchemaName};
use crate::head::{Made, StoreHead};
use crate::links::PageRef;
use crate::meet::Sensitive;

/// The page `entry` as the contracts name it.
fn page_ref((path, page): &(RelPath, Page), sensitive: Sensitive<'_>) -> PageRef {
    PageRef {
        path: path.to_string(),
        stem: stem(path.as_str()).to_owned(),
        title: title(path, page).to_owned(),
        sensitive: sensitive(path),
    }
}

/// One evidence line as pinax.evidence/1 lists it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct LineJson {
    pub date: String,
    pub text: String,
    /// The page it points at, when its link names one.
    pub page: Option<PageRef>,
    /// The person it came from, when its link names one.
    pub from: Option<PageRef>,
}

/// pinax.evidence/1: one subject's evidence lines, newest first. Every key is always present; consumers ignore unknown
/// keys.
#[derive(Serialize, JsonSchema)]
pub struct EvidenceDoc {
    pub schema: SchemaName<EvidenceDoc>,
    pub date: String,
    pub generated_at: String,
    pub store: StoreHead,
    /// The person the evidence is about; null for you.
    pub subject: Option<PageRef>,
    /// The subject's evidence page, when there is one.
    pub page: Option<PageRef>,
    pub lines: Vec<LineJson>,
}

impl Contract for EvidenceDoc {
    const NAME: &'static str = "pinax.evidence";
    const MAJOR: u32 = 1;
}

/// `--list`: one subject's evidence, as text and as a document.
pub struct EvidenceList<'a> {
    pub listing: Listing<'a>,
}

impl EvidenceList<'_> {
    /// `<date>  <text>` per line, as stored (newest first), or `(no evidence)`.
    pub fn text(&self) -> String {
        if self.listing.lines.is_empty() {
            return "(no evidence)\n".to_owned();
        }
        self.listing.lines.iter().map(|l| format!("{}  {}\n", l.date, l.text)).collect()
    }

    /// The document, made as `made` says, of the store `store` says.
    pub fn document(view: Option<&Self>, made: Made, store: StoreHead, sensitive: Sensitive<'_>) -> EvidenceDoc {
        let listing = view.map(|v| &v.listing);
        EvidenceDoc {
            schema: SchemaName::default(),
            date: made.date,
            generated_at: made.generated_at,
            store,
            subject: listing.and_then(|l| l.subject).map(|s| page_ref(s, sensitive)),
            page: listing.and_then(|l| l.page).map(|p| page_ref(p, sensitive)),
            lines: listing
                .map(|l| {
                    l.lines
                        .iter()
                        .map(|line| LineJson {
                            date: line.date.to_string(),
                            text: line.text.clone(),
                            page: line.page.map(|p| page_ref(p, sensitive)),
                            from: line.from.map(|p| page_ref(p, sensitive)),
                        })
                        .collect()
                })
                .unwrap_or_default(),
        }
    }
}
