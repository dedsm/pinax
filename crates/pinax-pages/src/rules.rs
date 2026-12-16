//! The rules the Pages context owns, each declared once: what a finding of page validation, of the references
//! between pages and of PERSONAL.md says it broke. A rule that a pending store migration is about (a `kind` the
//! schema no longer has, `progress` on a tracker-linked page) is declared so (brain's deferred marks, brain.py
//! 3204–3210), and the check makes its errors warnings until the store is synced.

use pinax_kernel::finding::Rule;

/// A page of a required bucket without frontmatter.
pub const MISSING_FRONTMATTER: Rule = Rule::new("pages.missing-frontmatter");
/// A field of the registry on a page whose shape or kind it does not belong to.
pub const FIELD_SHAPE: Rule = Rule::new("pages.field-shape");
/// A field of the registry whose value its type refuses.
pub const FIELD_VALUE: Rule = Rule::new("pages.field-value");
/// A series without `with`, a perf-review without `due`.
pub const SHAPE_INCOMPLETE: Rule = Rule::new("pages.shape-incomplete");
/// A key that looks like a field of the registry.
pub const NEAR_MISS: Rule = Rule::new("pages.near-miss");
/// A key neither the registry nor the store declares.
pub const UNKNOWN_KEY: Rule = Rule::new("pages.unknown-key");
/// A frontmatter line nothing could read.
pub const UNREADABLE_LINE: Rule = Rule::new("pages.unreadable-line");
/// A required field missing.
pub const REQUIRED_FIELD: Rule = Rule::new("pages.required-field");
/// A kind the schema does not have.
pub const KIND: Rule = Rule::migrating("pages.kind");
/// A status or attention the schema does not have.
pub const STATE_VALUE: Rule = Rule::new("pages.state-value");
/// A date field that is not a date.
pub const DATE: Rule = Rule::new("pages.date");
/// A list field that is not a list.
pub const LIST: Rule = Rule::new("pages.list");
/// `progress` on a page whose `links` name a tracker.
pub const TRACKED_PROGRESS: Rule = Rule::migrating("pages.tracked-progress");
/// A page missing what its status implies: a timeline's dates, a live goal's `due` and `parent`.
pub const STATUS_IMPLIES: Rule = Rule::new("pages.status-implies");
/// A digest not pinned to its raw file.
pub const DIGEST_PIN: Rule = Rule::new("pages.digest-pin");
/// A raw file changed since its digest was made.
pub const DIGEST_DRIFT: Rule = Rule::new("pages.digest-drift");
/// A digest or an event with no `parent`, so nothing reaches it.
pub const UNREACHED: Rule = Rule::new("pages.unreached");
/// A summary grown into a changelog.
pub const SUMMARY_LENGTH: Rule = Rule::new("pages.summary-length");
/// `updated` before `created`.
pub const DATE_ORDER: Rule = Rule::new("pages.date-order");
/// `with` or `subject` naming a page that is not a person.
pub const REFERS_TO: Rule = Rule::new("pages.refers-to");
/// PERSONAL.md missing, unreadable, too large, or holding frontmatter.
pub const PERSONAL: Rule = Rule::new("pages.personal");
/// A page's body restating a tracker's standings (a pending migration is about it: brain's v14 state lint).
pub const STATE_READING: Rule = Rule::migrating("pages.state-reading");
/// A milestone line that starts like a date but is not a dated milestone.
pub const MILESTONE_FORM: Rule = Rule::new("pages.milestone-form");
/// A goal under a parent goal that does not reach further than it.
pub const HORIZON_NESTING: Rule = Rule::new("pages.horizon-nesting");
