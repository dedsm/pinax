use std::path::Path;

fn main() {
    let notes = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../changelog.d");
    println!("cargo::rerun-if-changed={}", notes.display());
}
