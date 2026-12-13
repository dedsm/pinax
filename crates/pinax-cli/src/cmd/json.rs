//! JSON as brain prints it: Python's `json.dumps(value, indent=2)`, which serde_json's pretty printer matches but
//! for one thing: Python escapes every character past ASCII (`ensure_ascii`), as `\uXXXX`, a pair of them past the
//! Basic Multilingual Plane. serde_json has no such switch, so this is its pretty formatter with the string writer
//! changed (D-003): every other byte is serde_json's.

use std::io::{self, Write};

use serde::Serialize;
use serde_json::ser::{Formatter, PrettyFormatter};

/// `value` as `json.dumps(value, indent=2)` writes it, with no newline after it.
pub fn dumps<T: Serialize + ?Sized>(value: &T) -> String {
    let mut out = Vec::new();
    let mut ser = serde_json::Serializer::with_formatter(&mut out, Ascii(PrettyFormatter::with_indent(b"  ")));
    // Serialising into memory a value whose keys are strings cannot fail.
    if let Err(e) = value.serialize(&mut ser) {
        unreachable!("JSON written to memory: {e}");
    }
    // The formatter writes ASCII alone.
    String::from_utf8(out).unwrap_or_else(|e| unreachable!("JSON is ASCII: {e}"))
}

/// The pretty formatter, its string fragments escaped to ASCII.
struct Ascii<'a>(PrettyFormatter<'a>);

impl Formatter for Ascii<'_> {
    fn write_string_fragment<W: ?Sized + Write>(&mut self, writer: &mut W, fragment: &str) -> io::Result<()> {
        let mut start = 0;
        for (i, c) in fragment.char_indices() {
            if c.is_ascii() {
                continue;
            }
            writer.write_all(&fragment.as_bytes()[start..i])?;
            let mut units = [0u16; 2];
            for unit in c.encode_utf16(&mut units) {
                write!(writer, "\\u{unit:04x}")?;
            }
            start = i + c.len_utf8();
        }
        writer.write_all(&fragment.as_bytes()[start..])
    }

    fn begin_array<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.begin_array(writer)
    }

    fn end_array<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.end_array(writer)
    }

    fn begin_array_value<W: ?Sized + Write>(&mut self, writer: &mut W, first: bool) -> io::Result<()> {
        self.0.begin_array_value(writer, first)
    }

    fn end_array_value<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.end_array_value(writer)
    }

    fn begin_object<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.begin_object(writer)
    }

    fn end_object<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.end_object(writer)
    }

    fn begin_object_key<W: ?Sized + Write>(&mut self, writer: &mut W, first: bool) -> io::Result<()> {
        self.0.begin_object_key(writer, first)
    }

    fn begin_object_value<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.begin_object_value(writer)
    }

    fn end_object_value<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.end_object_value(writer)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn it_is_pythons_indent_2_and_ascii() {
        let value = json!({"a": [1, "x"], "b": [], "c": {}, "d": "— é 𝄞 \"q\"\n", "e": null});
        assert_eq!(
            dumps(&value),
            "{\n  \"a\": [\n    1,\n    \"x\"\n  ],\n  \"b\": [],\n  \"c\": {},\n  \
             \"d\": \"\\u2014 \\u00e9 \\ud834\\udd1e \\\"q\\\"\\n\",\n  \"e\": null\n}"
        );
    }
}
