use std::fmt;
use std::sync::LazyLock;

use regex::Regex;

use crate::store::LOG_ARCHIVE_DIR;

pub const MECHANICAL_TRAILER: &str = "Pinax-Mechanical: true";

// D-098
pub const TASKS_MOVED_TRAILER: &str = "Pinax-Tasks-Moved";

const BRAIN_TRAILER: &str = "Brain-Mechanical: true";

pub const MESSAGE_BUCKETS: [&str; 8] =
    ["goals", "projects", "areas", "resources", "mocs", "archive", "raw", LOG_ARCHIVE_DIR];

const OLD_BUCKETS: [&str; 1] = ["modules"];

pub const STORE_BUCKET: &str = "store";

const TASKS_BUCKET: &str = "tasks";

const REPORTS_BUCKET: &str = "reports";

const MSG_PART: &str = "{bucket}: {n} file{s}";
const MSG_PART_SEP: &str = "; ";
const MSG_LOG_SUFFIX: &str = ", log";
const MSG_LOG_ONLY: &str = "log";
const MSG_STAMP: &str = "{prog} sync: stamp v{version}";
const MSG_SYNC: &str = "{prog} sync:";
const MSG_REFRESH: &str = "{prog} sync: mechanical refresh (v{old} → v{new})";
const MSG_PERSON_TAG: &str = "{prog} sync: the person pages' task tag (v{old} → v{new})";
const MSG_ROTATE: &str = "{prog} rotate-log: {n} entries";
const MSG_ADOPT: &str = "{prog} sync: adopt brain v{old} (v{old} → v{new})";

const PROGRAM: &str = "pinax";

const PROGRAMS: &str = "pinax|brain";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mechanical {
    SyncRefresh { old: Option<i64>, new: i64 },
    RotateLog { entries: usize },
}

impl fmt::Display for Mechanical {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Mechanical::SyncRefresh { old, new } => {
                let old = old.map_or_else(|| "?".to_owned(), |v| v.to_string());
                fill(MSG_REFRESH, &[("prog", PROGRAM), ("old", &old), ("new", &new.to_string())])
            }
            Mechanical::RotateLog { entries } => fill(MSG_ROTATE, &[("prog", PROGRAM), ("n", &entries.to_string())]),
        };
        f.write_str(&text)
    }
}

pub fn mechanical(message: &str) -> String {
    format!("{message}\n\n{MECHANICAL_TRAILER}")
}

pub fn with_tasks_moved(message: &str, tips: &[String]) -> String {
    if tips.is_empty() { message.to_owned() } else { format!("{message}\n{TASKS_MOVED_TRAILER}: {}", tips.join(" ")) }
}

pub fn tasks_moved(value: &str) -> impl Iterator<Item = &str> {
    value.split_whitespace()
}

pub fn mechanical_trailer_keys() -> [&'static str; 2] {
    [MECHANICAL_TRAILER, BRAIN_TRAILER].map(|t| t.split_once(':').map_or(t, |(key, _)| key))
}

pub fn is_mechanical_commit(subject: &str, trailers: &[String]) -> bool {
    SYNC.is_match(subject) || is_mechanical(subject) || trailers.iter().any(|v| v.trim().eq_ignore_ascii_case("true"))
}

pub fn has_mechanical_trailer(message: &str) -> bool {
    message.contains(MECHANICAL_TRAILER) || message.contains(BRAIN_TRAILER)
}

fn part(bucket: &str, n: usize) -> String {
    let s = if n == 1 { "" } else { "s" };
    fill(MSG_PART, &[("bucket", bucket), ("n", &n.to_string()), ("s", s)])
}

pub fn of_tasks(n: usize) -> String {
    part(TASKS_BUCKET, n)
}

pub fn of_a_report() -> String {
    part(REPORTS_BUCKET, 1)
}

fn bucket_of(path: &str) -> &'static str {
    let top = path.split_once('/').map(|(top, _)| top);
    top.and_then(|top| MESSAGE_BUCKETS.iter().find(|b| **b == top).copied()).unwrap_or(STORE_BUCKET)
}

pub fn generated<'a>(paths: impl IntoIterator<Item = &'a str>, with_log: bool) -> Option<String> {
    let mut counts: Vec<(&str, usize)> = MESSAGE_BUCKETS.iter().chain([&STORE_BUCKET]).map(|b| (*b, 0)).collect();
    for path in paths {
        let bucket = bucket_of(path);
        if let Some((_, n)) = counts.iter_mut().find(|(b, _)| *b == bucket) {
            *n += 1;
        }
    }
    let parts: Vec<String> = counts.iter().filter(|(_, n)| *n > 0).map(|(bucket, n)| part(bucket, *n)).collect();
    match (parts.is_empty(), with_log) {
        (true, false) => None,
        (true, true) => Some(MSG_LOG_ONLY.to_owned()),
        (false, false) => Some(parts.join(MSG_PART_SEP)),
        (false, true) => Some(format!("{}{MSG_LOG_SUFFIX}", parts.join(MSG_PART_SEP))),
    }
}

static MECHANICAL_FORMS: LazyLock<Vec<String>> = LazyLock::new(|| {
    let num = r"\d+";
    vec![
        pattern(MSG_STAMP, &[("prog", PROGRAMS), ("version", num)]),
        pattern(MSG_REFRESH, &[("prog", PROGRAMS), ("old", r"\d+|\?"), ("new", num)]),
        pattern(MSG_PERSON_TAG, &[("prog", PROGRAM), ("old", r"\d+|\?"), ("new", num)]),
        pattern(MSG_ROTATE, &[("prog", PROGRAMS), ("n", num)]),
        pattern(MSG_ADOPT, &[("prog", PROGRAM), ("old", num), ("new", num)]),
    ]
});

static GENERATED: LazyLock<Regex> = LazyLock::new(|| {
    let part = pattern(
        MSG_PART,
        &[
            (
                "bucket",
                &MESSAGE_BUCKETS
                    .iter()
                    .chain(&OLD_BUCKETS)
                    .chain([&STORE_BUCKET, &TASKS_BUCKET, &REPORTS_BUCKET])
                    .map(|b| regex::escape(b))
                    .collect::<Vec<_>>()
                    .join("|"),
            ),
            ("n", r"\d+"),
            ("s", "s?"),
        ],
    );
    let sep = regex::escape(MSG_PART_SEP);
    let bucket_form =
        format!("(?:{part}(?:{sep}{part})*(?:{})?|{})", regex::escape(MSG_LOG_SUFFIX), regex::escape(MSG_LOG_ONLY));
    let cores: Vec<String> = std::iter::once(bucket_form).chain(MECHANICAL_FORMS.iter().cloned()).collect();
    let trailer = format!(
        "(?:\n\n(?:{}(?:\n{TASKS_MOVED_TRAILER}:(?: [0-9a-f]+)+)?|{}))?\n*",
        regex::escape(MECHANICAL_TRAILER),
        regex::escape(BRAIN_TRAILER)
    );
    Regex::new(&format!("^(?:{})(?:{trailer})$", cores.join("|"))).expect("the message grammar is a valid pattern")
});

static SYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!("^{}", pattern(MSG_SYNC, &[("prog", PROGRAMS)]))).expect("the sync opening is a valid pattern")
});

static MECHANICAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!("^(?:{})\n*$", MECHANICAL_FORMS.join("|"))).expect("the mechanical forms are a valid pattern")
});

pub fn is_generated(text: &str) -> bool {
    GENERATED.is_match(text)
}

pub fn is_mechanical(text: &str) -> bool {
    MECHANICAL.is_match(text.trim())
}

fn fill(template: &str, fields: &[(&str, &str)]) -> String {
    let mut out = String::new();
    each_piece(template, |piece| match piece {
        Piece::Text(text) => out.push_str(text),
        Piece::Field(name) => out.push_str(field(fields, name)),
    });
    out
}

fn pattern(template: &str, fields: &[(&str, &str)]) -> String {
    let mut out = String::new();
    each_piece(template, |piece| match piece {
        Piece::Text(text) => out.push_str(&regex::escape(text)),
        Piece::Field(name) => out.push_str(&format!("(?:{})", field(fields, name))),
    });
    out
}

enum Piece<'a> {
    Text(&'a str),
    Field(&'a str),
}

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
    fn a_change_of_tasks_has_a_generated_message() {
        assert_eq!([1, 12].map(of_tasks), ["tasks: 1 file", "tasks: 12 files"]);
        assert!([1, 12].into_iter().all(|n| is_generated(&of_tasks(n))));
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
            (&["modules/a.toml", "modules/b.toml"], false, "store: 2 files"),
            (&["modules/a.toml", "resources/x.md"], true, "resources: 1 file; store: 1 file, log"),
            (&["modules/a.toml", "AGENTS.md"], false, "store: 2 files"),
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
            "pinax sync: stamp v20".to_owned(),
            Mechanical::SyncRefresh { old: Some(19), new: 20 }.to_string(),
            Mechanical::SyncRefresh { old: None, new: 20 }.to_string(),
            "pinax sync: the person pages' task tag (v23 → v23)".to_owned(),
            "pinax sync: the person pages' task tag (v? → v23)".to_owned(),
            Mechanical::RotateLog { entries: 150 }.to_string(),
            "pinax sync: adopt brain v22 (v22 → v23)".to_owned(),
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
            "brain sync: adopt brain v22 (v22 → v23)",
            "pinax sync: adopt brain v (v22 → v23)",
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

    #[test]
    fn a_move_of_the_tasks_says_the_tips_it_moved_after_the_trailer() {
        let tips = ["a1b2".to_owned(), "c3d4".to_owned()];
        let message = with_tasks_moved(&mechanical("pinax sync: mechanical refresh (v23 → v24)"), &tips);
        assert!(message.ends_with(&format!("{TRAILER}\nPinax-Tasks-Moved: a1b2 c3d4")), "{message}");
        assert!(is_generated(&message) && has_mechanical_trailer(&message), "{message}");
        assert!(!is_generated(&message.replace("c3d4", "of someone")), "no free text");
        assert_eq!(with_tasks_moved("x", &[]), "x");
        let line = message.lines().last().expect("a line");
        let value = line.strip_prefix(&format!("{TASKS_MOVED_TRAILER}: ")).expect("the trailer");
        assert_eq!(tasks_moved(value).collect::<Vec<_>>(), tips, "what is written is what is read");
    }
}
