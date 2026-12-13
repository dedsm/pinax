//! `pinax config [--json] [--defaults]` and the layers behind it (E05): brain.py's `_config_from_texts`,
//! `_store_key`, `_local_config_path`, `_scaffold_text`, `_fmt_value`, `_config_json_value` and `cmd_config` (minus
//! `--page`); the layers, defaults, local and verb cases of test_fast_config.
//!
//! A value comes from the first layer that sets it, lowest first: the registry's default, then the store's
//! pinax.toml, then this machine's local.toml (`$XDG_CONFIG_HOME/pinax/local.toml`, `~/.config/pinax/local.toml`
//! without it), whose `[stores."<absolute store path>"]` table for this store (named by any path that resolves to it)
//! may set the machine keys alone. A file with a problem contributes nothing, and the problem is reported; a
//! problem in local.toml under another store's table is reported too, but leaves this store's table in force.
//!
//! `config` prints every key with its value and the layer it came from, `config --json` the same as brain's
//! document, and `config --defaults` the scaffold: every store key, its default and one line on it, commented out,
//! which is also the text of a new store's pinax.toml. Brain's `ui.order`, `ui.show` and `ui.hide` are retired: a
//! file may still hold them, with a warning, and they set nothing.

use std::collections::BTreeMap;

use pinax_spec::{Run, Sandbox, fixture};
use serde_json::{Value, json};

/// The store's configuration file.
const CONFIG: &str = "pinax.toml";

/// git-crypt's header: the first ten bytes of every file it encrypted.
const CRYPT_HEADER: &[u8] = b"\0GITCRYPT\0";

/// What a store's table in local.toml may hold, as the refusal of any other key lists it.
const MACHINE_KEYS: &str = "tasks.enabled, session.agent, notify.*, activity.budget_seconds and hooks.warm";

/// A sandbox whose store holds `pinax` as its pinax.toml (none for `None`) and whose machine holds `local` as its
/// local.toml (none for `None`), where `{store}` in `local` is the store's absolute path.
fn sandbox(pinax: Option<&str>, local: Option<&str>) -> Sandbox {
    let s = Sandbox::new();
    if let Some(text) = pinax {
        s.write(CONFIG, text);
    }
    if let Some(text) = local {
        s.write_local(&text.replace("{store}", &s.store().display().to_string()));
    }
    s
}

/// The stderr lines that are not the fixed clock's note.
fn said(run: &Run) -> Vec<&str> {
    run.stderr.lines().filter(|l| !l.starts_with("pinax: clock overridden")).collect()
}

/// The note a run gives when local.toml has no table for the store `s` and names none at all.
fn no_table_note(s: &Sandbox) -> String {
    format!(
        "warning: local.toml: no [stores.\"{}\"] table matches this store, so its machine keys keep their defaults",
        s.store().display()
    )
}

/// The effective configuration `config --json` printed: each key's value and source.
struct Effective {
    run: Run,
    keys: BTreeMap<String, Value>,
}

impl Effective {
    fn of(run: Run) -> Effective {
        let data = run.json();
        let rows = data["keys"].as_array().unwrap_or_else(|| panic!("no keys:\n{}", run.stdout)).clone();
        let keys = rows.into_iter().map(|row| (row["key"].as_str().expect("a key's name").to_owned(), row)).collect();
        Effective { run, keys }
    }

    #[track_caller]
    fn row(&self, key: &str) -> &Value {
        self.keys.get(key).unwrap_or_else(|| panic!("no key {key}:\n{}", self.run.stdout))
    }

    /// `key`'s value and the layer it came from.
    #[track_caller]
    fn get(&self, key: &str) -> (Value, String) {
        let row = self.row(key);
        (row["value"].clone(), row["source"].as_str().expect("a source").to_owned())
    }

    /// The problems the document lists.
    fn errors(&self) -> Vec<String> {
        let data = self.run.json();
        data["errors"]
            .as_array()
            .expect("an errors list")
            .iter()
            .map(|e| e.as_str().expect("text").to_owned())
            .collect()
    }
}

/// `config --json` in `s`.
fn effective(s: &Sandbox) -> Effective {
    Effective::of(s.pinax(&["config", "--json"]))
}

/// `config --json` in a sandbox of `pinax` and `local` (see `sandbox`), which must exit 0 and report nothing.
#[track_caller]
fn clean(pinax: Option<&str>, local: Option<&str>) -> Effective {
    let e = effective(&sandbox(pinax, local));
    assert_eq!(e.run.code, 0, "stdout:\n{}\nstderr:\n{}", e.run.stdout, e.run.stderr);
    assert_eq!(e.errors(), Vec::<String>::new());
    e
}

/// `config --json` in a sandbox of `pinax` and `local`, which must exit 1 and list exactly `want` as its errors,
/// `{store}` in them standing for the store's absolute path.
#[track_caller]
fn faulted(pinax: Option<&str>, local: Option<&str>, want: &[&str]) -> Effective {
    let s = sandbox(pinax, local);
    let e = effective(&s);
    let store = s.store().display().to_string();
    let want: Vec<String> = want.iter().map(|w| w.replace("{store}", &store)).collect();
    assert_eq!(e.run.code, 1, "stdout:\n{}\nstderr:\n{}", e.run.stdout, e.run.stderr);
    assert_eq!(e.errors(), want);
    e
}

// ------------------------------------------------------------------ the store's layer

#[test]
fn no_file_is_every_default() {
    let e = clean(None, None);
    for (key, row) in &e.keys {
        assert_eq!(row["value"], row["default"], "{key}");
        assert_eq!(row["source"], "default", "{key}");
    }
    assert_eq!(e.get("quiet.focus"), (json!(21), "default".into()));
    assert_eq!(e.get("reviews.anchor"), (Value::Null, "default".into()));
    assert_eq!(e.get("limits.focus.kinds").0, json!(["goal", "initiative", "project"]));
    assert_eq!(e.get("session.agent").0, json!(["claude"]));
}

#[test]
fn a_store_value_is_read_and_attributed() {
    let e = clean(Some("[quiet]\nordinary = 10\n"), None);
    assert_eq!(e.get("quiet.ordinary"), (json!(10), "pinax.toml".into()));
    assert_eq!(e.get("quiet.focus"), (json!(21), "default".into()));
}

#[test]
fn an_unquoted_date_is_an_iso_date() {
    let e = clean(Some("[reviews]\ncycle = \"6m\"\nanchor = 2026-01-05\n"), None);
    assert_eq!(e.get("reviews.anchor"), (json!("2026-01-05"), "pinax.toml".into()));
    assert_eq!(e.row("reviews.anchor")["default"], Value::Null);
}

#[test]
fn an_invalid_store_file_contributes_nothing() {
    let e = faulted(
        Some("[quiet]\nfocus = 5\nordinary = true\n"),
        None,
        &["pinax.toml: quiet.ordinary: expected integer, got boolean"],
    );
    assert_eq!(e.get("quiet.focus"), (json!(21), "default".into()));
    let e = faulted(
        Some("[limits.focus]\nmax = true\n"),
        None,
        &["pinax.toml: limits.focus.max: expected integer, got boolean"],
    );
    assert_eq!(e.get("limits.focus.max"), (json!(0), "default".into()));
}

#[test]
fn an_unreadable_store_file_is_an_error_never_the_defaults() {
    let s = Sandbox::new();
    let mut cipher = CRYPT_HEADER.to_vec();
    cipher.extend_from_slice(b"\x00\x01 rest");
    s.write_bytes(CONFIG, &cipher);
    for args in [&["config"][..], &["config", "--json"]] {
        let run = s.pinax(args).code(1);
        assert_eq!(run.stdout, "", "{args:?}");
        assert_eq!(said(&run), ["error: pinax.toml: still ciphertext — run `pinax encrypt --unlock`"], "{args:?}");
    }
}

// ------------------------------------------------------------------ the machine's layer

#[test]
fn a_machine_key_in_local_toml_wins_and_is_attributed() {
    let e = clean(
        Some("[notify]\nat = \"09:00\"\ndays = [\"tue\"]\n"),
        Some("[stores.\"{store}\".notify]\nat = \"08:00\"\n"),
    );
    assert_eq!(e.get("notify.at"), (json!("08:00"), "local.toml".into()));
    assert_eq!(e.get("notify.days"), (json!(["tue"]), "pinax.toml".into()));
    assert_eq!(e.get("notify.enabled"), (json!(true), "default".into()));
}

#[test]
fn a_local_only_key_comes_from_local_toml() {
    let e = clean(None, Some("[stores.\"{store}\".tasks]\nenabled = false\n"));
    assert_eq!(e.get("tasks.enabled"), (json!(false), "local.toml".into()));
    let e = clean(None, Some("[stores.\"{store}\".session]\nagent = [\"codex\", \"--quiet\"]\n"));
    assert_eq!(e.get("session.agent"), (json!(["codex", "--quiet"]), "local.toml".into()));
}

#[test]
fn local_toml_is_under_xdg_config_home_when_it_is_set() {
    let s = Sandbox::new();
    let xdg = s.root().join("xdg");
    std::fs::create_dir_all(xdg.join("pinax")).expect("the directory");
    let text = format!("[stores.\"{}\".notify]\nat = \"07:00\"\n", s.store().display());
    std::fs::write(xdg.join("pinax/local.toml"), text).expect("local.toml");
    s.write_local("[stores.\"/elsewhere\".notify]\nat = \"06:00\"\n");
    let s = s.with_env("XDG_CONFIG_HOME", &xdg.display().to_string());
    assert_eq!(effective(&s).get("notify.at"), (json!("07:00"), "local.toml".into()));
}

#[test]
fn only_machine_keys_are_allowed_and_the_store_file_is_not_blamed() {
    let e = faulted(
        None,
        Some("[stores.\"{store}\".limits.focus]\nmax = 1\n"),
        &[&format!(
            "local.toml: limits.focus.max: not a machine key — a store's table in local.toml holds only {MACHINE_KEYS}"
        )],
    );
    assert_eq!(e.get("limits.focus.max"), (json!(0), "default".into()));
}

#[test]
fn a_machine_value_is_validated_like_any_other() {
    faulted(
        None,
        Some("[stores.\"{store}\".notify]\nat = \"25:00\"\n"),
        &["local.toml: notify.at: \"25:00\" does not match (?:[01]\\d|2[0-3]):[0-5]\\d"],
    );
    faulted(
        None,
        Some("[stores.\"{store}\".notify]\nenabled = 1\n"),
        &["local.toml: notify.enabled: expected boolean, got integer"],
    );
}

#[test]
fn another_stores_valid_table_applies_nothing_here_and_config_says_so() {
    let s = sandbox(None, Some("[stores.\"/other\".notify]\nat = \"08:00\"\n"));
    let note = format!(
        "warning: local.toml: no [stores.\"{}\"] table matches this store, so its machine keys keep their defaults \
         (it names /other)",
        s.store().display()
    );
    let e = effective(&s);
    assert_eq!((e.run.code, e.errors()), (0, vec![]));
    assert_eq!(e.get("notify.at"), (json!("10:00"), "default".into()));
    assert_eq!(said(&e.run), [note.as_str()]);
    let run = s.pinax(&["config", "--check"]).ok();
    assert_eq!(run.stdout, "config ok\n");
    assert_eq!(said(&run), [note.as_str()]);
}

#[test]
fn the_note_names_every_table_sorted() {
    let s = sandbox(None, Some("[stores.\"/z\".notify]\nat = \"08:00\"\n[stores.\"/a\".notify]\nat = \"09:00\"\n"));
    let run = s.pinax(&["config"]).ok();
    let notes: Vec<&str> = said(&run).into_iter().filter(|l| l.contains("no [stores.")).collect();
    assert_eq!(notes.len(), 1, "{}", run.stderr);
    assert!(notes[0].ends_with("keep their defaults (it names /a, /z)"), "{}", notes[0]);
}

#[test]
fn another_stores_problems_are_errors() {
    faulted(
        None,
        Some("[stores.\"/other\".notify]\nat = \"25:99\"\n"),
        &["local.toml: stores.\"/other\": notify.at: \"25:99\" does not match (?:[01]\\d|2[0-3]):[0-5]\\d"],
    );
    faulted(
        None,
        Some("[stores.\"/other\".limits.focus]\nmax = 3\n"),
        &[&format!(
            "local.toml: stores.\"/other\": limits.focus.max: not a machine key — a store's table in local.toml holds \
         only {MACHINE_KEYS}"
        )],
    );
    faulted(
        None,
        Some("[stores.\"/other\".notify]\nbogus = 1\n"),
        &["local.toml: stores.\"/other\": notify.bogus: unknown key"],
    );
}

#[test]
fn another_stores_broken_table_does_not_discard_this_ones() {
    let e = faulted(
        None,
        Some("[stores.\"{store}\".notify]\nenabled = false\n\n[stores.\"/other\".notify]\nat = \"9:30\"\n"),
        &["local.toml: stores.\"/other\": notify.at: \"9:30\" does not match (?:[01]\\d|2[0-3]):[0-5]\\d"],
    );
    assert_eq!(e.get("notify.enabled"), (json!(false), "local.toml".into()));
}

#[test]
fn an_unknown_top_level_table_does_not_discard_this_stores_table() {
    let e = faulted(
        None,
        Some("[stores.\"{store}\".notify]\nenabled = false\n\n[stuff]\nx = 1\n"),
        &["local.toml: stuff: unknown table — local.toml holds [stores.\"<absolute store path>\"] tables"],
    );
    assert_eq!(e.get("notify.enabled"), (json!(false), "local.toml".into()));
}

#[test]
fn a_problem_in_this_stores_table_discards_the_whole_table() {
    let e = faulted(
        None,
        Some("[stores.\"{store}\".notify]\nenabled = false\nat = \"9:30\"\n"),
        &["local.toml: notify.at: \"9:30\" does not match (?:[01]\\d|2[0-3]):[0-5]\\d"],
    );
    assert_eq!(e.get("notify.enabled"), (json!(true), "default".into()));
}

#[test]
fn a_bad_store_file_does_not_discard_local_toml() {
    let e = faulted(
        Some("[notify]\nbogus = 1\n"),
        Some("[stores.\"{store}\".notify]\nenabled = false\n"),
        &["pinax.toml: notify.bogus: unknown key"],
    );
    assert_eq!(e.get("notify.enabled"), (json!(false), "local.toml".into()));
}

#[test]
fn a_bad_local_file_does_not_discard_the_store_file() {
    let e = faulted(
        Some("[quiet]\nfocus = 5\n"),
        Some("[stores.\"{store}\".limits.focus]\nmax = 1\n"),
        &[&format!(
            "local.toml: limits.focus.max: not a machine key — a store's table in local.toml holds only {MACHINE_KEYS}"
        )],
    );
    assert_eq!(e.get("quiet.focus"), (json!(5), "pinax.toml".into()));
}

#[test]
fn a_store_path_must_be_absolute() {
    for path in ["~/pinax", "relative/path"] {
        faulted(
            None,
            Some(&format!("[stores.\"{path}\".tasks]\nenabled = false\n")),
            &[&format!(
                "local.toml: stores.\"{path}\": not an absolute path — name the store by its absolute path (no ~, no \
             relative path)"
            )],
        );
    }
}

#[test]
fn a_relative_store_paths_table_is_still_validated() {
    faulted(
        None,
        Some("[stores.\"relative/path\".limits.focus]\nmax = 3\n"),
        &[
            "local.toml: stores.\"relative/path\": not an absolute path — name the store by its absolute path (no ~, no \
         relative path)",
            &format!(
                "local.toml: stores.\"relative/path\": limits.focus.max: not a machine key — a store's table in \
             local.toml holds only {MACHINE_KEYS}"
            ),
        ],
    );
}

#[test]
fn a_trailing_slash_still_matches() {
    let e = clean(None, Some("[stores.\"{store}/\".notify]\nat = \"08:00\"\n"));
    assert_eq!(e.get("notify.at"), (json!("08:00"), "local.toml".into()));
    assert_eq!(said(&e.run), Vec::<&str>::new());
}

#[cfg(unix)]
#[test]
fn a_symlinked_path_matches_its_target() {
    let s = Sandbox::new();
    std::fs::create_dir_all(s.store()).expect("the store");
    let link = s.root().join("link");
    std::os::unix::fs::symlink(s.store(), &link).expect("the link");
    s.write_local(&format!("[stores.\"{}\".notify]\nat = \"08:00\"\n", link.display()));
    assert_eq!(effective(&s).get("notify.at"), (json!("08:00"), "local.toml".into()));
}

#[cfg(unix)]
#[test]
fn a_store_named_through_a_link_matches_its_real_path() {
    let s = Sandbox::new();
    std::fs::create_dir_all(s.store()).expect("the store");
    let link = s.root().join("link");
    std::os::unix::fs::symlink(s.store(), &link).expect("the link");
    s.write_local(&format!("[stores.\"{}\".notify]\nat = \"08:00\"\n", s.store().display()));
    let s = s.with_env("PINAX_DIR", &link.display().to_string());
    assert_eq!(effective(&s).get("notify.at"), (json!("08:00"), "local.toml".into()));
}

#[test]
fn two_tables_for_one_store_are_an_error() {
    let e = faulted(
        None,
        Some("[stores.\"{store}\".notify]\nat = \"08:00\"\n[stores.\"{store}/\".notify]\nat = \"09:00\"\n"),
        &["local.toml: stores.\"{store}/\": names the same store as stores.\"{store}\""],
    );
    assert_eq!(e.get("notify.at"), (json!("10:00"), "default".into()));
}

#[test]
fn stores_must_be_tables() {
    faulted(None, Some("stores = 3\n"), &["local.toml: stores: expected a table, got integer"]);
    faulted(None, Some("[stores]\n\"/x\" = 1\n"), &["local.toml: stores.\"/x\": expected a table, got integer"]);
}

#[test]
fn a_local_syntax_error_carries_its_line_and_column() {
    let e = effective(&sandbox(None, Some("oops = [\n")));
    assert_eq!(e.run.code, 1);
    let errors = e.errors();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].starts_with("local.toml:1:9: "), "{}", errors[0]);
}

#[test]
fn an_unreadable_local_toml_is_an_error_never_the_defaults() {
    let s = Sandbox::new();
    s.write_local("");
    std::fs::write(s.local_toml(), b"[stores]\n\xff\n").expect("bytes");
    for args in [&["config"][..], &["config", "--json"], &["config", "--check"]] {
        let run = s.pinax(args).code(1);
        assert_eq!(run.stdout, "", "{args:?}");
        assert_eq!(said(&run), ["error: local.toml: cannot be read: not UTF-8 text"], "{args:?}");
    }
    let mut cipher = CRYPT_HEADER.to_vec();
    cipher.extend_from_slice(b"\x00\x01 rest");
    std::fs::write(s.local_toml(), cipher).expect("ciphertext");
    let run = s.pinax(&["config"]).code(1);
    assert_eq!(said(&run), ["error: local.toml: still ciphertext — run `pinax encrypt --unlock`"]);
}

// ------------------------------------------------------------------ the keys Pinax adds and retires

#[test]
fn the_activity_budget_and_the_hooks_warm_are_machine_keys() {
    let e = clean(None, None);
    assert_eq!(e.get("activity.budget_seconds"), (json!(2), "default".into()));
    assert_eq!(e.get("hooks.warm"), (json!("detach"), "default".into()));
    assert_eq!(e.row("hooks.warm")["overridable_by"], "local.toml");
    let e = clean(
        Some("[activity]\nbudget_seconds = 0\n[hooks]\nwarm = \"inline\"\n"),
        Some("[stores.\"{store}\".hooks]\nwarm = \"off\"\n"),
    );
    assert_eq!(e.get("activity.budget_seconds"), (json!(0), "pinax.toml".into()));
    assert_eq!(e.get("hooks.warm"), (json!("off"), "local.toml".into()));
    faulted(
        Some("[hooks]\nwarm = \"later\"\n"),
        None,
        &["pinax.toml: hooks.warm: must be one of \"detach\", \"inline\", \"off\", got \"later\""],
    );
    faulted(
        None,
        Some("[stores.\"{store}\".activity]\nbudget_seconds = 601\n"),
        &["local.toml: activity.budget_seconds: must be between 0 and 600, got 601"],
    );
}

#[test]
fn the_context_switches_are_auto_on_or_off() {
    let e = clean(None, None);
    assert_eq!(e.get("contexts.meetings"), (json!("auto"), "default".into()));
    assert_eq!(e.get("contexts.workspaces"), (json!("auto"), "default".into()));
    let e = clean(Some("[contexts]\nmeetings = \"off\"\nworkspaces = \"on\"\n"), None);
    assert_eq!(e.get("contexts.meetings"), (json!("off"), "pinax.toml".into()));
    assert_eq!(e.get("contexts.workspaces"), (json!("on"), "pinax.toml".into()));
    faulted(
        Some("[contexts]\nmeetings = \"maybe\"\n"),
        None,
        &["pinax.toml: contexts.meetings: must be one of \"auto\", \"on\", \"off\", got \"maybe\""],
    );
    faulted(
        None,
        Some("[stores.\"{store}\".contexts]\nworkspaces = \"off\"\n"),
        &[&format!(
            "local.toml: contexts.workspaces: not a machine key — a store's table in local.toml holds only {MACHINE_KEYS}"
        )],
    );
}

#[test]
fn the_retired_view_keys_are_accepted_with_a_warning_and_set_nothing() {
    let s = sandbox(Some("[ui]\norder = [\"today\"]\nshow = []\nhide = [\"module:x\", 3]\n[quiet]\nfocus = 5\n"), None);
    let warned = [
        "warning: pinax.toml: ui.order: retired, ignored — brain's views are not part of Pinax; delete it",
        "warning: pinax.toml: ui.show: retired, ignored — brain's views are not part of Pinax; delete it",
        "warning: pinax.toml: ui.hide: retired, ignored — brain's views are not part of Pinax; delete it",
    ];
    let run = s.pinax(&["config", "--check"]).ok();
    assert_eq!(run.stdout, "config ok\n");
    assert_eq!(said(&run), warned);
    let e = effective(&s);
    assert_eq!((e.run.code, e.errors()), (0, vec![]));
    assert_eq!(said(&e.run), warned);
    assert_eq!(e.get("quiet.focus"), (json!(5), "pinax.toml".into()));
    assert!(e.keys.keys().all(|k| !k.starts_with("ui.")), "{:?}", e.keys.keys());
}

#[test]
fn a_name_under_the_retired_table_that_was_never_a_key_is_unknown() {
    let e = faulted(Some("[ui]\nbogus = 1\n"), None, &["pinax.toml: ui.bogus: unknown key"]);
    assert_eq!(said(&e.run).iter().filter(|l| l.starts_with("warning:")).count(), 0);
}

// ------------------------------------------------------------------ config: the table

/// `value` as `config` shows it: a string bare (the empty one as `""`), a list as TOML, `(unset)` for none.
fn shown(value: &Value) -> String {
    match value {
        Value::Null => "(unset)".into(),
        Value::String(s) if !s.is_empty() => s.clone(),
        Value::String(_) => "\"\"".into(),
        Value::Array(items) => {
            let items: Vec<String> = items.iter().map(|i| format!("\"{}\"", i.as_str().expect("a string"))).collect();
            format!("[{}]", items.join(", "))
        }
        other => other.to_string(),
    }
}

/// The table `config` prints for the configuration `e` holds: a line per key, in the registry's order, its name,
/// value and source in columns two spaces apart, each as wide as its widest entry.
fn table(json: &Effective) -> String {
    let data = json.run.json();
    let rows: Vec<(String, String, String)> = data["keys"]
        .as_array()
        .expect("keys")
        .iter()
        .map(|r| {
            (r["key"].as_str().expect("key").into(), shown(&r["value"]), r["source"].as_str().expect("source").into())
        })
        .collect();
    let w1 = rows.iter().map(|r| r.0.chars().count()).max().unwrap_or(0);
    let w2 = rows.iter().map(|r| r.1.chars().count()).max().unwrap_or(0);
    rows.iter().map(|(k, v, src)| format!("{k:<w1$}  {v:<w2$}  {src}\n")).collect()
}

#[test]
fn the_table_shows_every_key_with_its_value_and_source() {
    let s = sandbox(None, None);
    let run = s.pinax(&["config"]).ok();
    assert_eq!(said(&run), Vec::<&str>::new());
    assert_eq!(run.stdout, table(&effective(&s)));
    let line = |key: &str| run.stdout.lines().find(|l| l.starts_with(&format!("{key} "))).map(str::to_owned);
    let words = |key: &str| line(key).map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "));
    assert_eq!(words("limits.focus.max").as_deref(), Some("limits.focus.max 0 default"));
    assert_eq!(words("quiet.ordinary").as_deref(), Some("quiet.ordinary 21 default"));
    assert_eq!(
        words("limits.focus.kinds").as_deref(),
        Some("limits.focus.kinds [\"goal\", \"initiative\", \"project\"] default")
    );
    assert_eq!(words("reviews.anchor").as_deref(), Some("reviews.anchor (unset) default"));
    assert_eq!(words("tasks.owed_tag").as_deref(), Some("tasks.owed_tag \"\" default"));
    assert_eq!(words("notify.at").as_deref(), Some("notify.at 10:00 default"));
    assert_eq!(words("notify.enabled").as_deref(), Some("notify.enabled true default"));
    let first = run.stdout.lines().next().expect("a line");
    assert!(first.starts_with("limits.focus.max  "), "{first:?}");
}

#[test]
fn the_table_shows_each_layers_values() {
    let s = sandbox(
        Some("[quiet]\nordinary = 10\n[reviews]\ncycle = \"6m\"\nanchor = 2026-01-05\n"),
        Some("[stores.\"{store}\".notify]\nat = \"08:00\"\n"),
    );
    let run = s.pinax(&["config"]).ok();
    assert_eq!(run.stdout, table(&effective(&s)));
    let words = |key: &str| {
        run.stdout
            .lines()
            .find(|l| l.starts_with(&format!("{key} ")))
            .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
    };
    assert_eq!(words("quiet.ordinary").as_deref(), Some("quiet.ordinary 10 pinax.toml"));
    assert_eq!(words("quiet.focus").as_deref(), Some("quiet.focus 21 default"));
    assert_eq!(words("reviews.anchor").as_deref(), Some("reviews.anchor 2026-01-05 pinax.toml"));
    assert_eq!(words("notify.at").as_deref(), Some("notify.at 08:00 local.toml"));
}

#[test]
fn an_invalid_file_shows_the_defaults_and_says_so() {
    let s = sandbox(Some("[quiet]\nfocus = 5\nordinary = true\n"), Some("[stuff]\nx = 1\n"));
    let run = s.pinax(&["config"]).code(1);
    assert_eq!(run.stdout, table(&effective(&s)));
    assert!(run.stdout.lines().any(|l| l.split_whitespace().collect::<Vec<_>>() == ["quiet.focus", "21", "default"]));
    assert_eq!(
        said(&run),
        [
            no_table_note(&s).as_str(),
            "error: pinax.toml: quiet.ordinary: expected integer, got boolean (that file is ignored)",
            "error: local.toml: stuff: unknown table — local.toml holds [stores.\"<absolute store path>\"] tables (that \
         file is ignored)",
        ]
    );
}

// ------------------------------------------------------------------ config --json

#[test]
fn the_document_is_brains_shape_in_its_order() {
    let run = sandbox(None, None).pinax(&["config", "--json"]).ok();
    let start = "{\n  \"keys\": [\n    {\n      \"key\": \"limits.focus.max\",\n      \"value\": 0,\n      \
                 \"source\": \"default\",\n      \"default\": 0,\n      \"overridable_by\": \"\",\n      \"doc\": \
                 \"most pages this group may hold at once; 0 = no limit\"\n    },\n    {\n      \"key\": \
                 \"limits.focus.kinds\",\n      \"value\": [\n        \"goal\",\n        \"initiative\",\n        \
                 \"project\"\n      ],\n";
    assert!(run.stdout.starts_with(start), "{}", run.stdout);
    assert!(run.stdout.ends_with("\n  ],\n  \"builtin\": [],\n  \"errors\": []\n}\n"), "{}", run.stdout);
    let data = run.json();
    let names: Vec<&str> = data.as_object().expect("an object").keys().map(String::as_str).collect();
    assert_eq!(names, ["builtin", "errors", "keys"]);
    let e = Effective::of(run);
    let notify = e.row("notify.at");
    assert_eq!(notify["overridable_by"], "local.toml");
    assert_eq!(notify["doc"], "time of day it fires (HH:MM, local time)");
    assert_eq!(e.row("quiet.focus")["overridable_by"], "page or ancestor `quiet_days`");
    assert_eq!(e.row("tasks.enabled")["overridable_by"], "local.toml only");
}

#[test]
fn the_document_lists_both_files_errors_and_escapes_what_is_not_ascii() {
    let s = sandbox(Some("[quiet]\nordinry = 5\n"), Some("[stuff]\nx = 1\n"));
    let run = s.pinax(&["config", "--json"]).code(1);
    assert!(
        run.stdout.contains(
            "  \"errors\": [\n    \"pinax.toml: quiet.ordinry: unknown key \\u2014 did you mean 'quiet.ordinary'?\",\n    \
             \"local.toml: stuff: unknown table \\u2014 local.toml holds [stores.\\\"<absolute store path>\\\"] tables\"\n  ]\n}\n"
        ),
        "{}",
        run.stdout
    );
    assert!(run.stdout.is_ascii());
}

// ------------------------------------------------------------------ config --check with local.toml

#[test]
fn the_check_judges_local_toml_too() {
    for table in ["limits.focus]\nmax = 1", "quiet]\nfocus = 1"] {
        let s = sandbox(None, Some(&format!("[stores.\"{{store}}\".{table}\n")));
        let run = s.pinax(&["config", "--check"]).code(1);
        assert_eq!(run.stdout, "");
        let lines = said(&run);
        assert_eq!(lines.iter().filter(|l| l.contains("not a machine key")).count(), 1, "{}", run.stderr);
        assert_eq!(lines.last().copied(), Some("pinax config: 1 error(s)"));
    }
}

#[test]
fn the_check_counts_both_files_errors() {
    let s = sandbox(Some("[quiet]\nfocus = -1\n"), Some("[stuff]\nx = 1\n"));
    let run = s.pinax(&["config", "--check"]).code(1);
    assert_eq!(
        said(&run),
        [
            no_table_note(&s).as_str(),
            "error: pinax.toml: quiet.focus: must be between 0 and 365, got -1",
            "error: local.toml: stuff: unknown table — local.toml holds [stores.\"<absolute store path>\"] tables",
            "pinax config: 2 error(s)",
        ]
    );
}

// ------------------------------------------------------------------ config --defaults: the scaffold

#[test]
fn the_defaults_are_the_scaffold() {
    let want = std::fs::read_to_string(fixture("config/pinax.toml")).expect("the scaffold's golden");
    let run = sandbox(None, None).pinax(&["config", "--defaults"]).ok();
    assert_eq!(run.stdout, want);
    assert_eq!(said(&run), Vec::<&str>::new());
}

#[test]
fn the_defaults_read_no_store_file() {
    let mut cipher = CRYPT_HEADER.to_vec();
    cipher.extend_from_slice(b"\x00\x01 rest");
    let s = Sandbox::new();
    s.write_bytes(CONFIG, &cipher);
    s.write_local("oops = [\n");
    let run = s.pinax(&["config", "--defaults"]).ok();
    assert!(run.stdout.starts_with("# pinax.toml — this store's settings"), "{}", run.stdout);
}

#[test]
fn every_store_key_and_its_default_appear_commented_out() {
    let text = sandbox(None, None).pinax(&["config", "--defaults"]).ok().stdout;
    for line in text.lines() {
        assert!(line.trim().is_empty() || line.starts_with('#'), "{line:?}");
    }
    let e = clean(None, None);
    for (key, row) in &e.keys {
        let (_, name) = key.rsplit_once('.').expect("a dotted key");
        let doc = row["doc"].as_str().expect("a doc");
        if row["overridable_by"] == "local.toml only" {
            assert!(!text.contains(doc), "{key} is local only");
            continue;
        }
        let default = match &row["default"] {
            Value::Null => "(unset)".to_owned(),
            Value::Array(items) => {
                let items: Vec<String> = items.iter().map(|i| format!("\"{}\"", i.as_str().expect("text"))).collect();
                format!("[{}]", items.join(", "))
            }
            other => other.to_string(),
        };
        assert!(text.contains(&format!("# {name} = {default}\n")), "{key}");
        assert!(text.contains(&format!("# {doc}")), "{key}");
    }
    assert!(!text.contains("[tasks]\n# enabled") && !text.contains("# agent = "));
}

#[test]
fn the_scaffold_uncommented_changes_nothing() {
    let text = sandbox(None, None).pinax(&["config", "--defaults"]).ok().stdout;
    let lines: Vec<&str> = text
        .lines()
        .filter_map(|l| l.strip_prefix("# "))
        .filter(|l| {
            let table = l.starts_with('[') && l.ends_with(']');
            let key = l.split_once(" = ").is_some_and(|(k, _)| k.chars().all(|c| c.is_ascii_lowercase() || c == '_'));
            (table || key) && !l.ends_with("(unset)")
        })
        .collect();
    let uncommented = lines.join("\n") + "\n";
    let with = clean(Some(&uncommented), None);
    let without = clean(None, None);
    for (key, row) in &without.keys {
        assert_eq!(with.row(key)["value"], row["value"], "{key}\n{uncommented}");
    }
    let s = sandbox(Some(&text), None);
    let run = s.pinax(&["config", "--check"]).ok();
    assert_eq!(run.stdout, "config ok\n");
    assert_eq!(effective(&s).run.json(), without.run.json());
}
