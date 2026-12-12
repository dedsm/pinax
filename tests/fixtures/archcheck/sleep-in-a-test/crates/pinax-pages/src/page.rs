use pinax_kernel::date::Date;

/// A page and its due date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub due: Option<Date>,
}
