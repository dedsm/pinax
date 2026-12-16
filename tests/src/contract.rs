//! The contracts' published output: each `--json` document a test reads is held to its golden, byte for byte, under
//! `tests/fixtures/golden/` (brain's `tests/golden/`, renamed by the glossary's table).

use std::fs;

use crate::fixture;

/// The golden `name` (`tests/fixtures/golden/<name>.snap`): what follows its header, the second `---` line.
#[track_caller]
fn read_golden(name: &str) -> String {
    let path = fixture(&format!("golden/{name}.snap"));
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
    let mut parts = text.splitn(3, "---\n");
    let (Some(""), Some(_header), Some(body)) = (parts.next(), parts.next(), parts.next()) else {
        panic!("{} is no snapshot: a `---` header, then the output", path.display());
    };
    body.to_owned()
}

/// `actual` is the golden `name`, byte for byte (trailing newlines aside).
#[track_caller]
pub fn golden(name: &str, actual: &str) {
    let want = read_golden(name);
    assert_eq!(actual.trim_end_matches('\n'), want.trim_end_matches('\n'), "the golden {name} differs");
}
