use std::fs;
use std::path::{Path, PathBuf};

use pinax_spec::{Sandbox, dated_by_a_version_before_23, golden, schemas};

const AGENTS_MAX: u64 = 22_000;
const RULES_MAX: u64 = 9_000;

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

fn named(text: &str) -> String {
    joined(text).to_lowercase().replace("second brain", "").replace("second-brain", "")
}

#[test]
fn ac119c_no_help_names_brain_but_in_second_brain_nor_dates_a_rule_by_an_old_version() {
    let s = Sandbox::new();
    let mut helps = vec![("pinax".to_owned(), s.pinax(&["--help"]).ok().stdout)];
    helps.extend(verbs(&s).into_iter().map(|v| {
        let text = s.pinax(&[&v, "--help"]).ok().stdout;
        (v, text)
    }));
    assert!(helps.len() > 20, "{}", helps.len());
    for (verb, text) in helps {
        assert!(!named(&text).contains("brain"), "{verb} --help:\n{text}");
        assert_eq!(dated_by_a_version_before_23(&text), Vec::<String>::new(), "{verb} --help:\n{text}");
    }
}

#[test]
fn ac119i_every_help_is_the_one_its_golden_holds() {
    let s = Sandbox::new();
    let mut text = s.pinax(&["--help"]).ok().stdout;
    for verb in verbs(&s) {
        text.push_str(&format!("\n=== {verb} ===\n{}", s.pinax(&[&verb, "--help"]).ok().stdout));
    }
    golden("help", &text);
}

#[test]
fn ac119i_every_contract_s_schema_is_the_one_its_golden_holds() {
    golden("schemas", &serde_json::to_string_pretty(schemas()).expect("JSON"));
}

#[test]
fn ac119c_the_manual_names_no_brain_and_dates_no_rule_by_an_old_version() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    for rel in
        ["AGENTS.md", "CLAUDE.md", "PERSONAL.md", "README.md", "index.md", "log.md", "pinax.toml", "workspaces.md"]
    {
        let text = read(&s, rel);
        assert!(!named(&text).contains("brain"), "{rel} names brain:\n{text}");
        assert_eq!(dated_by_a_version_before_23(&text), Vec::<String>::new(), "{rel}");
    }
    for path in rules_files(&s) {
        let text = fs::read_to_string(&path).expect("a rules file");
        assert!(!named(&text).contains("brain"), "{} names brain:\n{text}", name(&path));
        assert_eq!(dated_by_a_version_before_23(&text), Vec::<String>::new(), "{}", name(&path));
    }
}

#[test]
fn ac119c_q_says_how_dates_compare_and_what_its_json_gives_in_its_own_words() {
    let help = joined(&Sandbox::new().pinax(&["q", "--help"]).ok().stdout);
    let after = |flag: &str| {
        let at = help.rfind(flag).unwrap_or_else(|| panic!("{flag} in {help}"));
        help[at..].split(" --").next().expect("its text").to_owned()
    };
    let due_before = after("--due-before <YYYY-MM-DD>");
    assert!(
        due_before.contains("compared as text") && due_before.contains("`2027` is before `2027-01-01`"),
        "{due_before}"
    );
    let json = after("--json");
    assert!(json.contains("a list, one object a page") && json.contains("frontmatter"), "{json}");
}

fn read(s: &Sandbox, rel: &str) -> String {
    fs::read_to_string(s.store().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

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

fn whole_manual(s: &Sandbox) -> String {
    let mut text = read(s, "AGENTS.md");
    for p in rules_files(s) {
        text.push_str(&fs::read_to_string(p).expect("a rules file"));
    }
    text
}

fn joined(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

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

fn possible_values(s: &Sandbox, verb: &str, flag: &str) -> Vec<String> {
    let help = s.pinax(&[verb, "--help"]).ok().stdout;
    let at = help.find(&format!("--{flag} ")).unwrap_or_else(|| panic!("--{flag} in {verb}'s help"));
    let rest = &help[at..];
    let start = rest.find("[possible values: ").expect("possible values") + "[possible values: ".len();
    let end = start + rest[start..].find(']').expect("their end");
    rest[start..end].split(", ").map(str::to_owned).collect()
}

fn row<'a>(text: &'a str, cell: &str) -> Option<&'a str> {
    text.lines().find(|l| l.starts_with(&format!("| {cell} |")))
}

fn the_manual_is_the_clis_version(s: &Sandbox) {
    assert!(read(s, "AGENTS.md").contains("<!-- pinax-template v24 "), "AGENTS.md has no `pinax-template v24`");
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
        "task_tag",
        "review_cycle",
        "review_anchor",
        "kept_long",
    ] {
        assert!(row(&schema, &format!("`{field}`")).is_some(), "schema.md has no row for `{field}`");
    }
    assert!(
        row(&schema, "`quiet_days`").is_some_and(|r| r.contains("project, initiative, area") && r.contains("0–365")),
        "{schema}"
    );
}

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
                "only `pinax task` and the app change them",
                "store under `tasks/`, encrypted",
                "never a judgment, nor a sensitive page's name",
                "`pinax task show`",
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
            &[
                "revert --no-commit",
                "**Never cherry-pick**",
                "rebase --abort",
                "leave it to a person",
                "--paths-from-stdin",
                "looked at once, before a push",
            ],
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
    let manual = whole_manual(s);
    for never in [
        "pinax ui",
        "session.agent",
        "Claude Code pane",
        "<VIEW>",
        "capture --from",
        "`item`, `from`",
        "pinax do ",
        "pinax tick",
        "pinax edit",
        "pinax pages",
        "app.md",
        "Two machines",
        "two machines changed",
        "REBASE_HEAD",
        "merge-file",
        "post-commit",
        "rebase --continue",
    ] {
        assert!(!manual.contains(never), "the manual must not say {never:?}");
    }
    for never in ["pinax commit -m ", "commit -m \"<", "3–5", "3-5", "1–2 goals", "1-2 goals"] {
        assert!(!manual.contains(never), "the manual must not say {never:?}");
    }
    assert!(joined(&manual).contains("does not reset quiet"));
    assert!(manual.contains("configured limits"));
}

#[test]
fn ac130d_the_manual_says_that_mv_carries_the_tasks_over() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    for file in ["people-and-orgs.md", "meetings-and-reviews.md"] {
        let text = joined(&read(&s, &format!(".agents/rules/{file}")));
        assert!(!text.contains("modify"), "{file}: no line of the task program's to run");
        assert!(text.contains("puts the new stem's tag in place of the old one on each open task"), "{file}");
    }
    let people = joined(&read(&s, ".agents/rules/people-and-orgs.md"));
    assert!(people.contains("`pinax task list --tag <old>`"), "how to finish what a move left");
    assert!(people.contains("`pinax task set <id> --untag <old> --tag <new>`"), "how to finish what a move left");
}

#[test]
fn ac156k_the_manual_says_how_a_task_is_read_whole_and_of_no_sync_of_its_own() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let manual = joined(&whole_manual(&s));
    assert!(manual.contains("pinax task show <id>") && !manual.contains("pinax task sync"));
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

#[track_caller]
fn names_no_old_program_and_no_import_of_its_tasks(at: &str, text: &str) {
    let text = joined(text).to_lowercase();
    for never in ["dstask", "task import", "or import"] {
        assert!(!text.contains(never), "{at} says {never:?}");
    }
}

#[test]
fn ac182b_the_manual_says_that_a_sync_is_one_commit_and_of_no_field_to_rename() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let rules = joined(&read(&s, ".agents/rules/maintaining.md"));
    assert!(rules.contains("in one commit"), "{rules}");
    for never in ["has a new name", "have a new name", "field to rename", "in two when", "person pages' commit"] {
        assert!(!joined(&whole_manual(&s)).contains(never), "the manual says {never:?}");
    }
}

#[test]
fn ac182a_what_a_store_is_given_names_no_old_program_and_no_import_of_its_tasks() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    for (path, bytes) in s.tree() {
        names_no_old_program_and_no_import_of_its_tasks(&path, &String::from_utf8_lossy(&bytes));
    }
    let manual = joined(&whole_manual(&s));
    for words in ["`task:<id>`", "`--no-tasks`", "`task_tag`"] {
        assert!(manual.contains(words), "{words:?}");
    }
    for args in [&["config"][..], &["config", "--json"]] {
        names_no_old_program_and_no_import_of_its_tasks(&args.join(" "), &s.pinax(args).ok().stdout);
    }
    let kinds: [&[&str]; 7] = [
        &["project", "p1"],
        &["area", "a1"],
        &["goal", "g1", "--horizon", "year", "--due", "2026-12-30", "--parent", "a1"],
        &["resource", "pat-doe", "--person"],
        &["resource", "example-org", "--org"],
        &["resource", "standup", "--event"],
        &["resource", "--series", "--with", "pat-doe"],
    ];
    for args in kinds {
        s.pinax(&[&["new"], args].concat()).ok();
    }
    for (path, bytes) in s.tree() {
        names_no_old_program_and_no_import_of_its_tasks(&path, &String::from_utf8_lossy(&bytes));
    }
}

#[test]
fn ac184n_the_manual_says_that_a_task_s_notes_are_on_its_screen_and_what_never_goes_in_one() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    for file in ["AGENTS.md", ".agents/rules/meetings-and-reviews.md"] {
        let text = joined(&read(&s, file));
        for words in ["its screen in the app", "neither in its text nor in its notes"] {
            assert!(text.contains(words), "{file} says {words:?}");
        }
        assert!(!text.contains("alone prints"), "{file}");
    }
    assert!(joined(&read(&s, ".agents/rules/meetings-and-reviews.md")).contains("belongs in evidence"));
}

#[test]
fn ac206e_the_manual_says_to_look_before_advising_and_to_mend_the_old_statement_wherever_it_stands() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let says: [(&str, &[&str]); 3] = [
        (
            ".agents/rules/capture-and-query.md",
            &[
                "before you answer, advise or write",
                "Say how old it is",
                "the source the page's `## Tracker` names",
                "Replace the old statement; never add a newer one under it",
                "mend it in the same commit",
                "Leave dated records as they are",
                "`--checked`",
                "`--same-facts`",
            ],
        ),
        ("AGENTS.md", &["`--checked`", "`--same-facts`"]),
        (".agents/rules/tracker-standings.md", &["the channel the project is driven in"]),
    ];
    for (file, words) in says {
        let text = joined(&read(&s, file));
        for words in words {
            assert!(text.contains(words), "{file} says {words:?}");
        }
    }
}

#[test]
fn ac207e_the_manual_says_to_search_with_find_before_advising_and_after_a_fact_changed() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let rules = joined(&read(&s, ".agents/rules/capture-and-query.md"));
    let changed = rules.split("### When a fact changes").nth(1).expect("its part");
    assert!(changed.contains("`pinax find --changed <page> \"<the new fact, and what it replaces>\"`"), "{changed}");
    assert!(!changed.contains("links --to"), "in place of the search by hand: {changed}");
    let advise = rules.split("**Anything about a subject starts with").nth(1).and_then(|rest| rest.split("###").next());
    assert!(advise.expect("its part").contains("`pinax find"), "{rules}");
    assert!(read(&s, "AGENTS.md").contains("\npinax find "), "among the commands");
}

#[test]
fn ac207k_the_manual_names_the_form_that_lists_the_live_projects_and_the_flag_of_a_commit_made_again() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let workspaces = joined(&read(&s, ".agents/rules/workspaces.md"));
    let no_hook = workspaces.split("A harness without that hook:").nth(1).expect("what it does");
    assert!(no_hook.trim_start_matches(['*', ' ']).starts_with("run `pinax where --hook` yourself"), "{no_hook}");
    let encryption = joined(&read(&s, ".agents/rules/encryption.md"));
    for step in ["reset --soft HEAD~1`, then ", "cherry-pick --no-commit <sha>`, then "] {
        let then = encryption.split(step).nth(1).unwrap_or_else(|| panic!("{step:?}"));
        assert!(then.starts_with("`pinax commit --checked "), "{step:?}: {}", &then[..80]);
    }
}

#[test]
fn ac211e_the_manual_says_how_a_subject_is_searched_how_much_is_opened_and_what_is_told() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let rules = joined(&read(&s, ".agents/rules/capture-and-query.md"));
    let query = rules.split("### 2. QUERY").nth(1).and_then(|rest| rest.split("### 3.").next()).expect("its part");
    for words in [
        "Anything about a subject starts with `pinax find`",
        "two or three wordings",
        "each fact that would change what the person does",
        "no owner, no decision, no answer",
        "what is being done about it, and the date",
        "Where pages disagree, give both",
        "Name the pages you passed over that may matter",
    ] {
        assert!(query.contains(words), "it says {words:?}: {query}");
    }
}

#[test]
fn ac272f_the_manual_says_what_is_opened_of_a_search_and_what_grep_is_for() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let rules = joined(&read(&s, ".agents/rules/capture-and-query.md"));
    let query = rules.split("### 2. QUERY").nth(1).and_then(|rest| rest.split("### 3.").next()).expect("its part");
    in_this_order(
        query,
        &[
            "Search it in two or three wordings",
            "Several subjects are a search each, with `--limit 5`",
            "Put the pages of all your searches together",
            "open whole each that could matter, once",
            "`Sources`",
            "`grep` is for a line inside a page you found",
            "each place of a phrase that is about to change",
        ],
    );
    assert!(!query.contains("the first ten") && !query.contains("the first five"), "no number of pages: {query}");
}

#[test]
fn ac211f_the_manual_says_that_a_fact_has_one_home_and_what_a_page_and_its_history_hold() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let bodies = joined(&read(&s, ".agents/rules/page-bodies.md"));
    for words in [
        "A fact is written in full on one page",
        "repeats neither the fact nor its status",
        "where the page's subject stands, with the date",
        "what is wrong or missing, and what comes next",
        "keeps a doubt a doubt",
        "What is over moves to the page's history",
        "a section for each kind, the newest first",
        "The page's last line links each of its histories",
        "has the page as its `parent`",
        "`<page>-history-<year>`",
        "`pages.max_characters`",
        "kept_long true",
    ] {
        assert!(bodies.contains(words), "page-bodies.md says {words:?}: {bodies}");
    }
    let lint = joined(&read(&s, ".agents/rules/review-and-lint.md"));
    assert!(lint.contains("**History not linked**"), "what to do with what the review lists: {lint}");
    let round = joined(&read(&s, ROUND));
    in_this_order(&round, &["`pages.max_characters`", "history**", "Split into a hub + children"]);
    for text in [bodies, lint, round, joined(&read(&s, "AGENTS.md"))] {
        assert!(!text.contains("12000") && !text.contains("12,000") && !text.contains("300 lines"), "{text}");
    }
}

const ROUND: &str = ".agents/rules/consolidate.md";

#[track_caller]
fn in_this_order(text: &str, words: &[&str]) {
    let mut from = 0;
    for words in words {
        let at = text[from..].find(words).unwrap_or_else(|| panic!("{words:?}, after what comes before it, in {text}"));
        from += at + words.len();
    }
}

fn part<'t>(text: &'t str, heading: &str) -> &'t str {
    let from = text.split_once(&format!("\n## {heading}\n")).map(|(_, rest)| rest);
    from.and_then(|rest| rest.split("\n## ").next()).unwrap_or_else(|| panic!("a part {heading:?} in {text}"))
}

#[test]
fn ac212a_the_core_sends_to_the_round_who_puts_pages_in_order_and_to_the_lint_who_reviews() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let agents = read(&s, "AGENTS.md");
    let before = |file: &str| {
        let row = agents.lines().find(|line| line.ends_with(&format!("| `{file}` |")));
        row.unwrap_or_else(|| panic!("a row of the topics for {file}")).to_owned()
    };
    let (round, lint) = (before("consolidate.md"), before("review-and-lint.md"));
    for words in ["in order", "split", "disagree"] {
        assert!(round.contains(words) && !lint.contains(words), "{words:?}: {round}\n{lint}");
    }
    for words in ["review", "archive", "lint"] {
        assert!(lint.contains(words) && !round.contains(words), "{words:?}: {round}\n{lint}");
    }
}

#[test]
fn ac212a_what_the_round_takes_over_stands_in_its_file_alone_and_the_review_s_signals_name_it() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let moved = ["Delete what a tool now generates", "Collapse accumulated status", "hub + children"];
    for file in rules_files(&s).iter().map(|file| format!(".agents/rules/{}", name(file))).chain(["AGENTS.md".into()]) {
        let text = joined(&read(&s, &file));
        let kept: Vec<_> = moved.iter().filter(|words| file != ROUND && text.contains(**words)).collect();
        assert_eq!(kept, Vec::<&&str>::new(), "{file}: it is the round's");
    }
    let round = joined(&read(&s, ROUND));
    for words in moved {
        assert!(round.contains(words), "the round says {words:?}: {round}");
    }
    let lint = read(&s, ".agents/rules/review-and-lint.md");
    let review = lint.split("### 4. REVIEW").nth(1).and_then(|rest| rest.split("### 5.").next()).expect("the review");
    let signals = review.split("\n   - **").map(joined).collect::<Vec<_>>();
    for signal in ["Contradictions**", "Oversized pages**"] {
        let told = signals.iter().find(|told| told.starts_with(signal)).expect("the signal");
        assert!(told.contains("`consolidate.md`"), "{told}");
    }
    let whole = joined(&lint);
    for settled in ["Resolve by rewriting", "appending a newer paragraph", "flag in the body", "flag it in the body"] {
        assert!(!whole.contains(settled), "how a contradiction is settled is the round's: {whole}");
    }
    assert!(!lint.contains("- Contradictions"), "{lint}");
    let lint = joined(lint.split("### 5.").nth(1).expect("the lint"));
    for mechanical in
        ["`pinax check --strict`", "`pinax links`", "Orphan", "archive/", "`pinax rotate-log`", "`pinax reindex`"]
    {
        assert!(lint.contains(mechanical), "the lint keeps {mechanical}: {lint}");
    }
}

#[test]
fn ac212b_a_round_says_its_steps_in_their_order() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let steps = joined(part(&read(&s, ROUND), "The round, one subject at a time"));
    in_this_order(
        &steps,
        &[
            "Take one subject",
            "nothing uncommitted",
            "`pinax find",
            "nothing new",
            "the page that owns it",
            "with its date, how sure it is and its source",
            "newest dated source",
            "sources disagree",
            "bare link",
            "`page-bodies.md`",
            "`summary` and `next`",
            "`pinax set",
            "`raw/`, `log.md`",
        ],
    );
}

#[test]
fn ac212c_a_round_says_how_a_subject_is_checked_before_its_commit() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let checked = joined(part(&read(&s, ROUND), "Check it, then commit"));
    in_this_order(
        &checked,
        &[
            "`pinax check` and `pinax links`",
            "more than five pages",
            "an agent that did not make the change",
            "diff HEAD -- ",
            "puts back",
            "says more or less than its source",
            "opens each link",
            "`pinax commit --checked",
            "person's page",
            "a series, a meeting, a review or evidence that names them",
            "a commit of its own",
            "to take back an older one",
        ],
    );
}

#[test]
fn ac212d_a_round_asks_nothing_in_the_middle_and_says_what_is_shown_at_the_end() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let round = read(&s, ROUND);
    let shown = joined(part(&round, "Show what it did"));
    in_this_order(&shown, &["What moved where", "no source settles", "`pinax task list`", "agree", "`pinax task add"]);
    assert!(joined(&round).contains("Asking for a round is the approval"), "{round}");
    let agents = joined(&read(&s, "AGENTS.md"));
    let proposed = agents.split("resolving a contradiction is").nth(1).expect("what is proposed first");
    let proposed = proposed.split(" - ").next().expect("its line");
    assert!(proposed.contains("you propose") && proposed.contains("asking for a round is that approval"), "{proposed}");
    assert!(proposed.contains("`consolidate.md`"), "{proposed}");
}

#[test]
fn ac220l_the_manual_says_how_a_meeting_is_prepared_and_what_is_said_before_anything_is_written() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let rules = read(&s, ".agents/rules/meetings-and-reviews.md");
    let part = rules.split("\n## ").find(|part| part.starts_with("Prepare a meeting\n"));
    let part = joined(part.unwrap_or_else(|| panic!("a part on preparing a meeting:\n{rules}")));
    let steps = [
        "`pinax meet <ref> --prep`",
        "Open whole each page it names",
        "`pinax find`",
        "at most five topics",
        "why now",
        "the page it comes from",
        "settled already",
        "`pinax meet <ref> --topic",
        "those they agree to",
        "Make no page for the next meeting unless they say when it is",
    ];
    let mut rest = part.as_str();
    for step in steps {
        rest = rest.split_once(step).unwrap_or_else(|| panic!("{step:?}, in its order: {part}")).1;
    }
    for said in [
        "A meeting the store does not know",
        "its title and each person who comes",
        "Nothing of a review, of evidence or of a 1:1 is said for a group's meeting",
        "a calendar or a chat",
    ] {
        assert!(part.contains(said), "{said:?}: {part}");
    }
    assert!(joined(&rules).contains("what moved since the last one"), "and what --prep prints: {rules}");
}

#[test]
fn ac275f_the_manual_says_what_each_feature_is_for_and_what_makes_a_good_report() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let features = read(&s, ".agents/rules/features.md");
    let listed = part(&features, "The features");
    let told: Vec<&str> = listed.split("\n- ").skip(1).map(str::trim_end).collect();
    assert!(told.len() >= 12, "{listed}");
    for feature in &told {
        assert!((2..=3).contains(&feature.lines().count()), "two or three lines for each: {feature}");
    }
    let used = "find q capture new set done mv milestone meet evidence perf task where track commit check sync log";
    for command in used.split(' ') {
        assert!(told.iter().any(|feature| feature.contains(&format!("`pinax {command}"))), "{command}: {listed}");
    }
    let good = joined(part(&features, "A good report"));
    for words in ["what was wanted", "what happened", "what was done instead", "nothing of what the store holds"] {
        assert!(good.contains(words), "{words}: {good}");
    }
    for command in ["pinax report fault", "pinax report wish", "pinax report around", "--used", "--instead", "--page"] {
        assert!(good.contains(command), "{command}: {good}");
    }
}
