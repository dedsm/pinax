//! `pinax-schemas`: every contract's JSON schema, derived from its type (D-001 §11), keyed by contract id.

use pinax_views::contract::{NonAscii, dumps, schemas};

fn main() {
    println!("{}", dumps(&schemas(), NonAscii::Escape));
}
