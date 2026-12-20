//! JSON as brain prints it: Python's `json.dumps(value, indent=2)`, non-ASCII escaped.

use pinax_views::contract::{NonAscii, dumps as python_dumps};
use serde::Serialize;

pub fn dumps<T: Serialize + ?Sized>(value: &T) -> String {
    python_dumps(value, NonAscii::Escape)
}
