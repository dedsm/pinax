//! `pinax-schemas`: every contract's JSON schema, derived from its type (D-001 §11), as one JSON object keyed by the
//! contract's id (`pinax.links/1`). `scripts/dev` writes it where the tests read it (PINAX_SCHEMAS); the schemas are
//! printed, never committed.

use pinax_views::contract::{NonAscii, dumps, schemas};

fn main() {
    println!("{}", dumps(&schemas(), NonAscii::Escape));
}
