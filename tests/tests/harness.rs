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
