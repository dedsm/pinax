use pinax_kernel::{date::Date, relpath::RelPath};

/// A page, its path and its due date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub path: Option<RelPath>,
    pub due: Option<Date>,
}
