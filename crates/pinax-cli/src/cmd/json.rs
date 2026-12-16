//! JSON as brain prints it: Python's `json.dumps(value, indent=2)`, non-ASCII escaped (its default). The formatter is
//! the Views context's, the one Pinax has (`pinax_views::contract::dumps`).

use pinax_views::contract::{NonAscii, dumps as python_dumps};
use serde::Serialize;

/// `value` as `json.dumps(value, indent=2)` writes it, with no newline after it.
pub fn dumps<T: Serialize + ?Sized>(value: &T) -> String {
    python_dumps(value, NonAscii::Escape)
}
