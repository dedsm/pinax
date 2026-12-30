pub fn code_of(line: &str) -> Option<&str> {
    let (_, code) = line.trim_end().rsplit_once(" ^m")?;
    let is_of_a_code = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    (code.len() == 4 && code.chars().all(is_of_a_code)).then(|| &line.trim_end()[line.trim_end().len() - 6..])
}

pub fn codes_in(text: &str) -> Vec<String> {
    text.lines().filter_map(code_of).map(str::to_owned).collect()
}

pub fn without_codes(text: &str) -> String {
    let bare = |line: &str| match code_of(line) {
        Some(code) => line.trim_end().trim_end_matches(code).trim_end().to_owned(),
        None => line.to_owned(),
    };
    text.split('\n').map(bare).collect::<Vec<_>>().join("\n")
}

#[track_caller]
pub fn code_on(text: &str, words: &str) -> String {
    let line = text.lines().find(|line| line.contains(words)).unwrap_or_else(|| panic!("no {words:?} in:\n{text}"));
    code_of(line).unwrap_or_else(|| panic!("no code at the end of {line:?}")).to_owned()
}
