//! The contracts: versioned JSON documents other programs read (`pinax.<view>/<major>`, brain.py 130–142's
//! `CONTRACTS`, renamed), each a Rust type whose JSON schema is derived from it, never kept by hand (D-001 §11); and
//! JSON as brain prints it, byte for byte.
//!
//! Every contract is listed once, in `schemas`: its type names its contract and major (`Contract`), its `schema` key
//! is written from them (`SchemaName`), and its schema is generated from the type. The `pinax-schemas` binary prints
//! them; the tests validate every document against them.
//!
//! brain prints JSON with Python's `json.dumps(value, indent=2)`, which escapes every character past ASCII unless a
//! call site says `ensure_ascii=False` (notes §1.12: the writers' output keeps it). serde_json's pretty printer gives
//! the same bytes but for that escaping, and has no switch for it, so `dumps` is its formatter with the string writer
//! changed (D-003): one `serde_json::ser::Formatter`, never a hand-written JSON writer.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::marker::PhantomData;

use schemars::generate::SchemaSettings;
use schemars::transform::RecursiveTransform;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Serialize, Serializer};
use serde_json::Value;
use serde_json::ser::{Formatter, PrettyFormatter};

use crate::day::DayDoc;
use crate::evidence::EvidenceDoc;
use crate::health::HealthDoc;
use crate::links::LinksDoc;
use crate::meet::{MeetingsDoc, PrepDoc, SeriesDoc};
use crate::perf::{PerfDoc, ReviewsDoc};

/// A contract: a document type, its published name and its major version.
pub trait Contract: Serialize + JsonSchema {
    /// `pinax.<view>`.
    const NAME: &'static str;
    /// Its major version: a change a consumer cannot ignore bumps it.
    const MAJOR: u32;

    /// `pinax.<view>/<major>`: the value of the document's `schema` key.
    fn id() -> String {
        format!("{}/{}", Self::NAME, Self::MAJOR)
    }
}

/// The `schema` key of contract `C`'s document: written, and described in its schema, as `C::id()`.
pub struct SchemaName<C>(PhantomData<C>);

impl<C> Default for SchemaName<C> {
    fn default() -> Self {
        SchemaName(PhantomData)
    }
}

impl<C: Contract> Serialize for SchemaName<C> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&C::id())
    }
}

impl<C: Contract> JsonSchema for SchemaName<C> {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        Cow::Owned(format!("SchemaName_{}", C::id()))
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({"type": "string", "enum": [C::id()]})
    }
}

/// Every key of a contract's object is always present, `null` when it has no value (brain's schemas: "Every key is
/// always present"); schemars leaves an `Option` field out of `required`, so each object's properties are all made
/// required.
fn every_key_required(schema: &mut Schema) {
    let Some(object) = schema.as_object_mut() else { return };
    let Some(Value::Object(properties)) = object.get("properties") else { return };
    let keys: Vec<Value> = properties.keys().cloned().map(Value::String).collect();
    // `required` is a set: what it lacks is added after what it holds.
    let mut required = match object.remove("required") {
        Some(Value::Array(required)) => required,
        _ => Vec::new(),
    };
    for key in keys {
        if !required.contains(&key) {
            required.push(key);
        }
    }
    object.insert("required".to_owned(), Value::Array(required));
}

/// Contract `C`'s schema, titled with its id.
fn schema_of<C: Contract>() -> Value {
    let settings = SchemaSettings::draft2020_12().with_transform(RecursiveTransform(every_key_required));
    let mut schema = settings.into_generator().into_root_schema_for::<C>();
    schema.insert("title".to_owned(), Value::String(C::id()));
    schema.to_value()
}

/// Every contract's schema, by its id (`pinax.links/1`): the one list of the contracts.
pub fn schemas() -> BTreeMap<String, Value> {
    BTreeMap::from([
        (DayDoc::id(), schema_of::<DayDoc>()),
        (EvidenceDoc::id(), schema_of::<EvidenceDoc>()),
        (HealthDoc::id(), schema_of::<HealthDoc>()),
        (LinksDoc::id(), schema_of::<LinksDoc>()),
        (MeetingsDoc::id(), schema_of::<MeetingsDoc>()),
        (PerfDoc::id(), schema_of::<PerfDoc>()),
        (PrepDoc::id(), schema_of::<PrepDoc>()),
        (ReviewsDoc::id(), schema_of::<ReviewsDoc>()),
        (SeriesDoc::id(), schema_of::<SeriesDoc>()),
    ])
}

/// What becomes of the characters past ASCII in strings: Python's `ensure_ascii`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NonAscii {
    /// `\uXXXX`, a surrogate pair past the Basic Multilingual Plane: `json.dumps`'s default.
    Escape,
    /// As they are: `ensure_ascii=False`.
    Keep,
}

/// `value` as Python's `json.dumps(value, indent=2)` writes it (`ensure_ascii` as `non_ascii` says), with no newline
/// after it.
pub fn dumps<T: Serialize + ?Sized>(value: &T, non_ascii: NonAscii) -> String {
    let mut out = Vec::new();
    let formatter = Python { pretty: PrettyFormatter::with_indent(b"  "), non_ascii };
    let mut ser = serde_json::Serializer::with_formatter(&mut out, formatter);
    // Serialising into memory a value whose keys are strings cannot fail.
    if let Err(e) = value.serialize(&mut ser) {
        unreachable!("JSON written to memory: {e}");
    }
    // The formatter writes UTF-8: serde_json's own bytes, and the strings it was given.
    String::from_utf8(out).unwrap_or_else(|e| unreachable!("JSON is UTF-8: {e}"))
}

/// serde_json's pretty formatter, its string fragments escaped to ASCII when `non_ascii` says so.
struct Python<'a> {
    pretty: PrettyFormatter<'a>,
    non_ascii: NonAscii,
}

impl Formatter for Python<'_> {
    fn write_string_fragment<W: ?Sized + Write>(&mut self, writer: &mut W, fragment: &str) -> io::Result<()> {
        if self.non_ascii == NonAscii::Keep {
            return writer.write_all(fragment.as_bytes());
        }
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
        self.pretty.begin_array(writer)
    }

    fn end_array<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.pretty.end_array(writer)
    }

    fn begin_array_value<W: ?Sized + Write>(&mut self, writer: &mut W, first: bool) -> io::Result<()> {
        self.pretty.begin_array_value(writer, first)
    }

    fn end_array_value<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.pretty.end_array_value(writer)
    }

    fn begin_object<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.pretty.begin_object(writer)
    }

    fn end_object<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.pretty.end_object(writer)
    }

    fn begin_object_key<W: ?Sized + Write>(&mut self, writer: &mut W, first: bool) -> io::Result<()> {
        self.pretty.begin_object_key(writer, first)
    }

    fn begin_object_value<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.pretty.begin_object_value(writer)
    }

    fn end_object_value<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.pretty.end_object_value(writer)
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
            dumps(&value, NonAscii::Escape),
            "{\n  \"a\": [\n    1,\n    \"x\"\n  ],\n  \"b\": [],\n  \"c\": {},\n  \
             \"d\": \"\\u2014 \\u00e9 \\ud834\\udd1e \\\"q\\\"\\n\",\n  \"e\": null\n}"
        );
    }

    #[test]
    fn kept_non_ascii_is_written_as_it_is() {
        assert_eq!(dumps(&json!(["— é\n"]), NonAscii::Keep), "[\n  \"— é\\n\"\n]");
    }

    #[test]
    fn every_contract_is_listed_with_a_schema_titled_by_its_id() {
        let all = schemas();
        assert_eq!(
            all.keys().collect::<Vec<_>>(),
            [
                "pinax.day/1",
                "pinax.evidence/1",
                "pinax.health/1",
                "pinax.links/1",
                "pinax.meetings/1",
                "pinax.perf/1",
                "pinax.prep/1",
                "pinax.reviews/1",
                "pinax.series/1"
            ]
        );
        for (id, schema) in &all {
            assert_eq!(schema["title"], *id);
            assert_eq!(schema["properties"]["schema"], json!({"type": "string", "enum": [id]}));
        }
        let links = &all["pinax.links/1"];
        let required = |schema: &Value| {
            let mut keys: Vec<String> = schema["required"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect();
            keys.sort();
            keys
        };
        assert_eq!(required(links), ["date", "from", "generated_at", "schema", "store", "to"]);
        let head = required(&links["$defs"]["StoreHead"]);
        assert_eq!(head, ["cli_version", "interrupted", "path", "remedy", "state", "version"]);
    }
}
