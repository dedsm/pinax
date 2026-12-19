//! `pinax config --check` (E04): the store's pinax.toml validated against the registry of keys (brain.py's
//! `CONFIG_KEYS`, `_check_value`, `_flatten_config`, `_validate_config_values`, `_cross_key_errors`,
//! `_toml_error_position` and `cmd_config --check`; the registry, parsing and verb cases of test_fast_config).
//!
//! A valid file, or none at all, prints `config ok` and exits 0. Otherwise every problem is reported on stderr, one
//! `error: pinax.toml: …` line each in the order found, then `pinax config: N error(s)`, and the run exits 1 with
//! nothing on stdout: an unknown table or key (with the closest known name when one is close enough), a value of the
//! wrong type, off its choices, out of its range or off its pattern, a per-machine key in the store's file, and, when
//! nothing else is wrong, the rules between keys. A file that is not TOML is one error at `pinax.toml:LINE:COLUMN:`,
//! an error at the end of the text placed at the end of its last line with content. A file that cannot be read at
//! all (still ciphertext, not text, not a file) is one error and exit 1, never the defaults.
//!
//! E41 adds brain's refusal of a `schema.extra_fields` item that is already a built-in frontmatter field (brain.py
//! 905–906; test_fast_config's `extra_fields` cases), a value error like the registry's own.

use pinax_spec::{Run, Sandbox};

/// The store's configuration file.
const CONFIG: &str = "pinax.toml";

/// git-crypt's header: the first ten bytes of every file it encrypted.
const CRYPT_HEADER: &[u8] = b"\0GITCRYPT\0";

/// `pinax config --check` on a store whose pinax.toml holds `text`.
fn check(text: &str) -> Run {
    let s = Sandbox::new();
    s.write(CONFIG, text);
    s.pinax(&["config", "--check"])
}

/// The run passed: `config ok` on stdout, exit 0, nothing else said.
#[track_caller]
fn passed(run: Run) {
    let run = run.ok();
    assert_eq!(run.stdout, "config ok\n", "stderr:\n{}", run.stderr);
    assert!(run.said().is_empty(), "expected nothing on stderr:\n{}", run.stderr);
}

/// The errors a failed check reported, `error: ` taken off, after checking the run's shape: exit 1, nothing on
/// stdout, and the count as the last line.
#[track_caller]
fn errors(run: Run) -> Vec<String> {
    let run = run.code(1);
    assert_eq!(run.stdout, "", "a failed check printed on stdout");
    let lines = run.said();
    let (last, errors) = lines.split_last().expect("something on stderr");
    let errors: Vec<String> = errors
        .iter()
        .map(|l| l.strip_prefix("error: ").unwrap_or_else(|| panic!("not an error line: {l:?}")).to_owned())
        .collect();
    assert_eq!(*last, format!("pinax config: {} error(s)", errors.len()), "stderr:\n{}", run.stderr);
    errors
}

/// The check of `text` reported exactly `want`, in order.
#[track_caller]
fn refused(text: &str, want: &[&str]) {
    assert_eq!(errors(check(text)), want, "pinax.toml:\n{text}");
}

/// The check of `text` reported one error, which starts with `prefix`.
#[track_caller]
fn refused_at(text: &str, prefix: &str) {
    let errors = errors(check(text));
    assert_eq!(errors.len(), 1, "pinax.toml:\n{text}\nerrors: {errors:?}");
    assert!(errors[0].starts_with(prefix), "expected {prefix:?}, got {:?}\npinax.toml:\n{text}", errors[0]);
}

/// The check of `text` reported one error, for `key`, saying `why`.
#[track_caller]
fn refused_value(text: &str, key: &str, why: &str) {
    refused(text, &[&format!("pinax.toml: {key}: {why}")]);
}

// ------------------------------------------------------------------ files that pass

#[test]
fn no_file_is_ok() {
    let s = Sandbox::new();
    s.write("index.md", "# Index\n");
    passed(s.pinax(&["config", "--check"]));
}

#[test]
fn no_store_at_all_is_ok_and_nothing_is_made() {
    let s = Sandbox::new();
    passed(s.pinax(&["config", "--check"]));
    assert!(!s.store().exists(), "config --check made the store");
}

#[test]
fn an_empty_file_is_ok() {
    passed(check(""));
}

#[test]
fn valid_values_are_ok() {
    passed(check("[quiet]\nordinary = 10\n"));
    passed(check(
        "[limits.focus]\nmax = 3\nkinds = [\"goal\", \"project\"]\nowner = \"me\"\n\n[notify]\nenabled = false\n\
         days = [\"mon\", \"fri\"]\nat = \"23:59\"\nrepeat = \"change\"\n\n[schema]\nextra_fields = [\"alias_of\"]\n",
    ));
}

#[test]
fn dotted_keys_and_inline_tables_are_tables() {
    passed(check("quiet.ordinary = 10\nlimits = { focus = { max = 2 } }\n"));
}

#[test]
fn an_unquoted_date_is_a_date() {
    passed(check("[reviews]\ncycle = \"6m\"\nanchor = 2026-01-05\n"));
}

#[test]
fn the_bounds_of_a_range_are_in_it() {
    passed(check("[quiet]\nfocus = 0\nordinary = 365\n[day]\npick_max = 20\nfocus_reserve = 5\n"));
}

#[test]
fn each_time_of_day_is_ok() {
    for at in ["00:00", "09:30", "23:59"] {
        passed(check(&format!("[notify]\nat = \"{at}\"\n")));
    }
}

#[test]
fn an_empty_tag_is_off_and_a_tag_takes_letters_digits_and_dot_dash_underscore() {
    passed(check("[tasks]\nowed_tag = \"\"\n"));
    passed(check("[tasks]\nowed_tag = \"owed.me-1\"\n"));
}

// ------------------------------------------------------------------ unknown names

#[test]
fn an_unknown_key_suggests_the_closest_one() {
    refused("[quiet]\nordinry = 5\n", &["pinax.toml: quiet.ordinry: unknown key — did you mean 'quiet.ordinary'?"]);
}

#[test]
fn an_unknown_table_suggests_the_closest_one() {
    refused("[limit.focus]\nmax = 2\n", &["pinax.toml: limit: unknown table — did you mean 'limits'?"]);
}

#[test]
fn an_unknown_nested_key_suggests_the_closest_one() {
    refused(
        "[limits.focus]\nmaxx = 5\n",
        &["pinax.toml: limits.focus.maxx: unknown key — did you mean 'limits.focus.max'?"],
    );
}

#[test]
fn an_unknown_nested_table_suggests_the_closest_one() {
    refused("[limits.focs]\nmax = 5\n", &["pinax.toml: limits.focs: unknown table — did you mean 'limits.focus'?"]);
}

#[test]
fn a_name_two_thirds_alike_is_close_enough() {
    // `dew` and `due` share two of their three characters, in order: a ratio of 0.67, over the cutoff of 0.6 (and
    // under 0.8, the fields' cutoff).
    refused("[dew]\nwindow_days = 1\n", &["pinax.toml: dew: unknown table — did you mean 'due'?"]);
}

#[test]
fn an_unknown_name_with_no_close_one_suggests_nothing() {
    refused("[zzz]\nx = 1\n", &["pinax.toml: zzz: unknown table"]);
    refused("zzz = 1\n", &["pinax.toml: zzz: unknown key"]);
}

#[test]
fn an_encrypt_table_is_unknown() {
    // The encryption scope is fixed: nothing about it is configurable.
    refused("[encrypt]\nscope = [\"projects\"]\n", &["pinax.toml: encrypt: unknown table"]);
}

#[test]
fn a_table_where_a_value_goes_is_the_wrong_type() {
    refused("[quiet.focus]\nx = 1\n", &["pinax.toml: quiet.focus: expected integer, got table"]);
}

#[test]
fn a_value_where_a_table_goes_is_refused() {
    refused("limits = 3\n", &["pinax.toml: limits: expected a table, got integer"]);
    refused("[limits]\nfocus = \"x\"\n", &["pinax.toml: limits.focus: expected a table, got string"]);
}

// ------------------------------------------------------------------ values

#[test]
fn a_boolean_is_not_an_integer() {
    refused("[limits.focus]\nmax = true\n", &["pinax.toml: limits.focus.max: expected integer, got boolean"]);
}

#[test]
fn a_float_is_not_an_integer() {
    refused_value("[limits.focus]\nmax = 1.5\n", "limits.focus.max", "expected integer, got float");
}

#[test]
fn an_integer_out_of_its_range_is_refused() {
    refused_value("[quiet]\nfocus = -1\n", "quiet.focus", "must be between 0 and 365, got -1");
    refused_value("[quiet]\ngoal_stall = 0\n", "quiet.goal_stall", "must be between 1 and 365, got 0");
    refused_value("[tasks]\ntimeout_seconds = 11\n", "tasks.timeout_seconds", "must be between 1 and 10, got 11");
}

#[test]
fn every_error_is_reported_not_just_the_first() {
    refused(
        "[quiet]\nfocus = -1\nordinary = 400\n[due]\nlead_days = 999\n",
        &[
            "pinax.toml: quiet.focus: must be between 0 and 365, got -1",
            "pinax.toml: quiet.ordinary: must be between 0 and 365, got 400",
            "pinax.toml: due.lead_days: must be between 0 and 180, got 999",
        ],
    );
}

#[test]
fn errors_come_in_the_files_order() {
    refused(
        "[due]\nlead_days = 999\n[quiet]\nfocus = -1\n",
        &[
            "pinax.toml: due.lead_days: must be between 0 and 180, got 999",
            "pinax.toml: quiet.focus: must be between 0 and 365, got -1",
        ],
    );
}

#[test]
fn a_boolean_takes_true_or_false() {
    refused_value("[notify]\nenabled = 1\n", "notify.enabled", "expected boolean, got integer");
}

#[test]
fn a_string_is_not_a_number() {
    refused_value("[notify]\nat = 10\n", "notify.at", "expected string, got integer");
}

#[test]
fn a_choice_off_the_list_is_refused() {
    refused_value(
        "[notify]\nrepeat = \"never\"\n",
        "notify.repeat",
        "must be one of \"always\", \"change\", got \"never\"",
    );
    refused_value(
        "[limits.active]\nowner = \"you\"\n",
        "limits.active.owner",
        "must be one of \"any\", \"me\", \"other\", got \"you\"",
    );
}

#[test]
fn a_time_of_day_is_hh_mm() {
    for at in ["24:00", "9:30", "10:60", "10:00 ", ""] {
        refused_value(
            &format!("[notify]\nat = \"{at}\"\n"),
            "notify.at",
            &format!("\"{at}\" does not match (?:[01]\\d|2[0-3]):[0-5]\\d"),
        );
    }
}

#[test]
fn a_tag_is_letters_digits_and_dot_dash_underscore() {
    refused_value(
        "[tasks]\nowed_tag = \"has space\"\n",
        "tasks.owed_tag",
        "\"has space\" does not match [A-Za-z0-9_.-]+",
    );
}

#[test]
fn a_review_cycle_is_a_count_and_a_unit() {
    for cycle in ["6", "m6", "0m", "1y"] {
        let text = format!("[reviews]\ncycle = \"{cycle}\"\nanchor = 2026-01-05\n");
        refused_value(&text, "reviews.cycle", &format!("\"{cycle}\" does not match [1-9]\\d*[dwm]"));
    }
}

#[test]
fn a_quoted_date_is_not_a_date() {
    refused(
        "[reviews]\ncycle = \"1y\"\nanchor = \"2026-01-05\"\n",
        &[
            "pinax.toml: reviews.cycle: \"1y\" does not match [1-9]\\d*[dwm]",
            "pinax.toml: reviews.anchor: expected a TOML date (YYYY-MM-DD, not quoted), got string",
        ],
    );
}

#[test]
fn a_date_time_is_not_a_date() {
    refused_value(
        "[reviews]\ncycle = \"6m\"\nanchor = 2026-01-05T10:00:00\n",
        "reviews.anchor",
        "expected a TOML date (YYYY-MM-DD, not quoted), got datetime",
    );
}

#[test]
fn a_date_in_year_0_is_no_date() {
    // TOML reads year 0; Python's `date` cannot hold it, so brain's tomllib refuses the file at the value, as a
    // syntax error: one error, whatever else the file holds.
    refused(
        "[reviews]\ncycle = \"6m\"\nanchor = 0000-01-05\nbogus = 1\n",
        &["pinax.toml:3:10: Invalid date or datetime"],
    );
    refused("x = [1979-05-27, 0000-01-01T00:00:00]\n", &["pinax.toml:1:18: Invalid date or datetime"]);
}

#[test]
fn a_list_is_an_array_of_strings() {
    refused_value("[notify]\ndays = \"mon\"\n", "notify.days", "expected array, got string");
    refused_value("[notify]\ndays = [\"mon\", 2]\n", "notify.days", "item 2: expected string, got integer");
}

#[test]
fn a_list_that_must_hold_something_is_not_empty() {
    refused_value("[notify]\ndays = []\n", "notify.days", "must not be empty");
    refused_value("[limits.focus]\nkinds = []\n", "limits.focus.kinds", "must not be empty");
}

#[test]
fn a_list_item_off_its_choices_is_refused() {
    refused_value(
        "[notify]\ndays = [\"mon\", \"someday\"]\n",
        "notify.days",
        "item \"someday\" is not one of mon, tue, wed, thu, fri, sat, sun",
    );
    refused_value(
        "[limits.tracking]\nattentions = [\"focus\", \"urgent\"]\n",
        "limits.tracking.attentions",
        "item \"urgent\" is not one of focus, tracking, none",
    );
}

#[test]
fn an_extra_field_is_a_lowercase_name() {
    refused_value(
        "[schema]\nextra_fields = [\"Bad-Name\"]\n",
        "schema.extra_fields",
        "item \"Bad-Name\" does not match [a-z][a-z0-9_]*",
    );
}

/// Every frontmatter field built into the CLI (brain.py's `FIELDS`), in its order.
const BUILT_IN_FIELDS: [&str; 31] = [
    "title",
    "kind",
    "status",
    "attention",
    "progress",
    "next",
    "owner",
    "created",
    "updated",
    "verified",
    "started",
    "finished",
    "due",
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
    "summary",
    "parent",
    "source",
    "sha256",
    "repos",
    "tags",
    "links",
];

#[test]
fn an_extra_field_is_not_a_built_in_field() {
    for field in BUILT_IN_FIELDS {
        refused_value(
            &format!("[schema]\nextra_fields = [\"{field}\"]\n"),
            "schema.extra_fields",
            &format!("\"{field}\" is already a built-in field"),
        );
    }
}

#[test]
fn a_built_in_field_is_refused_beside_the_registry_s_own_errors() {
    refused(
        "[quiet]\nfocus = -1\n\n[schema]\nextra_fields = [\"alias_of\", \"quiet_days\"]\n",
        &[
            "pinax.toml: quiet.focus: must be between 0 and 365, got -1",
            "pinax.toml: schema.extra_fields: \"quiet_days\" is already a built-in field",
        ],
    );
}

#[test]
fn the_first_extra_field_at_fault_is_the_one_reported() {
    refused_value(
        "[schema]\nextra_fields = [\"title\", \"Bad-Name\"]\n",
        "schema.extra_fields",
        "\"title\" is already a built-in field",
    );
    refused_value(
        "[schema]\nextra_fields = [\"Bad-Name\", \"title\"]\n",
        "schema.extra_fields",
        "item \"Bad-Name\" does not match [a-z][a-z0-9_]*",
    );
}

#[test]
fn a_built_in_field_stops_the_rules_between_keys() {
    refused(
        "[tasks]\nowed_tag = \"x\"\nwaiting_tag = \"x\"\n[schema]\nextra_fields = [\"title\"]\n",
        &["pinax.toml: schema.extra_fields: \"title\" is already a built-in field"],
    );
}

// ------------------------------------------------------------------ per-machine keys

#[test]
fn a_per_machine_key_is_not_a_store_key() {
    refused(
        "[tasks]\nenabled = false\n",
        &[
            "pinax.toml: tasks.enabled: not a store key — it is per machine: set it under [stores.\"<path>\".tasks] in local.toml",
        ],
    );
    refused(
        "[session]\nagent = [\"claude\"]\n",
        &[
            "pinax.toml: session.agent: not a store key — it is per machine: set it under [stores.\"<path>\".session] in local.toml",
        ],
    );
}

// ------------------------------------------------------------------ rules between keys

#[test]
fn the_owed_and_waiting_tags_must_differ() {
    refused(
        "[tasks]\nowed_tag = \"x\"\nwaiting_tag = \"x\"\n",
        &["pinax.toml: tasks.owed_tag: must differ from tasks.waiting_tag (both are \"x\")"],
    );
    passed(check("[tasks]\nowed_tag = \"x\"\nwaiting_tag = \"y\"\n"));
    passed(check("[tasks]\nowed_tag = \"x\"\n"));
}

#[test]
fn a_review_cycle_and_its_anchor_come_together() {
    let want = ["pinax.toml: reviews.anchor: set it if and only if reviews.cycle is set"];
    refused("[reviews]\ncycle = \"6m\"\n", &want);
    refused("[reviews]\nanchor = 2026-01-05\n", &want);
}

#[test]
fn the_focus_reserve_must_not_exceed_the_pick_maximum() {
    refused("[day]\npick_max = 1\n", &["pinax.toml: day.focus_reserve: must not exceed day.pick_max (2 > 1)"]);
    passed(check("[day]\npick_max = 2\nfocus_reserve = 2\n"));
    passed(check("[day]\npick_max = 3\nfocus_reserve = 0\n"));
}

#[test]
fn the_rules_between_keys_wait_for_every_value_to_be_valid() {
    refused(
        "[tasks]\nowed_tag = \"x\"\nwaiting_tag = \"x\"\n[quiet]\nfocus = -1\n",
        &["pinax.toml: quiet.focus: must be between 0 and 365, got -1"],
    );
}

// ------------------------------------------------------------------ files that are not TOML

#[test]
fn a_syntax_error_carries_its_line_and_column() {
    refused_at("a = 1\nb = \n", "pinax.toml:2:5: ");
}

#[test]
fn a_duplicate_key_carries_its_line() {
    let errors = errors(check("x = 1\nx = 2\n"));
    assert_eq!(errors.len(), 1, "{errors:?}");
    let rest = errors[0].strip_prefix("pinax.toml:2:").unwrap_or_else(|| panic!("not on line 2: {:?}", errors[0]));
    let (column, message) = rest.split_once(": ").unwrap_or_else(|| panic!("no column: {:?}", errors[0]));
    assert!(column.parse::<usize>().is_ok_and(|c| c >= 1), "column {column:?}");
    assert!(!message.trim().is_empty(), "no message: {:?}", errors[0]);
}

#[test]
fn an_error_at_the_end_of_the_text_is_at_the_end_of_its_last_line() {
    for text in ["oops = [\n", "oops = [", "oops = [\n\n\n", "oops = [\n  \n"] {
        refused_at(text, "pinax.toml:1:9: ");
    }
}

#[test]
fn a_syntax_error_is_one_line_with_a_message() {
    let errors = errors(check("[quiet\nfocus = 1\n"));
    assert_eq!(errors.len(), 1, "{errors:?}");
    let message = errors[0].strip_prefix("pinax.toml:1:").and_then(|r| r.split_once(": ")).map(|(_, m)| m);
    assert!(message.is_some_and(|m| !m.trim().is_empty()), "{:?}", errors[0]);
}

#[test]
fn a_column_counts_characters_not_bytes() {
    // `é` is two bytes in UTF-8 and one character: the error after `"é" ` is at column 9.
    refused_at("a = \"é\" b\n", "pinax.toml:1:9: ");
}

// ------------------------------------------------------------------ files that cannot be read

#[test]
fn a_ciphertext_file_is_an_error_never_the_defaults() {
    let s = Sandbox::new();
    let mut cipher = CRYPT_HEADER.to_vec();
    cipher.extend_from_slice(b"\x8a\x01 encrypted bytes, never parsed");
    s.write_bytes(CONFIG, &cipher);
    let run = s.pinax(&["config", "--check"]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(run.said(), ["error: pinax.toml: still ciphertext — run `pinax encrypt --unlock`"]);
}

#[test]
fn a_file_that_is_not_text_is_an_error() {
    let s = Sandbox::new();
    s.write_bytes(CONFIG, b"[quiet]\nfocus = \xff\n");
    let run = s.pinax(&["config", "--check"]).code(1);
    assert_eq!(run.stdout, "");
    let lines = run.said();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("error: pinax.toml: cannot be read: "), "{lines:?}");
}

#[test]
fn a_directory_in_its_place_is_an_error() {
    let s = Sandbox::new();
    s.write(&format!("{CONFIG}/inside"), "x = 1\n");
    let run = s.pinax(&["config", "--check"]).code(1);
    assert_eq!(run.stdout, "");
    let lines = run.said();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("error: pinax.toml: cannot be read: "), "{lines:?}");
}

// ------------------------------------------------------------------ the store it reads

#[test]
fn the_store_flag_names_the_store_checked() {
    let s = Sandbox::new();
    s.write(CONFIG, "[quiet]\nfocus = -1\n");
    let other = s.root().join("other");
    std::fs::create_dir_all(&other).expect("the other store");
    std::fs::write(other.join(CONFIG), "[quiet]\nfocus = 5\n").expect("its config");
    let flag = other.display().to_string();
    // The root's warning that --store wins over PINAX_DIR is on stderr: only the verdict is this test's.
    let run = s.pinax(&["--store", &flag, "config", "--check"]).ok();
    assert_eq!(run.stdout, "config ok\n", "stderr:\n{}", run.stderr);
    assert!(!run.stderr.contains("error:"), "stderr:\n{}", run.stderr);
}

#[test]
fn the_real_store_guard_refuses_config_on_the_default_store() {
    let s = Sandbox::new().without("PINAX_DIR");
    let run = s.pinax(&["config", "--check"]).code(1);
    assert_eq!(run.stdout, "");
    let said = format!("pinax: refusing `config` on the default store {}", s.default_store().display());
    assert!(run.stderr.contains(&said), "expected {said:?} on stderr:\n{}", run.stderr);
}
