use pinax_spec::Sandbox;

#[test]
fn the_binary_reports_its_version() {
    let run = Sandbox::new().pinax(&["--version"]).ok();
    assert!(run.stdout.starts_with("pinax "), "{}", run.stdout);
}

#[test]
fn the_sandbox_hides_the_callers_home() {
    let s = Sandbox::new();
    assert!(s.home().starts_with(s.root()));
    assert!(!s.store().exists());
}

#[test]
#[should_panic(expected = "setting up the test: ")]
fn a_helper_that_builds_the_world_fails_in_the_setup() {
    let s = Sandbox::new();
    s.git_init();
    s.commit_all("nothing to commit");
}

#[test]
#[should_panic(expected = "setting up the test: ")]
fn a_step_of_the_setup_the_test_runs_itself_fails_in_the_setup() {
    let s = Sandbox::new();
    s.git_init();
    s.write("a.md", "a\n");
    s.commit_all("store: 1 file");
    s.git(&["mv", "a.md", "archive/a.md"]).set_up();
}

type Make = fn(&Sandbox);

const STARTING: [(&str, Make); 7] = [
    ("encrypted", Sandbox::crypt_store),
    ("opted in", Sandbox::opted_in_store),
    ("committed", Sandbox::committed_store),
    ("hooked", Sandbox::hooked_store),
    ("locked clone", Sandbox::locked_clone),
    ("locked and hooked", Sandbox::locked_store),
    ("adopted", Sandbox::adopted_store),
];

fn head(s: &Sandbox) -> String {
    s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned()
}

#[test]
fn the_starting_stores_are_made() {
    for (kind, make) in STARTING {
        let s = Sandbox::new();
        make(&s);
        assert!(s.store().join(".git").is_dir(), "{kind}: a repository at the store's path");
    }
}

#[test]
fn ac106a_each_starting_store_is_built_once_and_copied_into_each_test_starting_no_git_crypt() {
    let exe = std::env::current_exe().expect("the test binary");
    let other =
        std::process::Command::new(exe).arg("the_starting_stores_are_made").output().expect("another test runs");
    assert!(other.status.success(), "the other test made every kind:\n{}", String::from_utf8_lossy(&other.stdout));
    for (kind, make) in STARTING {
        let s = Sandbox::new().counting_crypt_runs();
        make(&s);
        assert_eq!(
            s.crypt_runs(),
            0,
            "{kind}: the setup of a store another test's process built starts no git-crypt run"
        );
        let first = Sandbox::new();
        make(&first);
        assert_eq!(head(&s), head(&first), "{kind}: both tests hold the one build's commit");

        let status = s.git(&["status", "--porcelain"]).ok();
        assert_eq!(status.stdout, "", "{kind}: the copy is clean");
        assert_eq!(
            s.crypt_runs(),
            0,
            "{kind}: git sees the copy clean without cleaning a file through git-crypt again"
        );
        let others = [first.root().to_path_buf(), first.real().to_path_buf()];
        for config in [s.store().join(".git").join("config"), s.local_toml()] {
            let Ok(text) = std::fs::read_to_string(&config) else { continue };
            for other in &others {
                assert!(
                    !text.contains(&other.display().to_string()),
                    "{kind}: {} names another sandbox:\n{text}",
                    config.display()
                );
            }
        }
        if s.local_toml().exists() {
            assert!(
                std::fs::read_to_string(s.local_toml()).expect("local.toml").contains(&s.store().display().to_string())
            );
        }

        let kept = std::fs::read(first.store().join(".gitignore")).expect("the other copy's .gitignore");
        s.write(".gitignore", "edited in place\n");
        assert_eq!(
            std::fs::read(first.store().join(".gitignore")).expect(".gitignore"),
            kept,
            "{kind}: an edit in place in one copy changes no other"
        );
        s.write("projects/mine.md", "# mine\n");
        s.git(&["add", "-A"]).ok();
        s.git(&["-c", "core.hooksPath=/dev/null", "commit", "-q", "-m", "mine"]).ok();
        assert!(!first.store().join("projects/mine.md").exists(), "{kind}: another test's copy is untouched");
        assert_ne!(head(&s), head(&first), "{kind}: a commit in one copy moves no other");
    }
}

#[test]
fn ac106a_git_crypt_runs_are_counted_through_git() {
    let s = Sandbox::new().counting_crypt_runs();
    s.crypt_store();
    let before = s.crypt_runs();
    s.write("projects/q.md", "# q\n");
    s.git(&["add", "projects/q.md"]).ok();
    assert!(s.crypt_runs() > before, "staging an encrypted file cleans it through git-crypt, which is counted");
}

#[test]
fn ac106b_the_black_box_tests_build_as_one_binary() {
    let exe = std::env::current_exe().expect("the test binary");
    let out = std::process::Command::new(&exe)
        .args(["--list", "--format", "terse"])
        .output()
        .expect("the test binary lists its tests");
    let listed = String::from_utf8_lossy(&out.stdout);
    let files: std::collections::BTreeSet<&str> = listed
        .lines()
        .filter_map(|l| l.strip_suffix(": test"))
        .filter_map(|t| t.split_once("::"))
        .map(|(f, _)| f.trim_start_matches("r#"))
        .collect();
    for file in ["harness", "activity", "commit", "init"] {
        assert!(files.contains(file), "the binary holds {file}.rs's tests, named {file}::<test>: it lists {files:?}");
    }
    let on_disk = std::fs::read_dir(pinax_spec::checkout().join("tests/tests"))
        .expect("tests/tests")
        .filter_map(|e| e.ok()?.file_name().to_str()?.strip_suffix(".rs").map(str::to_owned))
        .collect::<Vec<_>>();
    let missing: Vec<&String> = on_disk.iter().filter(|f| !files.contains(f.as_str())).collect();
    assert!(missing.is_empty(), "every test file's tests are in the binary; none of these: {missing:?}");
}

#[test]
fn ac159a_a_test_that_asks_for_a_browser_fails_where_none_is_opened_saying_where_it_belongs() {
    let exe = std::env::current_exe().expect("the test binary");
    let asks = "browser::ac152b_the_last_answer_the_page_had_is_among_what_was_heard";
    let ran = std::process::Command::new(exe)
        .args(["--exact", asks])
        .env("PINAX_NO_BROWSER", "1")
        .output()
        .expect("a test that opens a page");
    let said = String::from_utf8_lossy(&ran.stdout).into_owned() + &String::from_utf8_lossy(&ran.stderr);
    assert!(said.contains("running 1 test"), "{said}");
    assert!(!ran.status.success(), "it opened a browser:\n{said}");
    assert!(
        said.contains("asks for a browser") && said.contains("tests/tests/web"),
        "it says why, and where such a test belongs:\n{said}"
    );
}

const BROWSER_FILES: &str = "PINAX_SPEC_BROWSER_FILES";

const PLANTED: &str = "PINAX_SPEC_PLANTED";

const OF_THE_PLANTED: &str = "[package]
name = \"pinax-spec\"
edition = \"2024\"
autotests = false

[workspace]

[[test]]
name = \"spec\"
path = \"spec.rs\"
";

const PLANTED_TESTS: &str = "
fn does(what: &str) -> bool {
    let program = std::env::var_os(\"PINAX_SPEC_PROGRAM\").expect(\"the harness's program\");
    let test = \"harness::ac218a_a_test_in_a_file_of_the_browser_s_that_asks_for_none_fails_unless_it_says_why_it_stays\";
    let mut it = std::process::Command::new(program);
    it.args([\"--exact\", test]).env(\"PLAYWRIGHT_BROWSERS_PATH\", \"/nowhere\");
    it.env(\"PINAX_SPEC_PLANTED\", what).status().expect(\"it runs\").success()
}
mod web_day {
    #[test] fn opens_none() {}
    #[test] fn opens_none_and_fails() { panic!(\"its own fault\") }
    #[test] fn says_why_it_stays() { assert!(crate::does(\"stays\")) }
    #[test] fn says_nothing_for_a_reason() { crate::does(\"stays with no reason\"); }
    #[test] fn asks_for_one() { crate::does(\"asks\"); }
    #[test] fn asks_for_its_own() { crate::does(\"asks for its own\"); }
}
mod web { #[test] fn opens_none() {} }
mod browser { #[test] fn opens_none() {} }
mod site { #[test] fn opens_none() {} }
mod site_guides { #[test] fn opens_none() {} }
mod asks_day { #[test] fn opens_none() {} }
mod website { #[test] fn opens_none() {} }
";

fn does_what_a_planted_test_says(what: &str) {
    match what {
        "stays" => pinax_spec::stays_though_it_opens_no_browser("it is planted"),
        "stays with no reason" => pinax_spec::stays_though_it_opens_no_browser(" "),
        "asks" => Sandbox::new().with_env("PINAX_RUN_BROWSER", "/nowhere").client().open("about:blank"),
        "asks for its own" => Sandbox::new().client_with_a_browser_of_its_own().open("about:blank"),
        _ => panic!("no planted test says {what:?}"),
    }
}

fn a_tree_of_planted_tests(s: &Sandbox) -> std::path::PathBuf {
    let tree = s.root().join("planted");
    for file in ["scripts/nextest.toml", "scripts/nextest-timed"] {
        let to = tree.join(file);
        std::fs::create_dir_all(to.parent().expect("a folder")).expect("its folder");
        std::fs::copy(pinax_spec::checkout().join(file), to).expect("a file every run of the tests reads");
    }
    std::fs::create_dir(tree.join("src")).expect("its folder");
    for (file, text) in [("Cargo.toml", OF_THE_PLANTED), ("spec.rs", PLANTED_TESTS), ("src/lib.rs", "")] {
        std::fs::write(tree.join(file), text).expect("a file of the planted crate");
    }
    tree
}

fn run_of_the_planted(tree: &std::path::Path, args: &[&str], env: &[(&str, &str)]) -> (Vec<String>, String) {
    let mut run = std::process::Command::new("cargo");
    let of_this_run = std::env::vars_os().map(|(name, _)| name);
    for name in of_this_run.filter(|name| name.to_string_lossy().starts_with("NEXTEST")) {
        run.env_remove(name);
    }
    let run = run.args(["nextest", "run", "--config-file", "scripts/nextest.toml", "--offline", "--no-fail-fast"]);
    let run = run.args(["--color", "never"]).args(args).current_dir(tree).env_remove("PINAX_NO_BROWSER");
    let run = run.env_remove("CHECK_TESTS").env("CARGO_TARGET_DIR", tree.join("target")).envs(env.iter().copied());
    let ran = run.env("PINAX_SPEC_PROGRAM", std::env::current_exe().expect("the test binary")).output();
    let ran = ran.expect("cargo nextest runs");
    let said = String::from_utf8_lossy(&ran.stdout).into_owned() + &String::from_utf8_lossy(&ran.stderr);
    let failed = said.lines().filter(|line| line.trim_start().starts_with("FAIL"));
    let failed = failed.filter_map(|line| line.split(' ').next_back()).map(str::to_owned);
    let failed: std::collections::BTreeSet<String> = failed.collect();
    (failed.into_iter().collect(), said)
}

#[test]
fn ac218a_a_test_in_a_file_of_the_browser_s_that_asks_for_none_fails_unless_it_says_why_it_stays() {
    if let Ok(what) = std::env::var(PLANTED) {
        return does_what_a_planted_test_says(&what);
    }
    let s = Sandbox::new();
    let tree = a_tree_of_planted_tests(&s);
    let refused = [
        "browser::opens_none",
        "site::opens_none",
        "site_guides::opens_none",
        "web::opens_none",
        "web_day::opens_none",
        "web_day::opens_none_and_fails",
        "web_day::says_nothing_for_a_reason",
    ];
    let timed = tree.join("timed.tsv");
    let as_the_check = [("CHECK_TESTS", timed.to_str().expect("a path"))];
    for (args, env) in [(&[][..], &[][..]), (&["--profile", "junit"], &[]), (&["--profile", "junit"], &as_the_check)] {
        let (failed, said) = run_of_the_planted(&tree, args, env);
        assert!(said.contains("12 tests run"), "{args:?} {env:?}: {said}");
        assert_eq!(failed, refused, "{args:?} {env:?}: {said}");
    }
    let timed = std::fs::read_to_string(timed).expect("what the check keeps of each test");
    assert_eq!(timed.lines().count(), 12, "each test is timed, refused or not:\n{timed}");
}

#[test]
fn ac218a_the_browser_s_files_are_those_the_loop_s_config_names() {
    let s = Sandbox::new();
    let config = pinax_spec::checkout().join(".claude/skills/pinax/loop/config.json");
    let config: serde_json::Value =
        serde_json::from_slice(&std::fs::read(config).expect("the loop's config")).expect("its JSON");
    let handed = std::env::var(BROWSER_FILES).expect("scripts/dev hands them to every run");
    assert_eq!(config["browserFiles"], handed, "as the config has them, whatever it escapes");
    let tree = a_tree_of_planted_tests(&s);
    let (failed, said) = run_of_the_planted(&tree, &[], &[(BROWSER_FILES, r"asks_\w+")]);
    assert_eq!(failed, ["asks_day::opens_none", "web_day::opens_none_and_fails"], "{said}");
    let (failed, said) =
        run_of_the_planted(&tree, &["-E", "test(=web_day::says_why_it_stays)"], &[(BROWSER_FILES, "")]);
    assert_eq!(
        failed,
        ["web_day::says_why_it_stays"],
        "a run told of none refuses, and never passes in silence: {said}"
    );
}

#[test]
fn ac218a_one_run_alone_is_refused_too_and_is_told_where_it_goes() {
    let s = Sandbox::new();
    let tree = a_tree_of_planted_tests(&s);
    let (failed, said) = run_of_the_planted(&tree, &["-E", "test(=web_day::opens_none)"], &[]);
    assert_eq!(failed, ["web_day::opens_none"], "{said}");
    let told = said.lines().find(|line| line.contains("asks for no browser"));
    let told = told.unwrap_or_else(|| panic!("it says why: {said}"));
    for what in ["web_day::opens_none", "move it to a file of another name", "why it stays"] {
        assert!(told.contains(what), "it says {what:?}: {told}");
    }
    let (_, said) = run_of_the_planted(&tree, &["-E", "test(=web_day::opens_none_and_fails)"], &[]);
    assert!(said.contains("its own fault") && !said.contains("asks for no browser"), "{said}");
}

#[test]
fn ac177e_what_the_kernel_counts_in_hundredths_is_as_much_as_the_same_in_thousandths() {
    assert!(pinax_spec::is_as_much_as(3.09, 3.091), "one counted in hundredths leaves out the thousandths");
    assert!(pinax_spec::is_as_much_as(3.09, 3.09) && pinax_spec::is_as_much_as(3.2, 3.091));
    assert!(
        pinax_spec::is_as_much_as(3.08, 3.091),
        "and it adds two figures, the user's time and the system's, each cut to its hundredth"
    );
    assert!(!pinax_spec::is_as_much_as(3.07, 3.091), "which lose less than two hundredths between them");
}
