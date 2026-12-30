use std::path::Path;

fn main() {
    for embedded in ["changelog.d", "app"] {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(embedded);
        println!("cargo::rerun-if-changed={}", folder.display());
    }
}
