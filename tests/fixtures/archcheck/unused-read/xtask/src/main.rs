fn main() {
    let manifest = std::fs::read_to_string("Cargo.toml").unwrap_or_default();
    println!("{}", manifest.len());
}
