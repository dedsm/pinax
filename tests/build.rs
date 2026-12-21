// The black-box tests as one binary (spec.rs): each file under tests/tests a module of it, named by its file, listed
// from the folder so a new file is never left out.
use std::path::Path;

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    println!("cargo::rerun-if-changed={}", dir.display());
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .expect("tests/tests")
        .map(|e| e.expect("a test file").path())
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .collect();
    files.sort();
    let mods: String = files
        .iter()
        .map(|p| {
            let name = p.file_stem().and_then(|s| s.to_str()).expect("a test file's name");
            format!("#[path = {:?}]\nmod r#{name};\n", p.display().to_string())
        })
        .collect();
    let out = Path::new(&std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("files.rs");
    std::fs::write(out, mods).expect("the list of test files");
}
