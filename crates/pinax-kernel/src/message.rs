//! The commit message language (brain.py 12183–12293: `MECHANICAL_TRAILER`, `MESSAGE_BUCKETS`, the `MSG_*` formats,
//! `_commit_message`, `GENERATED_MESSAGES`, `is_generated_message`, `is_mechanical_message`): every message Pinax
//! writes, and the recognisers of the messages it and brain wrote.
//!
//! A generated message names no page: one `<bucket>: N file(s)` part per bucket, `; `-joined, then `, log` when the
//! commit adds a log entry (`log` alone when that is all it holds), or a mechanical subject (`pinax sync: …`,
//! `pinax rotate-log: …`). A mechanical commit carries the trailer `Pinax-Mechanical: true`, which the activity clock
//! passes over. Each form is written once, as a template; the text Pinax writes is the template filled, and the
//! recogniser is the template made a pattern (brain's `_fmt_regex`), so a changed form cannot fall out of the
//! recogniser. Brain's forms (`brain sync: …`, `brain rotate-log: …`, `Brain-Mechanical: true`) stay recognised:
//! history keeps them.

use std::fmt;
use std::sync::LazyLock;

use regex::Regex;

/// The trailer that marks a mechanical commit.
pub const MECHANICAL_TRAILER: &str = "Pinax-Mechanical: true";

/// Brain's trailer, still recognised.
const BRAIN_TRAILER: &str = "Brain-Mechanical: true";

/// The directories whose files count under their own name in a generated message, in the order the parts appear;
/// every other path counts under `STORE_BUCKET`.
pub const MESSAGE_BUCKETS: [&str; 9] =
    ["goals", "projects", "areas", "resources", "mocs", "archive", "raw", "log-archive", "modules"];

/// The part every path outside `MESSAGE_BUCKETS` counts under.
pub const STORE_BUCKET: &str = "store";

// The forms, each written once. `{prog}` is the program that wrote the message: pinax writes `pinax`, and brain's
// `brain` is recognised.
const MSG_PART: &str = "{bucket}: {n} file{s}";
const MSG_PART_SEP: &str = "; ";
const MSG_LOG_SUFFIX: &str = ", log";
const MSG_LOG_ONLY: &str = "log";
const MSG_STAMP: &str = "{prog} sync: stamp v{version}";
/// What every `sync` subject opens with: a commit whose subject opens so is mechanical, whatever follows (brain's
/// `MECHANICAL_SUBJECT`).
const MSG_SYNC: &str = "{prog} sync:";
const MSG_REFRESH: &str = "{prog} sync: mechanical refresh (v{old} → v{new})";
const MSG_ROTATE: &str = "{prog} rotate-log: {n} entries";

/// The program Pinax names in its own messages.
const PROGRAM: &str = "pinax";

/// The programs whose messages are recognised.
const PROGRAMS: &str = "pinax|brain";

/// A mechanical commit's subject (the glossary's "mechanical commit").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mechanical {
    /// `sync` stamped the store at `version`.
    SyncStamp { version: i64 },
    /// `sync` refreshed a store from `old` (unknown when it was unstamped) to `new`.
    SyncRefresh { old: Option<i64>, new: i64 },
    /// `rotate-log` moved `entries` entries out of log.md into the yearly archives.
    RotateLog { entries: usize },
}

impl fmt::Display for Mechanical {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Mechanical::SyncStamp { version } => {
                fill(MSG_STAMP, &[("prog", PROGRAM), ("version", &version.to_string())])
            }
            Mechanical::SyncRefresh { old, new } => {
                let old = old.map_or_else(|| "?".to_owned(), |v| v.to_string());
                fill(MSG_REFRESH, &[("prog", PROGRAM), ("old", &old), ("new", &new.to_string())])
            }
            Mechanical::RotateLog { entries } => fill(MSG_ROTATE, &[("prog", PROGRAM), ("n", &entries.to_string())]),
        };
        f.write_str(&text)
    }
}

/// `message` with the trailer that marks a mechanical commit.
pub fn mechanical(message: &str) -> String {
    format!("{message}\n\n{MECHANICAL_TRAILER}")
}

/// The keys of the mechanical trailers, Pinax's then brain's (`Pinax-Mechanical`, `Brain-Mechanical`): what a reader of
/// history asks git for.
pub fn mechanical_trailer_keys() -> [&'static str; 2] {
    [MECHANICAL_TRAILER, BRAIN_TRAILER].map(|t| t.split_once(':').map_or(t, |(key, _)| key))
}

/// Whether a commit whose subject is `subject` and whose mechanical trailers (`mechanical_trailer_keys`) hold the
/// values `trailers` is mechanical, which the activity clock passes over: a `sync` subject (Pinax's or brain's,
/// whatever follows), another mechanical subject, or a trailer whose value is exactly `true`, case aside.
pub fn is_mechanical_commit(subject: &str, trailers: &[String]) -> bool {
    SYNC.is_match(subject) || is_mechanical(subject) || trailers.iter().any(|v| v.trim().eq_ignore_ascii_case("true"))
}

/// Whether `message` carries a mechanical trailer, Pinax's or brain's, anywhere in it.
pub fn has_mechanical_trailer(message: &str) -> bool {
    message.contains(MECHANICAL_TRAILER) || message.contains(BRAIN_TRAILER)
}

/// The bucket a store path counts under in a generated message: its first directory when that is one of
/// `MESSAGE_BUCKETS`, else `STORE_BUCKET`.
fn bucket_of(path: &str) -> &'static str {
    let top = path.split_once('/').map(|(top, _)| top);
    top.and_then(|top| MESSAGE_BUCKETS.iter().find(|b| **b == top).copied()).unwrap_or(STORE_BUCKET)
}

/// The generated message for a commit of `paths` (store paths), `with_log` when it adds a log entry: one part per
/// bucket in the fixed order, then `, log`. The log itself is the caller's to set apart: it is the log part, never a
/// path here. None when there is nothing to describe (brain's `_commit_message` raising).
pub fn generated<'a>(paths: impl IntoIterator<Item = &'a str>, with_log: bool) -> Option<String> {
    let mut counts: Vec<(&str, usize)> = MESSAGE_BUCKETS.iter().chain([&STORE_BUCKET]).map(|b| (*b, 0)).collect();
    for path in paths {
        let bucket = bucket_of(path);
        if let Some((_, n)) = counts.iter_mut().find(|(b, _)| *b == bucket) {
            *n += 1;
        }
    }
    let parts: Vec<String> = counts
        .iter()
        .filter(|(_, n)| *n > 0)
        .map(|(bucket, n)| {
            let s = if *n == 1 { "" } else { "s" };
            fill(MSG_PART, &[("bucket", bucket), ("n", &n.to_string()), ("s", s)])
        })
        .collect();
    match (parts.is_empty(), with_log) {
        (true, false) => None,
        (true, true) => Some(MSG_LOG_ONLY.to_owned()),
        (false, false) => Some(parts.join(MSG_PART_SEP)),
        (false, true) => Some(format!("{}{MSG_LOG_SUFFIX}", parts.join(MSG_PART_SEP))),
    }
}

/// The mechanical subjects, as patterns: each a whole subject.
static MECHANICAL_FORMS: LazyLock<Vec<String>> = LazyLock::new(|| {
    let num = r"\d+";
    vec![
        pattern(MSG_STAMP, &[("prog", PROGRAMS), ("version", num)]),
        pattern(MSG_REFRESH, &[("prog", PROGRAMS), ("old", r"\d+|\?"), ("new", num)]),
        pattern(MSG_ROTATE, &[("prog", PROGRAMS), ("n", num)]),
    ]
});

/// Every message Pinax or brain writes, as one pattern over the whole text: a bucket form or a mechanical subject,
/// then the trailer (either program's) or not, then any newlines. Append-only: history keeps every older form.
static GENERATED: LazyLock<Regex> = LazyLock::new(|| {
    let part = pattern(
        MSG_PART,
        &[
            (
                "bucket",
                &MESSAGE_BUCKETS.iter().chain([&STORE_BUCKET]).map(|b| regex::escape(b)).collect::<Vec<_>>().join("|"),
            ),
            ("n", r"\d+"),
            ("s", "s?"),
        ],
    );
    let sep = regex::escape(MSG_PART_SEP);
    let bucket_form =
        format!("(?:{part}(?:{sep}{part})*(?:{})?|{})", regex::escape(MSG_LOG_SUFFIX), regex::escape(MSG_LOG_ONLY));
    let cores: Vec<String> = std::iter::once(bucket_form).chain(MECHANICAL_FORMS.iter().cloned()).collect();
    let trailer = format!("(?:\n\n(?:{}|{}))?\n*", regex::escape(MECHANICAL_TRAILER), regex::escape(BRAIN_TRAILER));
    Regex::new(&format!("^(?:{})(?:{trailer})$", cores.join("|"))).expect("the message grammar is a valid pattern")
});

/// A `sync` subject's opening, Pinax's or brain's.
static SYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!("^{}", pattern(MSG_SYNC, &[("prog", PROGRAMS)]))).expect("the sync opening is a valid pattern")
});

/// The mechanical subjects alone, as one pattern over the whole text, newlines after it allowed.
static MECHANICAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!("^(?:{})\n*$", MECHANICAL_FORMS.join("|"))).expect("the mechanical forms are a valid pattern")
});

/// Whether `text` is, whole, a message Pinax or brain writes: it names nothing of the store's content.
pub fn is_generated(text: &str) -> bool {
    GENERATED.is_match(text)
}

/// Whether `text`, its surrounding whitespace aside, is a mechanical subject (no trailer): what `pinax commit -m`
/// marks mechanical (brain's `is_mechanical_message`).
pub fn is_mechanical(text: &str) -> bool {
    MECHANICAL.is_match(text.trim())
}

/// `template` with each `{name}` replaced by its value.
fn fill(template: &str, fields: &[(&str, &str)]) -> String {
    let mut out = String::new();
    each_piece(template, |piece| match piece {
        Piece::Text(text) => out.push_str(text),
        Piece::Field(name) => out.push_str(field(fields, name)),
    });
    out
}

/// `template` as a pattern: its text escaped, each `{name}` replaced by the pattern given for it.
fn pattern(template: &str, fields: &[(&str, &str)]) -> String {
    let mut out = String::new();
    each_piece(template, |piece| match piece {
        Piece::Text(text) => out.push_str(&regex::escape(text)),
        Piece::Field(name) => out.push_str(&format!("(?:{})", field(fields, name))),
    });
    out
}

/// A piece of a template: text as it is, or a field's name.
enum Piece<'a> {
    Text(&'a str),
    Field(&'a str),
}

/// Calls `each` on the pieces of `template` in order. The templates are this module's constants, each `{` closed.
fn each_piece<'a>(template: &'a str, mut each: impl FnMut(Piece<'a>)) {
    let mut rest = template;
    while let Some((before, after)) = rest.split_once('{') {
        let (name, tail) = after.split_once('}').unwrap_or((after, ""));
        each(Piece::Text(before));
        each(Piece::Field(name));
        rest = tail;
    }
    each(Piece::Text(rest));
}

/// The value given for the field `name`; a field without one is empty.
fn field<'a>(fields: &[(&str, &'a str)], name: &str) -> &'a str {
    fields.iter().find(|(n, _)| *n == name).map_or("", |(_, v)| v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mechanical_commit_by_its_subject_or_its_trailer() {
        assert_eq!(mechanical_trailer_keys(), ["Pinax-Mechanical", "Brain-Mechanical"]);
        let none: &[String] = &[];
        for subject in
            ["pinax sync: anything", "brain sync: mechanical refresh (v19 → v20)", "pinax rotate-log: 3 entries"]
        {
            assert!(is_mechanical_commit(subject, none), "{subject}");
        }
        assert!(!is_mechanical_commit("projects: 1 file", none));
        assert!(!is_mechanical_commit("note: pinax sync: x", none), "a sync subject opens the subject");
        assert!(is_mechanical_commit("projects: 1 file", &[" TRUE ".to_owned()]));
        assert!(!is_mechanical_commit("projects: 1 file", &["yes".to_owned(), String::new()]));
    }

    const TRAILER: &str = "\n\nPinax-Mechanical: true";
    const BRAIN: &str = "\n\nBrain-Mechanical: true";

    #[test]
    fn the_mechanical_subjects() {
        assert_eq!(Mechanical::RotateLog { entries: 150 }.to_string(), "pinax rotate-log: 150 entries");
        assert_eq!(Mechanical::RotateLog { entries: 1 }.to_string(), "pinax rotate-log: 1 entries");
        assert_eq!(Mechanical::SyncStamp { version: 23 }.to_string(), "pinax sync: stamp v23");
        assert_eq!(
            Mechanical::SyncRefresh { old: Some(22), new: 23 }.to_string(),
            "pinax sync: mechanical refresh (v22 → v23)"
        );
        assert_eq!(
            Mechanical::SyncRefresh { old: None, new: 23 }.to_string(),
            "pinax sync: mechanical refresh (v? → v23)"
        );
        assert_eq!(mechanical("pinax sync: stamp v23"), format!("pinax sync: stamp v23{TRAILER}"));
    }

    #[test]
    fn the_message_for_each_set_of_paths() {
        let cases: &[(&[&str], bool, &str)] = &[
            (&["projects/p1.md"], false, "projects: 1 file"),
            (&["projects/p1.md", "projects/p2.md"], false, "projects: 2 files"),
            (
                &["projects/p1.md", "goals/g1.md", "resources/r1.md", "resources/r2.md"],
                false,
                "goals: 1 file; projects: 1 file; resources: 2 files",
            ),
            (&["resources/a.md", "resources/b.md"], true, "resources: 2 files, log"),
            (&[], true, "log"),
            (&["modules/a.toml", "modules/b.toml"], false, "modules: 2 files"),
            (&["modules/a.toml", "resources/x.md"], true, "resources: 1 file; modules: 1 file, log"),
            (&["modules/a.toml", "AGENTS.md"], false, "modules: 1 file; store: 1 file"),
            (&[".pinax-version"], false, "store: 1 file"),
            (&["AGENTS.md", ".agents/rules/x.md"], false, "store: 2 files"),
            (&["projects/pat-doe-review.md", "areas/sam-roe.md"], true, "projects: 1 file; areas: 1 file, log"),
        ];
        for (paths, log, want) in cases {
            let got = generated(paths.iter().copied(), *log);
            assert_eq!(got.as_deref(), Some(*want), "{paths:?}");
            assert!(is_generated(want), "{want}");
        }
        assert_eq!(generated([], false), None, "nothing to describe");
    }

    #[test]
    fn every_form_written_is_recognised_with_either_trailer() {
        for bucket in MESSAGE_BUCKETS {
            let one = format!("{bucket}/x.md");
            let two = format!("{bucket}/y.md");
            for text in [generated([one.as_str()], false), generated([one.as_str(), two.as_str()], true)] {
                let text = text.expect("a message");
                assert!(is_generated(&text), "{text}");
            }
        }
        for text in ["goals: 1 file; projects: 3 files; mocs: 12 files, log", "modules: 4 files"] {
            assert!(is_generated(text), "{text}");
        }
        let forms = [
            Mechanical::SyncStamp { version: 20 }.to_string(),
            Mechanical::SyncRefresh { old: Some(19), new: 20 }.to_string(),
            Mechanical::SyncRefresh { old: None, new: 20 }.to_string(),
            Mechanical::RotateLog { entries: 150 }.to_string(),
            "brain sync: stamp v20".to_owned(),
            "brain sync: mechanical refresh (v19 → v20)".to_owned(),
            "brain sync: mechanical refresh (v? → v20)".to_owned(),
            "brain rotate-log: 150 entries".to_owned(),
        ];
        for form in forms {
            for variant in
                [form.clone(), format!("{form}{TRAILER}"), format!("{form}{BRAIN}"), format!("{form}{TRAILER}\n")]
            {
                assert!(is_generated(&variant), "{variant:?}");
            }
            assert!(is_mechanical(&form) && is_mechanical(&format!("  {form}\n\n")), "{form}");
            assert!(!is_mechanical(&format!("{form}{TRAILER}")), "a trailer is no subject: {form}");
        }
    }

    #[test]
    fn free_text_and_the_removed_forms_never_match() {
        for text in [
            "meeting with pat-doe",
            "projects: 1 file about pat-doe",
            "pat-doe: 1 file",
            "projects: x files",
            "projects: 1 file, logs",
            "brain sync: stamp v20 for pat-doe",
            "projects: 1 file\n\nsome notes",
            "projects: 1 file\n\nBrain-Mechanical: true\nextra",
            "brain sync: stamp v",
            "",
            "log, log",
            "drop p1",
            "brain sync: reindex after rebase",
            "brain sync: reindex after rebase\n\nBrain-Mechanical: true",
            "brain transfer: content of a v19 store (41 pages, 13 raw files, 2 renamed to neutral IDs)",
            "other sync: stamp v20",
        ] {
            assert!(!is_generated(text), "{text:?}");
        }
        assert!(!is_mechanical("projects: 1 file"));
    }

    #[test]
    fn a_trailer_is_found_in_either_form() {
        assert!(has_mechanical_trailer(&mechanical("x")));
        assert!(has_mechanical_trailer("x\n\nBrain-Mechanical: true"));
        assert!(!has_mechanical_trailer("pinax rotate-log: 3 entries"));
    }
}
