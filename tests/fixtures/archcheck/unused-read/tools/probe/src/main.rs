fn main() {
    let ok = std::process::Command::new("true").status().is_ok_and(|s| s.success());
    println!("{ok}");
}
