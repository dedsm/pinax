use pinax_views::contract::{NonAscii, dumps, schemas};

fn main() {
    println!("{}", dumps(&schemas(), NonAscii::Escape));
}
