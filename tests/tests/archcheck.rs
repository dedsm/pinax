//! tools/archcheck (E02, S1 AC2): the architecture declaration, `docs/design/architecture/architecture.toml`,
//! enforced.
//!
//! archcheck runs from a tree's root (its working directory) and reads that tree's declaration, its tracked files
//! and its Cargo workspace:
//!
//! - `archcheck` checks the rules and exits 0 when every one holds, or 1 when one fails, naming the rule (`A1`…`A5`)
//!   and what crosses it. A1: every tracked path is in exactly one context's `paths`. A2: a crate's dependencies on
//!   Pinax crates are among the crates of its `reads`, and equal them once every context that declares a `crate` has
//!   its crate directory (D-004); while one is missing, each declared read a crate does not use is a note, printed and
//!   failing nothing. A3: a crate imports another's modules only through that crate's declared `surface`, and only
//!   the modules its own `reads` name. A4: no domain crate depends on an adapter crate. A5: every generated file
//!   (the clippy.toml files and the loop's table) is what the declaration generates (a hand edit or a missing file
//!   is drift). A1 also holds each context's `published` parts to its own `paths` and to the files of the tree: a
//!   published path that names no file fails once its context's crate exists, and is a note while the crate, or the
//!   module of its surface the path names, is not written yet; and the glossary the declaration names is a file of
//!   the tree. A1 also holds each decision record's number (`docs/design/decisions/d-<n>-…`) to one record: two in
//!   the tree that share one cross it, and so does one origin/main does not hold at its path whose number origin/main
//!   holds in another file; with no origin/main to read, that comparison is a note. The declaration itself is refused (exit 2) when a context holds a key archcheck does not know or a
//!   published part is not one of the parts.
//! - `archcheck --write` writes the generated files: a clippy.toml for each crate of a non-adapter context and one
//!   for the tests crate, none for an adapter or a tooling crate (xtask, tools/*); and the build loop's table of the
//!   declaration (`.claude/skills/pinax/loop/declaration.json`: the glossary, and each context's name, paths and
//!   published parts), which the loop reads instead of a copy of its own. It writes them whatever else the tree
//!   crosses; these tests judge only what it wrote.
//!
//! The bans themselves are clippy's `disallowed-methods`/`disallowed-types`, following each context's `uses`: so
//! io-outside-an-adapter and sleep-in-a-test are proven by running cargo clippy on a planted tree with the files
//! archcheck generated, and the passing tree's clean clippy run proves what the bans leave alone (an adapter's I/O,
//! the cli's environment and ExitCode, the tests crate's files, processes and environment, tooling).
//!
//! Each test plants a fixture from `tests/fixtures/archcheck/` in a sandbox (at its store path) and tracks it with
//! git, as a checkout's files are. The fixtures copy the real declaration's ids, kinds and keys for the same roles,
//! and each but `passing` plants one crossing. The last tests run archcheck on the checkout itself.

use std::path::PathBuf;

use pinax_spec::{Run, Sandbox, archcheck, checkout};

/// A fixture tree planted in a sandbox and tracked by git.
struct Tree {
    s: Sandbox,
}

/// The clippy.toml files archcheck generates in the planted trees: the kernel and pages (domain), the cli
/// (composition root) and the tests crate.
const GENERATED: [&str; 4] = [
    "crates/pinax-kernel/clippy.toml",
    "crates/pinax-pages/clippy.toml",
    "crates/pinax-cli/clippy.toml",
    "tests/clippy.toml",
];

/// The crates that get no clippy.toml in the planted trees: the fs adapter and the tooling crates.
const NOT_GENERATED: [&str; 3] = ["crates/pinax-fs/clippy.toml", "xtask/clippy.toml", "tools/probe/clippy.toml"];

/// Where the planted declaration is.
const DECLARATION: &str = "docs/design/architecture/architecture.toml";

/// The build loop's table, which archcheck derives from the declaration.
const TABLE: &str = ".claude/skills/pinax/loop/declaration.json";

/// The cli's published parts in the passing fixture's declaration, as it writes them.
const CLI_PUBLISHED: &str = "{ part = \"exit-statuses\", paths = [\"crates/pinax-cli/src/main.rs\"] },";

/// The pages context's reads and uses in the planted declaration, as the fixtures write them.
const PAGES_READS_AND_USES: &str = "reads = [{ context = \"kernel\", surface = [\"date\"] }]\nuses = []";

/// A context that declares a crate whose directory does not exist: appended to a declaration, it puts A2 in its
/// building mode (D-004).
const CRATELESS_CONTEXT: &str = "
[[context]]
id = \"config\"
name = \"Configuration\"
kind = \"supporting\"
pattern = \"hexagon\"
crate = \"crates/pinax-config\"
paths = [\"crates/pinax-config/**\"]
surface = [\"registry\"]
owns = [\"the config key registry\"]
reads = []
uses = []
";

impl Tree {
    /// The fixture `tests/fixtures/archcheck/<name>`, planted and tracked.
    fn plant(name: &str) -> Tree {
        let s = Sandbox::new();
        s.plant(&format!("archcheck/{name}"));
        s.git(&["init", "-q"]).ok();
        let tree = Tree { s };
        tree.track();
        tree
    }

    /// Every file in the tree tracked, as committed files are.
    fn track(&self) {
        self.s.git(&["add", "-A"]).ok();
    }

    fn root(&self) -> PathBuf {
        self.s.store()
    }

    /// `archcheck`, from the tree's root.
    fn check(&self) -> Run {
        self.s.tool_in(&archcheck(), &self.root(), &[])
    }

    /// `archcheck --write`, from the tree's root, and the files it wrote tracked. Its exit status is not judged here:
    /// a planted tree may cross another rule.
    fn generate(&self) {
        self.s.tool_in(&archcheck(), &self.root(), &["--write"]);
        self.track();
    }

    /// `cargo clippy <args> -- -D warnings` in the tree, offline.
    fn clippy(&self, args: &[&str]) -> Run {
        let mut all = vec!["clippy", "--offline", "-q"];
        all.extend_from_slice(args);
        all.extend_from_slice(&["--", "-D", "warnings"]);
        self.s.tool_in(&PathBuf::from("cargo"), &self.root(), &all)
    }

    fn exists(&self, rel: &str) -> bool {
        self.root().join(rel).exists()
    }

    fn read(&self, rel: &str) -> String {
        self.s.read(rel)
    }

    /// The JSON file at `rel`.
    #[track_caller]
    fn json(&self, rel: &str) -> serde_json::Value {
        let text = self.read(rel);
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{rel} is not JSON ({e}):\n{text}"))
    }

    /// The file at `rel` with its one `from` replaced by `to`.
    #[track_caller]
    fn edit(&self, rel: &str, from: &str, to: &str) {
        let text = self.read(rel);
        assert_eq!(text.matches(from).count(), 1, "{rel} holds {from:?} once:\n{text}");
        self.s.write(rel, &text.replacen(from, to, 1));
    }

    /// The file at `rel` with `more` appended.
    fn append(&self, rel: &str, more: &str) {
        let text = self.read(rel);
        self.s.write(rel, &format!("{text}{more}"));
    }
}

/// Everything a run printed, stdout then stderr.
fn said(run: &Run) -> String {
    format!("{}{}", run.stdout, run.stderr)
}

/// The run passed: exit 0.
#[track_caller]
fn passes(run: Run) -> Run {
    run.ok()
}

/// archcheck refused the tree: exit 1, naming `rule` and each of `names`.
#[track_caller]
fn crosses(run: Run, rule: &str, names: &[&str]) {
    let run = run.code(1);
    let said = said(&run);
    assert!(said.contains(rule), "expected the rule {rule} named:\n{said}");
    for name in names {
        assert!(said.contains(name), "expected {name:?} named with {rule}:\n{said}");
    }
}

/// clippy failed on a banned call, naming each of `paths`.
#[track_caller]
fn banned(run: Run, paths: &[&str]) {
    let said = said(&run);
    assert_ne!(run.code, 0, "expected clippy to fail on a banned call:\n{said}");
    assert!(said.contains("disallowed"), "expected clippy's disallowed-methods/types to fire:\n{said}");
    for path in paths {
        assert!(said.contains(path), "expected {path} banned:\n{said}");
    }
}

// ---------------------------------------------------------------- the passing tree and the generated files

#[test]
fn the_passing_tree_passes() {
    let t = Tree::plant("passing");
    t.generate();
    passes(t.check());
}

#[test]
fn clippy_toml_is_generated_for_every_non_adapter_crate_and_the_tests_crate() {
    let t = Tree::plant("passing");
    t.generate();
    for rel in GENERATED {
        assert!(t.exists(rel), "expected {rel} generated");
        // Brain's "no sleeps in tests", and no sleep in domain code either: every generated file bans it.
        assert!(
            t.read(rel).contains("std::thread::sleep"),
            "expected {rel} to ban std::thread::sleep:\n{}",
            t.read(rel)
        );
    }
    for rel in NOT_GENERATED {
        assert!(!t.exists(rel), "expected no {rel}: adapters and tooling crates get none");
    }
}

#[test]
fn writing_again_writes_the_same_bytes() {
    let t = Tree::plant("passing");
    t.generate();
    let first: Vec<String> = GENERATED.iter().map(|rel| t.read(rel)).collect();
    t.generate();
    let second: Vec<String> = GENERATED.iter().map(|rel| t.read(rel)).collect();
    assert_eq!(first, second, "the same declaration generates the same files");
    passes(t.check());
}

#[test]
fn a_missing_generated_file_is_drift() {
    // Planted without its clippy.toml files or the loop's table: none was ever written.
    let t = Tree::plant("passing");
    crosses(t.check(), "A5", &["crates/pinax-kernel/clippy.toml", "tests/clippy.toml", TABLE]);
    t.generate();
    passes(t.check());
}

// ---------------------------------------------------------------- the loop's table of the declaration

/// The context `id` in a table of the declaration.
#[track_caller]
fn context<'a>(table: &'a serde_json::Value, id: &str) -> &'a serde_json::Value {
    table["contexts"]
        .as_array()
        .and_then(|all| all.iter().find(|c| c["id"] == id))
        .unwrap_or_else(|| panic!("expected the context {id} in the table:\n{table:#}"))
}

/// The paths a context's table entry publishes as `part`, with the part's words for the reader.
#[track_caller]
fn published(context: &serde_json::Value, part: &str) -> (String, Vec<String>) {
    let row = context["published"]
        .as_array()
        .and_then(|rows| rows.iter().find(|r| r["part"] == part))
        .unwrap_or_else(|| panic!("expected the published part {part}:\n{context:#}"));
    let what = row["what"].as_str().unwrap_or_else(|| panic!("expected the words of {part}:\n{row:#}")).to_owned();
    let paths = row["paths"].as_array().map(|p| p.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect());
    (what, paths.unwrap_or_else(|| panic!("expected the paths of {part}:\n{row:#}")))
}

#[test]
fn the_loops_table_is_derived_from_the_declaration() {
    let t = Tree::plant("passing");
    t.generate();
    let table = t.json(TABLE);
    assert_eq!(table["glossary"], "docs/design/architecture/glossary.md", "the glossary the declaration names");
    let ids: Vec<&str> =
        table["contexts"].as_array().map_or_else(Vec::new, |all| all.iter().filter_map(|c| c["id"].as_str()).collect());
    assert_eq!(
        ids,
        ["kernel", "pages", "fs", "cli", "tooling", "acceptance", "docs"],
        "every context, in the declaration's order"
    );
    let cli = context(&table, "cli");
    assert_eq!(cli["name"], "Command line (composition root)");
    assert_eq!(cli["paths"], serde_json::json!(["crates/pinax-cli/**"]));
    let (what, paths) = published(cli, "commands");
    assert_eq!(what, "commands and flags");
    assert_eq!(paths, ["crates/pinax-cli/src/args.rs", "crates/pinax-cli/src/cmd/**"]);
    assert_eq!(published(cli, "exit-statuses").1, ["crates/pinax-cli/src/main.rs"]);
    assert_eq!(published(context(&table, "kernel"), "refusal-codes").1, ["crates/pinax-kernel/src/refusal.rs"]);
    assert_eq!(context(&table, "pages")["published"], serde_json::json!([]), "a context that publishes nothing");
    passes(t.check());
}

/// The parts of the published language in a table of the declaration, each with its words.
#[track_caller]
fn parts(table: &serde_json::Value) -> Vec<(String, String)> {
    let rows = table["parts"].as_array().unwrap_or_else(|| panic!("expected the table's parts:\n{table:#}"));
    rows.iter()
        .map(|r| match (r["part"].as_str(), r["what"].as_str()) {
            (Some(part), Some(what)) => (part.to_owned(), what.to_owned()),
            _ => panic!("expected each part with its words: {r:#}"),
        })
        .collect()
}

#[test]
fn the_loops_table_names_every_part_of_the_published_language() {
    // The parts the declaration may publish, whether a context publishes them or not, so a reader takes them from the
    // table and keeps no copy: among them the environment variables and the output pinned outside the contracts (the
    // version line, the encryption state, the --json shapes that are not contracts).
    let t = Tree::plant("passing");
    t.generate();
    let table = t.json(TABLE);
    let parts = parts(&table);
    for part in ["commands", "refusal-codes", "environment", "output"] {
        assert!(parts.iter().any(|(p, _)| p == part), "expected the part {part} in the table: {parts:?}");
    }
    let (_, cli_commands) = parts.iter().find(|(p, _)| p == "commands").expect("commands is a part");
    assert_eq!(published(context(&table, "cli"), "commands").0, *cli_commands, "a row's words are its part's");
}

#[test]
fn a_loop_table_stale_against_the_declaration_is_drift() {
    // The cli comes to publish its main as the test seam: the table, derived from the old declaration, has drifted.
    let t = Tree::plant("passing");
    t.generate();
    t.edit(
        DECLARATION,
        CLI_PUBLISHED,
        &format!("{CLI_PUBLISHED}\n  {{ part = \"test-seam\", paths = [\"crates/pinax-cli/src/main.rs\"] }},"),
    );
    t.track();
    crosses(t.check(), "A5", &[TABLE]);
    t.generate();
    assert_eq!(published(context(&t.json(TABLE), "cli"), "test-seam").1, ["crates/pinax-cli/src/main.rs"]);
    passes(t.check());
}

#[test]
fn a_hand_edited_loop_table_is_drift() {
    let t = Tree::plant("passing");
    t.generate();
    let text = t.read(TABLE);
    t.s.write(TABLE, &text.replacen("crates/pinax-cli/src/args.rs", "crates/pinax-cli/src/flags.rs", 1));
    t.track();
    crosses(t.check(), "A5", &[TABLE]);
    t.generate();
    passes(t.check());
}

/// The ports a context's table entry gives, each as its name and the context that defines it.
#[track_caller]
fn ports(context: &serde_json::Value) -> Vec<(String, String)> {
    let rows = context["ports"].as_array().unwrap_or_else(|| panic!("expected the context's ports:\n{context:#}"));
    rows.iter()
        .map(|r| match (r["name"].as_str(), r["defined_in"].as_str()) {
            (Some(name), Some(at)) => (name.to_owned(), at.to_owned()),
            _ => panic!("expected each port's name and the context it is defined in: {r:#}"),
        })
        .collect()
}

/// A port of the planted declaration: its name and the context that defines it.
fn port(name: &str, at: &str) -> (String, String) {
    (name.to_owned(), at.to_owned())
}

/// The pages context's owns in the passing fixture's declaration, as it writes them.
const PAGES_OWNS: &str = "owns = [\"page schema\"]";

#[test]
fn the_loops_table_gives_each_contexts_crate_and_its_ports() {
    // Pages lists a port of its own and one the kernel defines; the kernel's comes from its `[[port]]` entry alone (S16
    // AC43, D-010): the brief reads a context's crate root and the files declaring its ports from the table.
    let t = Tree::plant("passing");
    t.edit(DECLARATION, PAGES_OWNS, &format!("{PAGES_OWNS}\nports = [\"PageUniverse\", \"StoreFiles\"]"));
    t.append(DECLARATION, "[[port]]\nname = \"PageUniverse\"\ndefined_in = \"pages\"\nadapters = []\n");
    t.track();
    t.generate();
    let table = t.json(TABLE);
    assert_eq!(context(&table, "kernel")["crate"], "crates/pinax-kernel");
    assert_eq!(context(&table, "pages")["crate"], "crates/pinax-pages");
    assert_eq!(context(&table, "tooling")["crate"], serde_json::Value::Null, "a context with no crate");
    assert_eq!(ports(context(&table, "kernel")), [port("StoreFiles", "kernel")], "a port its [[port]] entry gives it");
    assert_eq!(
        ports(context(&table, "pages")),
        [port("PageUniverse", "pages"), port("StoreFiles", "kernel")],
        "the ports its `ports` key lists, each where its [[port]] entry defines it"
    );
    assert!(ports(context(&table, "tooling")).is_empty(), "a context with no ports");
    passes(t.check());
}

#[test]
fn a_port_a_context_lists_that_no_entry_declares_is_refused() {
    // A misspelt port name would otherwise reach the loop's table as a false fact.
    let t = Tree::plant("passing");
    t.edit(DECLARATION, PAGES_OWNS, &format!("{PAGES_OWNS}\nports = [\"StoreFile\"]"));
    t.track();
    refuses(t.check(), &["StoreFile"]);
}

#[test]
fn a_port_defined_in_a_context_the_declaration_does_not_hold_is_refused() {
    // A misspelt context would otherwise publish the port as defined outside every context.
    let t = Tree::plant("passing");
    t.edit(DECLARATION, "defined_in = \"kernel\"", "defined_in = \"kernal\"");
    t.track();
    refuses(t.check(), &["kernal"]);
}

#[test]
fn a_port_declared_twice_is_refused() {
    let t = Tree::plant("passing");
    t.append(DECLARATION, "[[port]]\nname = \"StoreFiles\"\ndefined_in = \"pages\"\nadapters = []\n");
    t.track();
    refuses(t.check(), &["StoreFiles"]);
}

#[test]
fn a_port_defined_outside_every_context_has_no_context_in_the_table() {
    // A port the binary only reaches outside itself (a notifier) is listed with no context that defines it.
    let t = Tree::plant("passing");
    t.edit(DECLARATION, PAGES_OWNS, &format!("{PAGES_OWNS}\nports = [\"Notifier\"]"));
    t.append(DECLARATION, "[[port]]\nname = \"Notifier\"\ndefined_in = \"outside the binary\"\nadapters = []\n");
    t.track();
    t.generate();
    let table = t.json(TABLE);
    assert_eq!(context(&table, "pages")["ports"], serde_json::json!([{ "name": "Notifier", "defined_in": null }]));
    passes(t.check());
}

#[test]
fn a_loop_table_stale_against_the_declarations_ports_is_drift() {
    // The kernel comes to define a second port: the table, derived before, has drifted.
    let t = Tree::plant("passing");
    t.generate();
    t.append(DECLARATION, "[[port]]\nname = \"Clock\"\ndefined_in = \"kernel\"\nadapters = []\n");
    t.track();
    crosses(t.check(), "A5", &[TABLE]);
    t.generate();
    assert_eq!(ports(context(&t.json(TABLE), "kernel")), [port("StoreFiles", "kernel"), port("Clock", "kernel")]);
    passes(t.check());
}

#[test]
fn a_published_part_outside_its_contexts_paths_fails() {
    // The cli names the kernel's refusal codes as its own published part.
    let t = Tree::plant("passing");
    t.edit(
        DECLARATION,
        CLI_PUBLISHED,
        &format!(
            "{CLI_PUBLISHED}\n  {{ part = \"refusal-codes\", paths = [\"crates/pinax-kernel/src/refusal.rs\"] }},"
        ),
    );
    t.generate();
    crosses(t.check(), "A1", &["cli", "crates/pinax-kernel/src/refusal.rs"]);
}

#[test]
fn a_published_glob_across_contexts_fails() {
    // A glob that reaches every crate's hook files is no one context's part.
    let t = Tree::plant("passing");
    t.edit(
        DECLARATION,
        CLI_PUBLISHED,
        &format!("{CLI_PUBLISHED}\n  {{ part = \"hook-protocol\", paths = [\"crates/*/src/hook.rs\"] }},"),
    );
    t.generate();
    crosses(t.check(), "A1", &["cli", "crates/*/src/hook.rs"]);
}

#[test]
fn a_published_glob_matching_another_contexts_file_fails() {
    // The cli claims crates/x/** (which holds nothing), so crates/*/src/lib.rs reads as one of its paths; the files
    // it matches are the kernel's, the pages' and the fs adapter's.
    let t = Tree::plant("passing");
    t.edit(DECLARATION, "paths = [\"crates/pinax-cli/**\"]", "paths = [\"crates/pinax-cli/**\", \"crates/x/**\"]");
    t.edit(
        DECLARATION,
        CLI_PUBLISHED,
        &format!("{CLI_PUBLISHED}\n  {{ part = \"hook-protocol\", paths = [\"crates/*/src/lib.rs\"] }},"),
    );
    t.generate();
    crosses(t.check(), "A1", &["cli", "crates/*/src/lib.rs", "outside its paths"]);
}

#[test]
fn a_published_path_that_is_not_a_glob_fails() {
    let t = Tree::plant("passing");
    t.edit(
        DECLARATION,
        CLI_PUBLISHED,
        &format!("{CLI_PUBLISHED}\n  {{ part = \"hook-protocol\", paths = [\"crates/pinax-cli/src/[hook.rs\"] }},"),
    );
    t.generate();
    crosses(t.check(), "A1", &["cli", "crates/pinax-cli/src/[hook.rs", "not a glob"]);
}

/// archcheck refused the declaration itself: exit 2, naming each of `names`.
#[track_caller]
fn refuses(run: Run, names: &[&str]) {
    let run = run.code(2);
    let said = said(&run);
    assert!(said.contains(DECLARATION), "expected the declaration named:\n{said}");
    for name in names {
        assert!(said.contains(name), "expected {name:?} named:\n{said}");
    }
}

#[test]
fn an_unknown_part_is_refused() {
    let t = Tree::plant("passing");
    t.edit(
        DECLARATION,
        CLI_PUBLISHED,
        &format!("{CLI_PUBLISHED}\n  {{ part = \"flags\", paths = [\"crates/pinax-cli/src/args.rs\"] }},"),
    );
    t.track();
    refuses(t.check(), &["flags"]);
}

#[test]
fn an_unknown_key_in_a_context_is_refused() {
    // A misspelt key would otherwise be dropped unread: here the cli's published parts, under a name nothing reads.
    let t = Tree::plant("passing");
    t.edit(DECLARATION, "published = [\n  { part = \"commands\"", "publishes = [\n  { part = \"commands\"");
    t.track();
    refuses(t.check(), &["publishes"]);
}

#[test]
fn a_glossary_that_is_no_file_fails() {
    let t = Tree::plant("passing");
    t.edit(
        DECLARATION,
        "glossary = \"docs/design/architecture/glossary.md\"",
        "glossary = \"docs/design/glossary.md\"",
    );
    t.generate();
    crosses(t.check(), "A1", &["docs/design/glossary.md"]);
}

#[test]
fn a_published_path_that_names_no_file_fails_once_its_crate_exists() {
    // The cli's arguments move to another module and the declaration is not told: the glossary gap would go quiet.
    let t = Tree::plant("passing");
    t.generate();
    t.s.write("crates/pinax-cli/src/flags.rs", &t.read("crates/pinax-cli/src/args.rs"));
    std::fs::remove_file(t.root().join("crates/pinax-cli/src/args.rs")).expect("args.rs removed");
    t.edit("crates/pinax-cli/src/main.rs", "mod args;", "mod flags;");
    t.edit("crates/pinax-cli/src/main.rs", "args::store()", "flags::store()");
    t.track();
    crosses(t.check(), "A1", &["cli", "crates/pinax-cli/src/args.rs", "names no file"]);
}

#[test]
fn a_published_path_of_a_crateless_context_that_names_no_file_fails() {
    // The docs context has no crate to wait for.
    let t = Tree::plant("passing");
    t.edit(
        DECLARATION,
        "paths = [\"docs/**\", \"README.md\", \"LICENSE\", \"AGENTS.md\", \"CLAUDE.md\", \"tmp/**\"]",
        "paths = [\"docs/**\", \"README.md\", \"LICENSE\", \"AGENTS.md\", \"CLAUDE.md\", \"tmp/**\"]\n\
         published = [{ part = \"files\", paths = [\"docs/manual.md\"] }]",
    );
    t.generate();
    crosses(t.check(), "A1", &["docs", "docs/manual.md", "names no file"]);
}

#[test]
fn a_published_path_is_a_note_while_its_crate_is_not_written() {
    // config declares a crate that does not exist yet: the path it publishes is a note, as an unused read is (D-004).
    let t = Tree::plant("passing");
    t.append(
        DECLARATION,
        &CRATELESS_CONTEXT.replace(
            "reads = []",
            "published = [{ part = \"files\", paths = [\"crates/pinax-config/src/local.rs\"] }]\nreads = []",
        ),
    );
    t.generate();
    let run = passes(t.check());
    let text = said(&run);
    assert!(
        text.contains("note:") && text.contains("crates/pinax-config/src/local.rs"),
        "expected a note naming the path:\n{text}"
    );
}

#[test]
fn a_published_path_is_a_note_while_the_surface_module_it_names_is_not_written() {
    // The kernel's surface declares a message module, not written yet: the path that publishes it is a note.
    let t = Tree::plant("passing");
    t.edit(
        DECLARATION,
        "surface = [\"date\", \"relpath\", \"store\"]",
        "surface = [\"date\", \"relpath\", \"store\", \"message\"]",
    );
    t.edit(
        DECLARATION,
        "published = [{ part = \"refusal-codes\", paths = [\"crates/pinax-kernel/src/refusal.rs\"] }]",
        "published = [{ part = \"refusal-codes\", paths = [\"crates/pinax-kernel/src/refusal.rs\"] },\n\
         { part = \"commands\", paths = [\"crates/pinax-kernel/src/message.rs\"] }]",
    );
    t.generate();
    let run = passes(t.check());
    let text = said(&run);
    assert!(
        text.contains("note:") && text.contains("crates/pinax-kernel/src/message.rs"),
        "expected a note naming the path:\n{text}"
    );
    // Once written, the module is held like any other: a path of it that names no file fails.
    t.s.write("crates/pinax-kernel/src/message.rs", "//! The commit message language.\n");
    t.track();
    t.edit(DECLARATION, "\"crates/pinax-kernel/src/message.rs\"", "\"crates/pinax-kernel/src/message/mod.rs\"");
    t.generate();
    crosses(t.check(), "A1", &["kernel", "crates/pinax-kernel/src/message/mod.rs", "names no file"]);
}

#[test]
fn a_hand_edited_generated_file_is_drift() {
    let t = Tree::plant("passing");
    t.generate();
    t.append("crates/pinax-kernel/clippy.toml", "# edited by hand\n");
    t.track();
    crosses(t.check(), "A5", &["crates/pinax-kernel/clippy.toml"]);
    t.generate();
    passes(t.check());
}

#[test]
fn the_bans_follow_the_declaration() {
    // pages comes to use the file system: its clippy.toml, generated from the old declaration, has drifted.
    let t = Tree::plant("passing");
    t.generate();
    t.edit(DECLARATION, PAGES_READS_AND_USES, &PAGES_READS_AND_USES.replace("uses = []", "uses = [\"file system\"]"));
    t.track();
    crosses(t.check(), "A5", &["crates/pinax-pages/clippy.toml"]);
    t.generate();
    passes(t.check());
}

#[test]
fn the_bans_leave_adapters_tooling_the_cli_and_the_tests_crate_their_own_io() {
    // The passing tree's fs adapter reads files, its cli reads argv and the environment and returns an ExitCode,
    // its tests crate makes directories, spawns the binary and reads the environment, and its tooling crates read
    // files and spawn processes: clippy, with the generated files in place, finds nothing.
    let t = Tree::plant("passing");
    t.generate();
    let run = t.clippy(&["--workspace", "--all-targets"]);
    assert_eq!(run.code, 0, "expected clippy to pass on the passing tree:\n{}", said(&run));
}

// ---------------------------------------------------------------- the bans (A5): planted I/O

#[test]
fn io_outside_an_adapter_is_banned() {
    let t = Tree::plant("io-outside-an-adapter");
    t.generate();
    assert!(t.exists("crates/pinax-pages/clippy.toml"), "expected pages' clippy.toml generated");
    let run = t.clippy(&["-p", "pinax-pages", "--all-targets"]);
    banned(
        run,
        &[
            "std::fs::read_to_string",
            "std::process::Command",
            "std::net::TcpStream",
            "std::env::var",
            "SystemTime::now",
            "Instant::now",
            "std::thread::sleep",
        ],
    );
}

#[test]
fn a_context_that_uses_the_file_system_may_reach_it_and_nothing_else() {
    // The bans follow `uses`: declared to use the file system, pages may read files, and is still banned the rest.
    let t = Tree::plant("io-outside-an-adapter");
    t.edit(DECLARATION, PAGES_READS_AND_USES, &PAGES_READS_AND_USES.replace("uses = []", "uses = [\"file system\"]"));
    t.generate();
    let run = t.clippy(&["-p", "pinax-pages", "--all-targets"]);
    let text = said(&run);
    assert!(!text.contains("std::fs::read_to_string"), "pages uses the file system, yet std::fs is banned:\n{text}");
    banned(run, &["std::process::Command", "std::thread::sleep"]);
}

#[test]
fn sleep_in_a_test_is_banned() {
    let t = Tree::plant("sleep-in-a-test");
    t.generate();
    assert!(t.exists("tests/clippy.toml"), "expected the tests crate's clippy.toml generated");
    let run = t.clippy(&["-p", "pinax-spec", "--all-targets"]);
    banned(run, &["std::thread::sleep", "Instant::now"]);
}

// ---------------------------------------------------------------- A1: every path in exactly one context

#[test]
fn code_outside_every_context_fails() {
    let t = Tree::plant("code-outside-every-context");
    t.generate();
    crosses(t.check(), "A1", &["src/stray.rs"]);
}

#[test]
fn a_path_in_two_contexts_fails() {
    // README.md is the docs context's; the tooling context claims it too.
    let t = Tree::plant("passing");
    t.generate();
    t.edit(DECLARATION, "paths = [\"Cargo.toml\", ", "paths = [\"README.md\", \"Cargo.toml\", ");
    t.track();
    crosses(t.check(), "A1", &["README.md", "docs", "tooling"]);
}

// ---------------------------------------------------------------- A1: each decision record's number its own

/// Where the planted trees keep their decision records.
const DECISIONS: &str = "docs/design/decisions";

impl Tree {
    /// The tree committed and its commit made the base a branch's records are held against (`origin/main`).
    fn based(&self) {
        self.track();
        self.s.git(&["commit", "-q", "-m", "base"]).ok();
        self.s.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]).ok();
    }
}

#[test]
fn a_decision_record_whose_number_the_base_holds_in_another_file_fails() {
    let t = Tree::plant("passing");
    t.generate();
    t.s.write(&format!("{DECISIONS}/d-001-the-first.md"), "# D-001: the first\n");
    t.based();
    // The base checked against itself finds nothing.
    passes(t.check());
    // A branch takes the number the base already holds, in a record of its own.
    t.s.write(&format!("{DECISIONS}/d-001-another-lane.md"), "# D-001: another lane\n");
    t.track();
    crosses(
        t.check(),
        "A1",
        &[
            "docs/design/decisions/d-001-another-lane.md takes D-001",
            "origin/main already holds in docs/design/decisions/d-001-the-first.md",
        ],
    );
}

#[test]
fn two_decision_records_of_the_tree_with_one_number_fail() {
    let t = Tree::plant("passing");
    t.generate();
    t.s.write(&format!("{DECISIONS}/d-002-one.md"), "# D-002: one\n");
    t.s.write(&format!("{DECISIONS}/d-002-two.md"), "# D-002: two\n");
    t.track();
    crosses(t.check(), "A1", &["D-002", "d-002-one.md", "d-002-two.md"]);
}

#[test]
fn with_no_base_to_read_the_numbers_are_a_note() {
    // A clone with no origin/main (CI's shallow checkout of a pull request): nothing to compare, nothing failed.
    let t = Tree::plant("passing");
    t.generate();
    t.s.write(&format!("{DECISIONS}/d-003-alone.md"), "# D-003: alone\n");
    t.track();
    let run = passes(t.check());
    let said = said(&run);
    assert!(said.contains("note: the decision records' numbers were not compared with origin/main"), "{said}");
}

// ---------------------------------------------------------------- A2: dependencies and reads (D-004)

#[test]
fn an_undeclared_read_fails() {
    // The fs adapter depends on pinax-pages, which its reads do not name; every declared crate exists.
    let t = Tree::plant("undeclared-read");
    t.generate();
    crosses(t.check(), "A2", &["fs", "pages"]);
}

#[test]
fn an_undeclared_read_fails_while_building_too() {
    // With a declared crate missing, A2 still refuses a dependency the reads do not name ("nothing more").
    let t = Tree::plant("undeclared-read");
    t.append(DECLARATION, CRATELESS_CONTEXT);
    t.generate();
    crosses(t.check(), "A2", &["fs", "pages"]);
}

#[test]
fn an_unused_read_while_building_passes_with_a_note() {
    // pages reads config, whose crate does not exist yet: a note, not a failure.
    let t = Tree::plant("unused-read-while-building");
    assert!(!t.exists("crates/pinax-config"), "the fixture's config crate must be missing");
    t.generate();
    let run = passes(t.check());
    let text = said(&run);
    assert!(text.to_lowercase().contains("note"), "expected a note for the unused read:\n{text}");
    assert!(text.contains("pages") && text.contains("config"), "expected the note to name pages and config:\n{text}");
}

#[test]
fn an_unused_read_with_every_crate_present_but_no_parity_declared_passes_with_a_note() {
    // Every declared crate exists, but the project does not declare parity: the read is still a note (D-025).
    let t = Tree::plant("unused-read-at-parity");
    t.edit(DECLARATION, "parity = true\n", "");
    t.generate();
    let run = passes(t.check());
    assert!(said(&run).contains("A2 pages"), "expected the note to name pages:\n{}", said(&run));
}

#[test]
fn an_unused_read_at_parity_fails() {
    // The same read with every declared crate present and parity declared: "nothing less" holds again.
    let t = Tree::plant("unused-read-at-parity");
    assert!(t.exists("crates/pinax-config/Cargo.toml"), "the fixture's config crate must be present");
    t.generate();
    crosses(t.check(), "A2", &["pages", "config"]);
}

// ---------------------------------------------------------------- A3: imports through declared surfaces

#[test]
fn an_import_past_the_public_surface_fails() {
    // pages imports pinax_kernel::relpath (a kernel surface module its reads do not name, inside a grouped use), and
    // the cli imports pinax_pages::internal (public to Rust, but not in pages' surface).
    let t = Tree::plant("past-the-public-surface");
    t.generate();
    crosses(t.check(), "A3", &["relpath", "internal"]);
}

// ---------------------------------------------------------------- A4: no domain crate on an adapter

#[test]
fn a_domain_crate_on_an_adapter_fails() {
    // pages declares the read of fs and depends on it: A2 holds, A4 does not.
    let t = Tree::plant("domain-depends-on-adapter");
    t.generate();
    crosses(t.check(), "A4", &["pages", "fs"]);
}

// ---------------------------------------------------------------- the checkout itself

#[test]
fn the_checkout_passes() {
    let s = Sandbox::new();
    passes(s.tool_in(&archcheck(), &checkout(), &[]));
}

#[test]
fn the_checkouts_table_names_each_contexts_published_parts() {
    // The parts the build loop's glossary gap reads, each from the context that owns it (S16 AC12), including the
    // machine's local.toml, which the loop's old copy missed.
    let root = checkout();
    let text = std::fs::read_to_string(root.join(TABLE)).unwrap_or_else(|e| panic!("expected {TABLE} generated: {e}"));
    let table: serde_json::Value =
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{TABLE} is not JSON ({e}):\n{text}"));
    assert_eq!(table["glossary"], "docs/design/architecture/glossary.md");
    let has = |id: &str, part: &str, path: &str| {
        let (_, paths) = published(context(&table, id), part);
        assert!(paths.iter().any(|p| p == path), "expected {id} to publish {path} as {part}: {paths:?}");
    };
    has("cli", "commands", "crates/pinax-cli/src/args.rs");
    has("cli", "exit-statuses", "crates/pinax-cli/src/main.rs");
    has("kernel", "refusal-codes", "crates/pinax-kernel/src/refusal.rs");
    has("config", "files", "crates/pinax-config/src/local.rs");
    has("fs", "files", "crates/pinax-fs/src/machine.rs");
    has("lifecycle", "files", "crates/pinax-lifecycle/**");
    has("views", "contracts", "crates/pinax-views/**");
    has("commits", "hook-protocol", "crates/pinax-commits/**");
    has("clock", "test-seam", "crates/pinax-clock/src/fixed.rs");
    // Each context's crate and its ports (S16 AC43): the gate lists History, which the activity context defines.
    assert_eq!(context(&table, "kernel")["crate"], "crates/pinax-kernel");
    assert!(
        ports(context(&table, "kernel")).contains(&port("Clock", "kernel")),
        "the kernel's ports come from [[port]]"
    );
    assert!(ports(context(&table, "gate")).contains(&port("History", "activity")), "a port defined in another context");
    assert!(ports(context(&table, "pages")).contains(&port("PageUniverse", "pages")));
    // The contexts whose crates are still to come own store files the glossary pins too (Store format v23): the
    // frontmatter grammar, buckets and .gitkeep text, the pinax markers and generated files, raw/inbox and log.md,
    // workspaces.md, meetings.md.
    has("pages", "files", "crates/pinax-pages/src/frontmatter.rs");
    has("links", "files", "crates/pinax-links/src/region.rs");
    has("capture", "files", "crates/pinax-capture/src/log.rs");
    has("workspaces", "files", "crates/pinax-workspaces/src/file.rs");
    has("meetings", "files", "crates/pinax-meetings/src/generated.rs");
    // Every other fact the glossary pins, from the context that owns it (S16 AC14), an adapter's included: the commit
    // message language and the gate's mark, the check's exit status, the activity, notify and unlock state files, the
    // --json shapes that are not contracts, the version line, and the environment variables.
    has("kernel", "messages", "crates/pinax-kernel/src/message.rs");
    has("gate", "messages", "crates/pinax-gate/src/push.rs");
    has("gate", "exit-statuses", "crates/pinax-gate/src/verdict.rs");
    has("activity", "files", "crates/pinax-activity/src/clock.rs");
    has("git", "files", "crates/pinax-git/src/activity_cache.rs");
    has("fs", "files", "crates/pinax-fs/src/ledger.rs");
    has("gitcrypt", "files", "crates/pinax-gitcrypt/src/cli.rs");
    has("pages", "output", "crates/pinax-pages/src/query.rs");
    has("workspaces", "output", "crates/pinax-workspaces/src/claims.rs");
    has("encryption", "output", "crates/pinax-encryption/src/state.rs");
    has("encryption", "refusal-codes", "crates/pinax-encryption/src/refusal.rs");
    has("config", "output", "crates/pinax-config/src/validate.rs");
    has("cli", "output", "crates/pinax-cli/src/cmd/config.rs");
    has("links", "output", "crates/pinax-links/src/lint.rs");
    has("views", "output", "crates/pinax-views/src/review.rs");
    has("activity", "output", "crates/pinax-activity/src/clock.rs");
    has("lifecycle", "output", "crates/pinax-lifecycle/src/version.rs");
    has("cli", "environment", "crates/pinax-cli/src/root.rs");
    has("exec", "environment", "crates/pinax-exec/src/tool.rs");
    has("commits", "environment", "crates/pinax-commits/src/post_commit.rs");
    // And every part of the published language has a context that publishes it.
    for (part, what) in parts(&table) {
        let publishers: Vec<&str> = table["contexts"]
            .as_array()
            .map(|all| {
                all.iter()
                    .filter(|c| c["published"].as_array().is_some_and(|rows| rows.iter().any(|r| r["part"] == part)))
                    .filter_map(|c| c["id"].as_str())
                    .collect()
            })
            .unwrap_or_default();
        assert!(!publishers.is_empty(), "expected a context to publish {part} ({what})");
    }
}

#[test]
fn the_checkouts_generated_files_ban_what_the_story_names() {
    let root = checkout();
    let read =
        |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("expected {rel} generated: {e}"));
    let has = |rel: &str, text: &str, paths: &[&str]| {
        for path in paths {
            assert!(text.contains(path), "expected {rel} to ban {path}:\n{text}");
        }
    };

    let kernel = read("crates/pinax-kernel/clippy.toml");
    has(
        "crates/pinax-kernel/clippy.toml",
        &kernel,
        &[
            "std::fs::",
            "std::process::Command",
            "std::net::",
            "std::env::",
            "SystemTime::now",
            "Instant::now",
            "std::thread::sleep",
            // The workspace's date library's now() functions: the third-party real clock.
            "jiff::Timestamp::now",
            "jiff::Zoned::now",
        ],
    );

    // The cli uses no file system: the guard's store_key reaches it through the fs adapter, and canonicalize is banned.
    let cli = read("crates/pinax-cli/clippy.toml");
    has(
        "crates/pinax-cli/clippy.toml",
        &cli,
        &["std::fs::canonicalize", "std::process::Command", "SystemTime::now", "std::thread::sleep"],
    );

    let tests = read("tests/clippy.toml");
    has("tests/clippy.toml", &tests, &["std::thread::sleep", "SystemTime::now", "Instant::now"]);

    assert!(root.join("crates/pinax-fs/Cargo.toml").is_file(), "expected the fs adapter crate (store_key's home)");
    for rel in [
        "crates/pinax-fs/clippy.toml",
        "crates/pinax-clock/clippy.toml",
        "xtask/clippy.toml",
        "tools/archcheck/clippy.toml",
    ] {
        assert!(!root.join(rel).exists(), "expected no {rel}: adapters and tooling crates get none");
    }
}
