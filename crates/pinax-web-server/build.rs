use std::path::Path;

fn main() {
    let app = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/dist");
    println!("cargo::rerun-if-changed={}", app.display());
    if !app.join("index.html").is_file() {
        println!("cargo::error=the web app is not built: run cargo through `scripts/dev cargo`, which builds it");
    }
}
