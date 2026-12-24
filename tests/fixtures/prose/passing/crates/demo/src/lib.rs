pub const NOTE: &str = "ST12 AC3 P41 David";
pub const URL: &str = "https://example.com/ST99";
pub const LINE: &str = "a // comment to no compiler";
pub const RAW: &str = r#"/* nor "this" */ // nor this"#;
pub const LIFETIMES: fn(&'static str) -> char = |_| '/';

// D-031
pub fn demo() {}
