use std::path::{Path, PathBuf};

use pinax_spec::{Run, Sandbox, archcheck, checkout, golden};

struct Tree {
    s: Sandbox,
}

const GENERATED: [&str; 4] = [
    "crates/pinax-kernel/clippy.toml",
    "crates/pinax-pages/clippy.toml",
    "crates/pinax-cli/clippy.toml",
    "tests/clippy.toml",
];

const NOT_GENERATED: [&str; 3] = ["crates/pinax-fs/clippy.toml", "xtask/clippy.toml", "tools/probe/clippy.toml"];

const DECLARATION: &str = "docs/design/architecture/architecture.toml";

const TABLE: &str = ".claude/skills/pinax/loop/declaration.json";

const CLI_PUBLISHED: &str = "{ part = \"exit-statuses\", paths = [\"crates/pinax-cli/src/main.rs\"] },";

const PAGES_READS_AND_USES: &str = "reads = [{ context = \"kernel\", surface = [\"date\"] }]\nuses = []";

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
    fn plant(name: &str) -> Tree {
        let s = Sandbox::new();
        s.plant(&format!("archcheck/{name}"));
        s.git(&["init", "-q"]).ok();
        let tree = Tree { s };
        tree.track();
        tree
    }

    fn track(&self) {
        self.s.git(&["add", "-A"]).ok();
    }

    fn root(&self) -> PathBuf {
        self.s.store()
    }

    fn check(&self) -> Run {
        self.s.tool_in(&archcheck(), &self.root(), &[])
    }

    fn generate(&self) {
        self.s.tool_in(&archcheck(), &self.root(), &["--write"]);
        self.track();
    }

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

    #[track_caller]
    fn json(&self, rel: &str) -> serde_json::Value {
        let text = self.read(rel);
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{rel} is not JSON ({e}):\n{text}"))
    }

    #[track_caller]
    fn edit(&self, rel: &str, from: &str, to: &str) {
        let text = self.read(rel);
        assert_eq!(text.matches(from).count(), 1, "{rel} holds {from:?} once:\n{text}");
        self.s.write(rel, &text.replacen(from, to, 1));
    }

    fn append(&self, rel: &str, more: &str) {
        let text = self.read(rel);
        self.s.write(rel, &format!("{text}{more}"));
    }
}

fn said(run: &Run) -> String {
    format!("{}{}", run.stdout, run.stderr)
}

#[track_caller]
fn passes(run: Run) -> Run {
    run.ok()
}

#[track_caller]
fn crosses(run: Run, rule: &str, names: &[&str]) {
    let run = run.code(1);
    let said = said(&run);
    assert!(said.contains(rule), "expected the rule {rule} named:\n{said}");
    for name in names {
        assert!(said.contains(name), "expected {name:?} named with {rule}:\n{said}");
    }
}

#[track_caller]
fn banned(run: Run, paths: &[&str]) {
    let said = said(&run);
    assert_ne!(run.code, 0, "expected clippy to fail on a banned call:\n{said}");
    assert!(said.contains("disallowed"), "expected clippy's disallowed-methods/types to fire:\n{said}");
    for path in paths {
        assert!(said.contains(path), "expected {path} banned:\n{said}");
    }
}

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
    let t = Tree::plant("passing");
    crosses(t.check(), "A5", &["crates/pinax-kernel/clippy.toml", "tests/clippy.toml", TABLE]);
    t.generate();
    passes(t.check());
}

#[track_caller]
fn context<'a>(table: &'a serde_json::Value, id: &str) -> &'a serde_json::Value {
    table["contexts"]
        .as_array()
        .and_then(|all| all.iter().find(|c| c["id"] == id))
        .unwrap_or_else(|| panic!("expected the context {id} in the table:\n{table:#}"))
}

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

fn port(name: &str, at: &str) -> (String, String) {
    (name.to_owned(), at.to_owned())
}

const PAGES_OWNS: &str = "owns = [\"page schema\"]";

#[test]
fn the_loops_table_gives_each_contexts_crate_and_its_ports() {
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
    let t = Tree::plant("passing");
    t.edit(DECLARATION, PAGES_OWNS, &format!("{PAGES_OWNS}\nports = [\"StoreFile\"]"));
    t.track();
    refuses(t.check(), &["StoreFile"]);
}

#[test]
fn a_port_defined_in_a_context_the_declaration_does_not_hold_is_refused() {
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
    let t = Tree::plant("passing");
    t.generate();
    let run = t.clippy(&["--workspace", "--all-targets"]);
    assert_eq!(run.code, 0, "expected clippy to pass on the passing tree:\n{}", said(&run));
}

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

const LOOKS_ONCE: [&str; 4] = ["eval", "text", "leaves", "history"];

const SENT_TO_WHATEVER_HAS_THE_FOCUS: [&str; 3] = ["press", "holds", "lets_go"];

fn a_harness_with_a_client() -> String {
    let all = [&["shows"], &LOOKS_ONCE[..], &SENT_TO_WHATEVER_HAS_THE_FOCUS].concat();
    let methods: String = all.iter().map(|name| format!("    pub fn {name}(&mut self, _said: &str) {{}}\n")).collect();
    format!("pub struct Client;\n\nimpl Client {{\n{methods}}}\n")
}

fn a_test_of_the_page(does: &str) -> String {
    format!(
        "use pinax_spec::Client;\n\n#[test]\nfn the_page_is_as_wanted() {{\n    let mut client = Client;\n{does}\n}}\n"
    )
}

#[test]
fn ac200c_a_test_that_reads_the_page_at_one_instant_or_sends_a_key_that_names_nothing_is_refused() {
    let t = Tree::plant("sleep-in-a-test");
    t.s.write("tests/src/lib.rs", &a_harness_with_a_client());
    t.s.write("tests/tests/smoke.rs", "");
    t.s.write("tests/tests/slow.rs", &a_test_of_the_page("    client.shows(\"Saved\");"));
    t.generate();
    let clippy = || t.clippy(&["-p", "pinax-spec", "--all-targets"]);
    let run = clippy();
    assert_eq!(run.code, 0, "expected a check that waits to pass:\n{}", said(&run));

    let looks = LOOKS_ONCE.map(|name| (name, &["waits", "`has`", "`waits_for`"][..]));
    let keys = SENT_TO_WHATEVER_HAS_THE_FOCUS.map(|name| (name, &["names nothing", "`press_on`", "`type_on`"][..]));
    for (name, instead) in looks.into_iter().chain(keys) {
        let (does, names) = (format!("    client.{name}(\"a word\");"), format!("pinax_spec::Client::{name}"));
        t.s.write("tests/tests/slow.rs", &a_test_of_the_page(&does));
        let run = clippy();
        let text = said(&run);
        banned(run, &[&names]);
        let reason =
            text.lines().find(|line| line.contains("= note: ") && instead.iter().all(|word| line.contains(word)));
        assert!(reason.is_some(), "expected the reason of {names}, with what to write instead:\n{text}");

        let allowed = format!(
            "    #[expect(clippy::disallowed_methods, reason = \"one instant is meant\")]\n    {{\n{does}\n    }}"
        );
        t.s.write("tests/tests/slow.rs", &a_test_of_the_page(&allowed));
        let run = clippy();
        assert_eq!(run.code, 0, "expected {names} allowed once, where the place says why:\n{}", said(&run));
    }
}

#[test]
fn code_outside_every_context_fails() {
    let t = Tree::plant("code-outside-every-context");
    t.generate();
    crosses(t.check(), "A1", &["src/stray.rs"]);
}

#[test]
fn a_path_in_two_contexts_fails() {
    let t = Tree::plant("passing");
    t.generate();
    t.edit(DECLARATION, "paths = [\"Cargo.toml\", ", "paths = [\"README.md\", \"Cargo.toml\", ");
    t.track();
    crosses(t.check(), "A1", &["README.md", "docs", "tooling"]);
}

const DECISIONS: &str = "docs/design/decisions";

impl Tree {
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
    passes(t.check());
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
    let t = Tree::plant("passing");
    t.generate();
    t.s.write(&format!("{DECISIONS}/d-003-alone.md"), "# D-003: alone\n");
    t.track();
    let run = passes(t.check());
    let said = said(&run);
    assert!(said.contains("note: the decision records' numbers were not compared with origin/main"), "{said}");
}

#[test]
fn an_undeclared_read_fails() {
    let t = Tree::plant("undeclared-read");
    t.generate();
    crosses(t.check(), "A2", &["fs", "pages"]);
}

#[test]
fn an_undeclared_read_fails_while_building_too() {
    let t = Tree::plant("undeclared-read");
    t.append(DECLARATION, CRATELESS_CONTEXT);
    t.generate();
    crosses(t.check(), "A2", &["fs", "pages"]);
}

#[test]
fn ac119e_an_unused_read_is_refused_while_a_declared_crate_is_missing_too() {
    let t = Tree::plant("unused-read");
    std::fs::remove_dir_all(t.root().join("crates/pinax-config")).expect("setting up the test: the config crate gone");
    t.edit("crates/pinax-cli/Cargo.toml", "pinax-config = { path = \"../pinax-config\" }\n", "");
    t.track();
    t.generate();
    let run = t.check();
    assert!(!said(&run).lines().any(|l| l.contains("note") && l.contains("reads")), "never a note:\n{}", said(&run));
    crosses(run, "A2", &["pages", "config"]);
}

#[test]
fn ac119e_no_key_of_the_declaration_makes_an_unused_read_a_note() {
    let t = Tree::plant("unused-read");
    t.edit(DECLARATION, "[project]\n", "[project]\nparity = false\n");
    t.generate();
    let run = t.check();
    assert_eq!(run.code, 1, "{}", said(&run));
    assert!(!said(&run).lines().any(|l| l.contains("note") && l.contains("reads")), "never a note:\n{}", said(&run));
}

#[test]
fn ac119e_the_checkout_s_declaration_says_neither_parity_nor_what_it_adopts() {
    let text = std::fs::read_to_string(checkout().join(DECLARATION)).expect("the declaration reads");
    for key in ["parity", "adopts"] {
        assert!(!text.lines().any(|l| l.split('=').next().is_some_and(|k| k.trim() == key)), "{key} is declared");
    }
}

#[test]
fn ac119e_an_unused_read_is_refused() {
    let t = Tree::plant("unused-read");
    assert!(t.exists("crates/pinax-config/Cargo.toml"), "the fixture's config crate must be present");
    t.generate();
    crosses(t.check(), "A2", &["pages", "config"]);
}

#[test]
fn an_import_past_the_public_surface_fails() {
    let t = Tree::plant("past-the-public-surface");
    t.generate();
    crosses(t.check(), "A3", &["relpath", "internal"]);
}

#[test]
fn a_domain_crate_on_an_adapter_fails() {
    let t = Tree::plant("domain-depends-on-adapter");
    t.generate();
    crosses(t.check(), "A4", &["pages", "fs"]);
}

#[test]
fn the_checkouts_table_names_each_contexts_published_parts() {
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
    assert_eq!(context(&table, "kernel")["crate"], "crates/pinax-kernel");
    assert!(
        ports(context(&table, "kernel")).contains(&port("Clock", "kernel")),
        "the kernel's ports come from [[port]]"
    );
    assert!(ports(context(&table, "gate")).contains(&port("History", "activity")), "a port defined in another context");
    assert!(ports(context(&table, "pages")).contains(&port("PageUniverse", "pages")));
    has("pages", "files", "crates/pinax-pages/src/frontmatter.rs");
    has("links", "files", "crates/pinax-links/src/region.rs");
    has("capture", "files", "crates/pinax-capture/src/log.rs");
    has("workspaces", "files", "crates/pinax-workspaces/src/file.rs");
    has("meetings", "files", "crates/pinax-meetings/src/generated.rs");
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
            "jiff::Timestamp::now",
            "jiff::Zoned::now",
        ],
    );

    let cli = read("crates/pinax-cli/clippy.toml");
    has(
        "crates/pinax-cli/clippy.toml",
        &cli,
        &["std::fs::canonicalize", "std::process::Command", "SystemTime::now", "std::thread::sleep"],
    );

    let tests = read("tests/clippy.toml");
    has("tests/clippy.toml", &tests, &["std::thread::sleep", "SystemTime::now", "Instant::now"]);
    for name in LOOKS_ONCE.iter().chain(&SENT_TO_WHATEVER_HAS_THE_FOCUS) {
        has("tests/clippy.toml", &tests, &[&format!("\"pinax_spec::Client::{name}\"")]);
    }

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

#[test]
fn ac182d_the_declaration_holds_tasks_and_no_promises_and_nothing_of_the_old_program() {
    let file = checkout().join("docs/design/architecture/architecture.toml");
    let text = std::fs::read_to_string(&file).expect("the declaration reads");
    let contexts: Vec<&str> = text.split("\n[[").filter(|part| part.starts_with("context]]")).collect();
    let named = |id: &str| contexts.iter().find(|part| part.contains(&format!("\nid = \"{id}\"\n"))).copied();
    assert!(!text.to_lowercase().contains("\"promises"), "no context Promises");
    assert!(named("tasks").is_some_and(|tasks| tasks.contains("\nname = \"Tasks\"\n")), "the context Tasks");
    let left: Vec<&str> = text.lines().filter(|line| line.to_lowercase().contains("dstask")).collect();
    assert!(left.is_empty(), "{left:?}");
}

const READS_THE_DATE: &str = "reads = [{ context = \"kernel\", surface = [\"date\"] }]";

const READS_THE_PATH_TOO: &str = "reads = [{ context = \"kernel\", surface = [\"date\", \"relpath\"] }]";

const USES_THE_PATH: &str = "pinax_kernel::relpath::RelPath(\"boat.md\".to_owned())";

#[test]
fn ac214a_a_module_a_context_reads_and_no_file_of_its_crate_imports_is_refused_whoever_else_imports_it() {
    for unused in ["relpath", "store"] {
        let t = Tree::plant("passing");
        let reads = format!("reads = [{{ context = \"kernel\", surface = [\"date\", \"{unused}\"] }}]");
        t.edit(DECLARATION, READS_THE_DATE, &reads);
        t.generate();
        let run = t.check();
        let said = said(&run);
        crosses(run, "A3", &["pages", &format!("kernel::{unused}")]);
        for used in ["fs reads", "kernel::date"] {
            assert!(!said.contains(used), "expected {unused} alone named, and pages alone:\n{said}");
        }
    }
}

#[test]
fn ac214a_a_module_a_test_alone_imports_is_used() {
    let places = [
        ("crates/pinax-pages/tests/paths.rs", format!("#[test]\nfn a_path() {{\n    let _ = {USES_THE_PATH};\n}}\n")),
        (
            "crates/pinax-pages/src/internal.rs",
            format!(
                "#[cfg(test)]\nmod tests {{\n    #[test]\n    fn a_path() {{\n        let _ = {USES_THE_PATH};\n    }}\n}}\n"
            ),
        ),
    ];
    for (file, text) in places {
        let t = Tree::plant("passing");
        t.edit(DECLARATION, READS_THE_DATE, READS_THE_PATH_TOO);
        t.s.write(file, &text);
        t.generate();
        passes(t.check());
    }
}

#[test]
fn ac214a_a_read_of_or_by_a_context_with_no_crate_is_not_asked_about() {
    let t = Tree::plant("passing");
    t.edit(
        DECLARATION,
        "paths = [\"tests/**\"]\nreads = []",
        "paths = [\"tests/**\"]\nsurface = [\"built\"]\nreads = [{ context = \"kernel\", surface = [\"relpath\"] }]",
    );
    t.edit(
        DECLARATION,
        "reads = [{ context = \"kernel\", surface = [\"store\"] }]",
        "reads = [{ context = \"kernel\", surface = [\"store\"] }, { context = \"acceptance\", surface = [\"built\"] }]",
    );
    t.generate();
    passes(t.check());
}

const LONG: &str = "too_many_lines";

const LIMIT: &str = "too-many-lines-threshold = 150";

fn a_function(name: &str, lines: usize) -> String {
    let body = "    let _ = std::hint::black_box(1);\n".repeat(lines);
    format!("fn {name}() {{\n{body}}}\n")
}

fn lines_of_the_checkout(file: &str, holding: &str) -> String {
    let text = std::fs::read_to_string(checkout().join(file)).unwrap_or_else(|e| panic!("reading {file}: {e}"));
    text.lines().filter(|line| line.contains(holding)).map(|line| format!("{line}\n")).collect()
}

fn a_tree_with_the_checkout_s_lints() -> Tree {
    let t = Tree::plant("passing");
    t.append("Cargo.toml", &format!("\n[workspace.lints.clippy]\n{}", lines_of_the_checkout("Cargo.toml", LONG)));
    for package in ["crates/pinax-kernel", "crates/pinax-pages", "crates/pinax-fs", "tools/probe", "tests"] {
        t.append(&format!("{package}/Cargo.toml"), "\n[lints]\nworkspace = true\n");
    }
    t.s.write("crates/pinax-pages/tests/walk.rs", "");
    for (root, of) in [
        ("crates/pinax-pages/src/lib.rs", "crates/pinax-pages/src/lib.rs"),
        ("crates/pinax-pages/tests/walk.rs", "crates/pinax-pages/tests/fields.rs"),
        ("crates/pinax-fs/src/lib.rs", "crates/pinax-fs/src/lib.rs"),
        ("tools/probe/src/main.rs", "tools/archcheck/src/main.rs"),
        ("tests/tests/smoke.rs", "tests/spec.rs"),
    ] {
        let text: String = t.read(root).lines().filter(|l| !l.starts_with("//!")).map(|l| format!("{l}\n")).collect();
        t.s.write(root, &format!("{}{text}", lines_of_the_checkout(of, LONG)));
    }
    t.generate();
    t
}

#[test]
fn ac214c_a_function_of_the_product_over_the_limit_is_refused_in_a_context_an_adapter_and_a_tool_alike() {
    let t = a_tree_with_the_checkout_s_lints();
    for (package, file) in [
        ("pinax-pages", "crates/pinax-pages/src/page.rs"),
        ("pinax-fs", "crates/pinax-fs/src/store.rs"),
        ("probe", "tools/probe/src/main.rs"),
    ] {
        t.append(file, &format!("\npub {}", a_function("goes_on", 151)));
        let run = t.clippy(&["-p", package, "--all-targets"]);
        let said = said(&run);
        assert_ne!(run.code, 0, "expected {package}'s long function refused:\n{said}");
        for name in [file, "too many lines", "(151/150)"] {
            assert!(said.contains(name), "expected {name:?} of {package}'s long function:\n{said}");
        }
    }
}

#[test]
fn ac214c_a_function_under_the_limit_passes_and_a_long_test_does_in_every_crate() {
    let t = a_tree_with_the_checkout_s_lints();
    for file in ["crates/pinax-pages/src/page.rs", "crates/pinax-fs/src/store.rs"] {
        let test = a_function("a_walk", 160).replace('\n', "\n    ");
        t.append(
            file,
            &format!(
                "\npub {}\n#[cfg(test)]\nmod tests {{\n    #[test]\n    {}\n}}\n",
                a_function("goes_on", 120),
                test.trim_end()
            ),
        );
    }
    for file in ["tests/tests/smoke.rs", "crates/pinax-pages/tests/walk.rs", "tools/probe/src/main.rs"] {
        t.append(file, &format!("\n#[test]\n{}", a_function("a_walk", 160)));
    }
    let run = t.clippy(&["--workspace", "--all-targets"]);
    assert_eq!(run.code, 0, "expected 120 lines, and a test of 160, to pass:\n{}", said(&run));
}

#[test]
fn ac214c_every_generated_file_holds_the_one_limit_and_the_root_s_holds_no_ban() {
    let t = Tree::plant("passing");
    t.generate();
    let read = |root: &Path| std::fs::read_to_string(root.join("clippy.toml")).unwrap_or_default();
    for (whose, text) in [("the tree's", read(&t.root())), ("the checkout's", read(&checkout()))] {
        assert!(text.lines().any(|line| line == LIMIT), "expected {whose} root clippy.toml to hold the limit:\n{text}");
        assert!(
            !text.contains("disallowed"),
            "expected no ban in {whose} root clippy.toml, which the adapters read:\n{text}"
        );
    }
    for rel in GENERATED {
        let text = t.read(rel);
        assert!(text.lines().any(|line| line == LIMIT), "expected {rel} to hold the limit:\n{text}");
        assert!(text.contains("disallowed-methods"), "expected {rel} to keep its bans:\n{text}");
    }
    t.append("clippy.toml", "# edited by hand\n");
    t.track();
    crosses(t.check(), "A5", &["clippy.toml: differs"]);
}

fn bans(text: &str) -> Vec<&str> {
    text.lines().filter(|line| line.starts_with("    { path = ")).collect()
}

#[test]
fn ac214c_the_limit_lifts_no_ban_of_a_crate() {
    let root = checkout();
    let read = |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("reading {rel}: {e}"));
    let kernel = read("crates/pinax-kernel/clippy.toml");
    let settled = |text: &str| text.lines().skip_while(|line| line.starts_with('#')).collect::<Vec<_>>().join("\n");
    golden("bans", &settled(&kernel));
    let mut others = 0;
    for entry in std::fs::read_dir(root.join("crates")).expect("the crates") {
        let file = entry.expect("a crate").path().join("clippy.toml");
        let Ok(text) = std::fs::read_to_string(&file) else { continue };
        others += 1;
        if text.contains("which uses nothing:") {
            assert_eq!(settled(&text), settled(&kernel), "{} bans what the kernel's does", file.display());
            continue;
        }
        let given: Vec<&str> = bans(&kernel).into_iter().filter(|ban| !bans(&text).contains(ban)).collect();
        let is_the_command_line_s = |ban: &&str| ban.contains("\"std::env::") || ban.contains("\"rpassword::");
        assert!(given.iter().all(is_the_command_line_s), "{} lifts more: {given:#?}", file.display());
    }
    assert!(others > 10, "expected the crates' files read: {others}");
}

#[test]
fn ac214c_every_crate_takes_the_limit_and_lets_off_its_tests_alone() {
    let root = checkout();
    let mut wrong = Vec::new();
    let mut packages = 0;
    for top in ["crates", "tools", "xtask"] {
        let sources: Vec<PathBuf> = walkdir::WalkDir::new(root.join(top))
            .into_iter()
            .map(|entry| entry.expect("a file of the checkout").into_path())
            .collect();
        for manifest in sources.iter().filter(|p| p.ends_with("Cargo.toml")) {
            let text = std::fs::read_to_string(manifest).expect("a manifest reads");
            packages += 1;
            if !text.contains("[lints]\nworkspace = true") {
                wrong.push(format!("{}: takes no lint of the workspace", manifest.display()));
            }
        }
        for source in sources.iter().filter(|p| p.extension().is_some_and(|e| e == "rs")) {
            let text = std::fs::read_to_string(source).expect("a source reads");
            let let_off = text.lines().filter(|l| l.contains(LONG) || l.contains("clippy::pedantic"));
            wrong.extend(
                let_off.filter(|l| !l.contains("cfg_attr(test,")).map(|l| format!("{}: {l}", source.display())),
            );
        }
    }
    assert!(packages > 20, "expected the packages of the checkout read: {packages}");
    assert!(wrong.is_empty(), "{wrong:#?}");
}
