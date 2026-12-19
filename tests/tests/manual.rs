//! The manual `pinax init` ships into a store (AGENTS.md, CLAUDE.md, .agents/rules/) describes v23 as a whole: it
//! carries the version the CLI is at, names every verb the CLI has, stays within its size budget (AGENTS.md is loaded
//! in full every session, and Antigravity truncates long rules files), says how to commit, how to unlock and what to
//! do when two machines changed one file, and holds no number a config key owns. Its tables of what the CLI declares
//! are generated from the declarations (the fields, the statuses, the config keys, the verbs), so they name each one.
//! Nothing it ships names a real person, employer or user-specific number (brain's test_fast_manual,
//! test_fast_placeholders, and the manual's part of test_fast_docs).

use std::fs;
use std::path::{Path, PathBuf};

use pinax_spec::Sandbox;

const AGENTS_MAX: u64 = 22_000;
const RULES_MAX: u64 = 9_000;

/// Every check of the manual, on one store `pinax init` made: each reads the same shipped files, so one init serves
/// them all; a check that fails panics at its own line.
#[test]
fn the_manual_a_new_store_holds() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    the_manual_is_the_clis_version(&s);
    the_manual_names_every_verb(&s);
    the_verbs_table_has_a_row_per_verb(&s);
    the_config_table_has_a_row_per_key(&s);
    the_statuses_table_lists_every_value_of_each_choice_field(&s);
    the_fields_table_has_a_row_per_field_beyond_the_block(&s);
    the_size_budget(&s);
    the_topic_table_lists_every_rules_file_and_each_has_a_trigger(&s);
    what_each_file_says(&s);
    claude_md_imports_the_manual_then_personal_md(&s);
    no_shipped_file_runs_a_command_in_the_default_store(&s);
    the_config_rules_cover_every_config_table(&s);
    nothing_shipped_names_a_placeholder_leak(&s);
}

fn read(s: &Sandbox, rel: &str) -> String {
    fs::read_to_string(s.store().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The rules files, sorted by path.
fn rules_files(s: &Sandbox) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(s.store().join(".agents/rules"))
        .expect("the rules directory")
        .map(|e| e.expect("an entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    files.sort();
    files
}

fn name(p: &Path) -> String {
    p.file_name().expect("a name").to_string_lossy().into_owned()
}

/// AGENTS.md and every rules file, one text.
fn whole_manual(s: &Sandbox) -> String {
    let mut text = read(s, "AGENTS.md");
    for p in rules_files(s) {
        text.push_str(&fs::read_to_string(p).expect("a rules file"));
    }
    text
}

/// `text` with its wrapped lines joined: every run of whitespace one space.
fn joined(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The verbs `pinax --help` lists (clap's own `help` aside).
fn verbs(s: &Sandbox) -> Vec<String> {
    let help = s.pinax(&["--help"]).ok().stdout;
    let listed = help.split("Commands:\n").nth(1).expect("a command list");
    listed
        .lines()
        .take_while(|l| l.starts_with("  "))
        .filter_map(|l| l.split_whitespace().next())
        .filter(|v| *v != "help")
        .map(str::to_owned)
        .collect()
}

/// The values `pinax <verb> --help` lists for `flag`: clap's `[possible values: a, b]`.
fn possible_values(s: &Sandbox, verb: &str, flag: &str) -> Vec<String> {
    let help = s.pinax(&[verb, "--help"]).ok().stdout;
    let at = help.find(&format!("--{flag} ")).unwrap_or_else(|| panic!("--{flag} in {verb}'s help"));
    let rest = &help[at..];
    let start = rest.find("[possible values: ").expect("possible values") + "[possible values: ".len();
    let end = start + rest[start..].find(']').expect("their end");
    rest[start..end].split(", ").map(str::to_owned).collect()
}

/// The line of `text` that is the table row for `cell` (its first cell).
fn row<'a>(text: &'a str, cell: &str) -> Option<&'a str> {
    text.lines().find(|l| l.starts_with(&format!("| {cell} |")))
}

// ------------------------------------------------------------------ version and verbs

fn the_manual_is_the_clis_version(s: &Sandbox) {
    assert!(read(s, "AGENTS.md").contains("<!-- pinax-template v23 "), "AGENTS.md has no `pinax-template v23`");
}

fn the_manual_names_every_verb(s: &Sandbox) {
    let verbs = verbs(s);
    assert!(verbs.len() > 20, "{verbs:?}");
    assert!(verbs.contains(&"init".to_owned()));
    let manual = whole_manual(s);
    let missing: Vec<&String> = verbs
        .iter()
        .filter(|v| {
            let named = format!("pinax {v}");
            !manual.match_indices(&named).any(|(at, _)| {
                manual[at + named.len()..].chars().next().is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '-'))
            })
        })
        .collect();
    assert_eq!(missing, Vec::<&String>::new(), "the manual (AGENTS.md and the rules) must name each verb");
}

// ------------------------------------------------------------------ the generated tables

fn the_verbs_table_has_a_row_per_verb(s: &Sandbox) {
    let tooling = read(s, ".agents/rules/tooling.md");
    for verb in verbs(s) {
        assert!(row(&tooling, &format!("`pinax {verb}`")).is_some(), "tooling.md has no row for `pinax {verb}`");
    }
}

fn the_config_table_has_a_row_per_key(s: &Sandbox) {
    let config = read(s, ".agents/rules/config.md");
    let defaults = s.pinax(&["config", "--defaults"]).ok().stdout;
    let mut table = "";
    let mut keys = Vec::new();
    for line in defaults.lines() {
        if let Some(t) = line.strip_prefix("# [").and_then(|t| t.strip_suffix(']')) {
            table = t;
        } else if let Some((key, _)) = line.strip_prefix("# ").and_then(|l| l.split_once(" = "))
            && !key.is_empty()
            && key.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            // A key's line, `# max = 0`; a description line may hold ` = ` too.
            keys.push(format!("{table}.{key}"));
        }
    }
    assert!(keys.len() > 20, "{keys:?}");
    for key in keys {
        assert!(row(&config, &format!("`{key}`")).is_some(), "config.md has no row for `{key}`");
    }
}

fn the_statuses_table_lists_every_value_of_each_choice_field(s: &Sandbox) {
    let agents = read(s, "AGENTS.md");
    for (field, verb, flag) in [
        ("kind", "q", "kind"),
        ("status", "q", "status"),
        ("attention", "q", "attention"),
        ("horizon", "new", "horizon"),
    ] {
        let values = possible_values(s, verb, flag).iter().map(|v| format!("`{v}`")).collect::<Vec<_>>().join(", ");
        assert_eq!(
            row(&agents, &format!("`{field}`")),
            Some(format!("| `{field}` | {values} |").as_str()),
            "AGENTS.md's row for `{field}`"
        );
    }
}

fn the_fields_table_has_a_row_per_field_beyond_the_block(s: &Sandbox) {
    let schema = read(s, ".agents/rules/schema.md");
    for field in [
        "lead_days",
        "horizon",
        "quiet_days",
        "owed_alert_days",
        "with",
        "cadence",
        "grace_days",
        "subject",
        "dstask_tag",
        "review_cycle",
        "review_anchor",
    ] {
        assert!(row(&schema, &format!("`{field}`")).is_some(), "schema.md has no row for `{field}`");
    }
    assert!(
        row(&schema, "`quiet_days`").is_some_and(|r| r.contains("project, initiative, area") && r.contains("0–365")),
        "{schema}"
    );
}

// ------------------------------------------------------------------ the files and what they say

fn the_size_budget(s: &Sandbox) {
    let size = fs::metadata(s.store().join("AGENTS.md")).expect("AGENTS.md").len();
    assert!(size <= AGENTS_MAX, "AGENTS.md is {size} bytes");
    let rules = rules_files(s);
    assert!(!rules.is_empty(), "no rules files found");
    for p in rules {
        let size = fs::metadata(&p).expect("a rules file").len();
        assert!(size <= RULES_MAX, "{} is {size} bytes", name(&p));
    }
}

fn the_topic_table_lists_every_rules_file_and_each_has_a_trigger(s: &Sandbox) {
    let names: Vec<String> = rules_files(s).iter().map(|p| name(p)).collect();
    for n in ["config.md", "daily.md", "meetings-and-reviews.md", "encryption.md", "schema.md", "tooling.md"] {
        assert!(names.contains(&n.to_owned()), "{n}");
    }
    assert!(!names.contains(&"moving-a-store.md".to_owned()));
    let agents = read(s, "AGENTS.md");
    let table = agents.split("## Topic rules").nth(1).and_then(|t| t.split("## Guardrails").next()).expect("a table");
    let mut named: Vec<String> = table
        .lines()
        .filter_map(|l| {
            let cells: Vec<&str> = l.trim_end().strip_suffix('|')?.rsplit('|').collect();
            let last = cells.first()?.trim();
            let n = last.strip_prefix('`')?.strip_suffix('`')?;
            n.ends_with(".md").then(|| n.to_owned())
        })
        .collect();
    named.sort();
    assert_eq!(named, names, "the topic table lists every rules file and only those");
    for p in rules_files(s) {
        let text = fs::read_to_string(&p).expect("a rules file");
        let head = text.split("---").nth(1).unwrap_or_default();
        assert!(head.lines().any(|l| l == "trigger: model_decision"), "{}: trigger", name(&p));
        assert!(
            head.lines().any(|l| l
                .strip_prefix("description: \"")
                .and_then(|d| d.strip_suffix('"'))
                .is_some_and(|d| d.chars().count() >= 40)),
            "{}: a real description",
            name(&p)
        );
    }
}

fn what_each_file_says(s: &Sandbox) {
    let says: &[(&str, &[&str])] = &[
        (
            "AGENTS.md",
            &[
                "Commit with `pinax commit` and no `-m`",
                "`--log`",
                "never `--no-verify`",
                "never name a page in a dstask",
                "read-only until `pinax encrypt --unlock`",
                "`pinax clone`, never plain `git clone`",
                "`.agents/rules/encryption.md`",
                "`raw/inbox/` is the one exception",
                "`PINAX_DIR`",
                "--store",
                "`PERSONAL.md`",
            ],
        ),
        (
            ".agents/rules/encryption.md",
            &["## Two machines changed the same file", "REBASE_HEAD", "--paths-from-stdin"],
        ),
        (".agents/rules/config.md", &["local.toml", "pinax config", "--page", "quiet_days", "precedence"]),
        (
            ".agents/rules/daily.md",
            &[
                "`overdue`",
                "`owed`",
                "`due_soon`",
                "`meetings`",
                "`prepare`",
                "`in_flight`",
                "`quiet`",
                "`waiting`",
                "`blocked`",
                "`horizon`",
                "`unscheduled`",
                "sensitive",
            ],
        ),
        (
            ".agents/rules/meetings-and-reviews.md",
            &["pinax meet", "pinax evidence", "pinax perf", "mv", "--neutral", "owed", "waiting", "never a judgment"],
        ),
    ];
    for (rel, needles) in says {
        let text = joined(&read(s, rel));
        for needle in *needles {
            assert!(text.contains(needle), "{rel} must say {needle:?}");
        }
    }
    let agents = read(s, "AGENTS.md");
    assert!(agents.split("## Systems of record").next().is_some_and(|first| first.contains("`PERSONAL.md`")));
    // The verbs Pinax removed from brain, and brain's own names, are nowhere.
    let manual = whole_manual(s);
    for never in [
        "pinax ui",
        "pinax do ",
        "pinax tick",
        "pinax edit",
        "pinax pages",
        "`brain",
        "brain.toml",
        "BRAIN_",
        "brain-",
        "app.md",
    ] {
        assert!(!manual.contains(never), "the manual must not say {never:?}");
    }
    // Every file an agent reads: no commit with a message, and no goal or focus count (the limits are pinax.toml's).
    for never in ["pinax commit -m ", "commit -m \"<", "3–5", "3-5", "1–2 goals", "1-2 goals"] {
        assert!(!manual.contains(never), "the manual must not say {never:?}");
    }
    assert!(joined(&manual).contains("does not reset quiet"));
    assert!(manual.contains("configured limits"));
}

fn claude_md_imports_the_manual_then_personal_md(s: &Sandbox) {
    let imports: Vec<String> = read(s, "CLAUDE.md").lines().filter(|l| l.starts_with('@')).map(str::to_owned).collect();
    assert_eq!(imports, ["@AGENTS.md", "@PERSONAL.md"]);
}

fn no_shipped_file_runs_a_command_in_the_default_store(s: &Sandbox) {
    for p in [vec![s.store().join("AGENTS.md")], rules_files(s)].concat() {
        let text = fs::read_to_string(&p).expect("a manual file");
        for never in ["git -C ~/pinax", "cd ~/pinax"] {
            assert!(!text.contains(never), "{} says {never:?}", name(&p));
        }
    }
}

fn the_config_rules_cover_every_config_table(s: &Sandbox) {
    let config = read(s, ".agents/rules/config.md");
    let defaults = s.pinax(&["config", "--defaults"]).ok().stdout;
    let tables: Vec<&str> = defaults
        .lines()
        .filter_map(|l| l.strip_prefix("# [").and_then(|t| t.strip_suffix(']')))
        .map(|t| t.split('.').next().unwrap_or(t))
        .collect();
    let missing: Vec<&&str> =
        tables.iter().filter(|t| !config.contains(&format!("[{t}")) && !config.contains(&format!("`{t}."))).collect();
    assert_eq!(missing, Vec::<&&str>::new());
}

fn nothing_shipped_names_a_placeholder_leak(s: &Sandbox) {
    // Spelled in pieces so this file does not trip its own scan.
    let fixed = ["Yubi".to_owned() + "Key", "day".to_owned() + "-30", "day".to_owned() + " 30"];
    let mut hits = Vec::new();
    let mut dirs = vec![s.store()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(&dir).expect("a directory") {
            let p = entry.expect("an entry").path();
            if p.file_name().is_some_and(|n| n == ".git") {
                continue;
            }
            if p.is_dir() {
                dirs.push(p);
            } else if let Ok(text) = fs::read_to_string(&p) {
                for word in &fixed {
                    if text.to_lowercase().contains(&word.to_lowercase()) {
                        hits.push(format!("{}: {word}", p.display()));
                    }
                }
            }
        }
    }
    assert_eq!(hits, Vec::<String>::new());
}
