use pinax_views::contract::schema_with_every_key;
use pinax_web::screen::Answers;

fn main() {
    println!("{:#}", schema_with_every_key::<Answers<'_>>());
}
