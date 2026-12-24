use pinax_views::contract::{NonAscii, dumps as dumps_as};
use serde::Serialize;

pub fn dumps<T: Serialize + ?Sized>(value: &T) -> String {
    dumps_as(value, NonAscii::Escape)
}
