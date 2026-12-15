//! The planted command line: the store named on it, or by the environment.

pub fn store() -> String {
    std::env::args().nth(1).or_else(|| std::env::var("PINAX_DIR").ok()).unwrap_or_default()
}
