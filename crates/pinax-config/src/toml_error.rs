//! Where a TOML syntax error is (brain.py `_toml_error_position`), from the span the `toml` crate's error carries.

/// A syntax error, placed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntaxError {
    /// From 1.
    pub line: usize,
    /// From 1, in characters.
    pub column: usize,
    /// What the parser said, on one line.
    pub message: String,
}

/// `err`, which parsing `text` gave, placed in `text`.
pub fn locate(text: &str, err: &toml::de::Error) -> SyntaxError {
    let (line, column) = place(text, err.span().map(|s| s.start));
    SyntaxError { line, column, message: one_line(err.message()) }
}

/// Brain's words for a date TOML reads that the calendar has no day for (year 0).
pub const NO_SUCH_DATE: &str = "Invalid date or datetime";

/// The first date in `text` the calendar has no day for, placed at its value.
pub fn no_such_date(text: &str) -> Option<SyntaxError> {
    let document = toml::de::DeTable::parse(text).ok()?;
    let offset = first_year_0(document.get_ref().values())?;
    let (line, column) = place(text, Some(offset));
    Some(SyntaxError { line, column, message: NO_SUCH_DATE.to_owned() })
}

fn first_year_0<'v, 'i: 'v>(values: impl Iterator<Item = &'v toml::Spanned<toml::de::DeValue<'i>>>) -> Option<usize> {
    values
        .filter_map(|value| match value.get_ref() {
            toml::de::DeValue::Datetime(d) if d.date.is_some_and(|d| d.year == 0) => Some(value.span().start),
            toml::de::DeValue::Array(items) => first_year_0(items.iter()),
            toml::de::DeValue::Table(table) => first_year_0(table.values()),
            _ => None,
        })
        .min()
}

// Past the last line with content, an error is placed at the end of that line. Unlike brain, one at the first column
// of that line is not moved: it is where it says it is.
fn place(text: &str, offset: Option<usize>) -> (usize, usize) {
    let lines: Vec<&str> = text.split('\n').collect();
    let last = lines.iter().rposition(|l| !l.trim().is_empty()).unwrap_or(0);
    let end = (last + 1, lines.get(last).map_or(0, |l| l.chars().count()) + 1);
    let Some(offset) = offset else { return end };
    let before = text.get(..floor_char_boundary(text, offset)).unwrap_or(text);
    let line = before.matches('\n').count() + 1;
    let column = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
    if line > last + 1 { end } else { (line, column) }
}

fn floor_char_boundary(text: &str, offset: usize) -> usize {
    let mut i = offset.min(text.len());
    while !text.is_char_boundary(i) {
        i -= 1;
    }
    i
}

fn one_line(message: &str) -> String {
    message.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_offset_is_a_line_and_a_column_in_characters() {
        assert_eq!(place("a = 1\nb = \n", Some(10)), (2, 5));
        assert_eq!(place("a = \"é\" b\n", Some(9)), (1, 9));
        assert_eq!(place("x\n", Some(0)), (1, 1));
    }

    #[test]
    fn past_the_last_line_with_content_is_its_end() {
        for text in ["oops = [\n", "oops = [", "oops = [\n\n\n", "oops = [\n  \n"] {
            assert_eq!(place(text, Some(text.len())), (1, 9), "{text:?}");
            assert_eq!(place(text, None), (1, 9), "{text:?}");
        }
        assert_eq!(place("", None), (1, 1));
    }

    #[test]
    fn a_message_is_one_line() {
        assert_eq!(one_line("invalid array\nexpected `]`\n"), "invalid array; expected `]`");
        assert_eq!(one_line("  duplicate key  "), "duplicate key");
    }
}
