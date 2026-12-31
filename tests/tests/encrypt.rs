use std::path::{Path, PathBuf};

use pinax_spec::typed::{AGAIN, APART, ASKED, LOCKED_KEY, NOT_IT, OFFERED, OWN, PASSWORD, TAKEN};
use pinax_spec::{CRYPT_HEADER, PAGE, SEARCH_DATABASE, Sandbox, git_crypt, not_here, task};
use serde_json::json;

const LOCKED: &str = "locked: the working tree is ciphertext and the key is gone from this checkout\n";

const CACHES_DIFFS: &str = "pinax: diff.git-crypt.cachetextconv is true: git keeps decrypted diffs under \
                            refs/notes/textconv/git-crypt, which `git-crypt lock` leaves behind — unset it (git config \
                            --unset diff.git-crypt.cachetextconv) and delete that ref (git update-ref -d \
                            refs/notes/textconv/git-crypt) first";

const FILTER: [(&str, &str); 3] =
    [("filter.git-crypt.clean", "clean"), ("filter.git-crypt.smudge", "smudge"), ("diff.git-crypt.textconv", "diff")];

fn is_ciphertext(s: &Sandbox, rel: &str) -> bool {
    std::fs::read(s.store().join(rel)).expect("a file read").starts_with(CRYPT_HEADER)
}

fn config(s: &Sandbox, key: &str) -> Option<String> {
    let run = s.git(&["config", "--get", key]);
    (run.code == 0).then(|| run.stdout.trim_end().to_owned())
}

fn state(s: &Sandbox) -> (String, String, Option<String>) {
    let json = s.pinax(&["encrypt", "--status", "--json"]).ok().json();
    let text = |k: &str| json[k].as_str().map(str::to_owned);
    (text("state").unwrap_or_default(), text("detail").unwrap_or_default(), text("remedy"))
}

fn path(p: &Path) -> &str {
    p.to_str().expect("UTF-8")
}

#[test]
fn a_store_locks_and_unlocks_again_leaving_git_clean() {
    let s = Sandbox::new();
    s.crypt_store();
    s.install_hooks();
    let key = s.export_key_at(&s.store(), "store");
    for n in 1..=2 {
        let run = s.pinax(&["encrypt", "--lock"]).ok();
        assert_eq!(run.stdout, LOCKED, "lock {n}");
        assert_eq!(
            state(&s),
            (
                "locked".to_owned(),
                "no key on this checkout".to_owned(),
                Some("pinax encrypt --unlock (needs its key file: --key-file <file>)".to_owned())
            ),
            "lock {n}"
        );
        assert!(is_ciphertext(&s, PAGE), "lock {n}: the page is ciphertext");
        assert!(!s.installed_key(&s.store()).exists(), "lock {n}: the key is gone");
        s.pinax(&["encrypt", "--unlock", "--key-file", path(&key)]).ok();
        assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "unlock {n}");
        assert_eq!(s.read(PAGE), "# p\n", "unlock {n}");
    }
}

#[test]
fn a_store_that_keeps_decrypted_diffs_is_not_locked() {
    let s = Sandbox::new();
    s.crypt_store();
    for value in ["true", "yes"] {
        s.git(&["config", "diff.git-crypt.cachetextconv", value]).set_up();
        let run = s.pinax(&["encrypt", "--lock"]).code(1);
        assert_eq!((run.stdout.as_str(), run.said()), ("", vec![CACHES_DIFFS]), "{value}");
        assert_eq!(s.read(PAGE), "# p\n", "{value}: the page stays plaintext");
        assert!(s.installed_key(&s.store()).exists(), "{value}: the key stays");
    }
    s.git(&["config", "diff.git-crypt.cachetextconv", "false"]).set_up();
    assert_eq!(s.pinax(&["encrypt", "--lock"]).ok().stdout, LOCKED);
}

#[test]
fn only_an_unlocked_store_locks() {
    let s = Sandbox::new();
    std::fs::create_dir_all(s.store()).expect("setting up the test: a directory");
    let run = s.pinax(&["encrypt", "--lock"]).code(1);
    assert_eq!(run.said(), ["pinax: nothing to lock: the store is off"]);
    s.git_init();
    s.write(PAGE, "# p\n");
    s.commit_all("store: 1 file");
    let run = s.pinax(&["encrypt", "--lock"]).code(1);
    assert_eq!(run.said(), ["pinax: nothing to lock: the store is plain"]);

    let s = Sandbox::new();
    s.locked_store();
    let before = s.tree();
    let run = s.pinax(&["encrypt", "--lock"]).code(1);
    assert_eq!(run.said(), ["pinax: nothing to lock: the store is locked"]);
    assert_eq!(s.tree(), before);
}

#[test]
fn a_lock_git_crypt_refuses_says_why_and_leaves_the_store_unlocked() {
    let s = Sandbox::new();
    s.crypt_store();
    s.write(PAGE, "# changed\n");
    let run = s.pinax(&["encrypt", "--lock"]).code(1);
    assert_eq!(run.stdout, "");
    let said = run.said();
    assert!(said.first().is_some_and(|l| l.starts_with("pinax: git-crypt lock failed: ")), "{said:?}");
    assert_eq!(s.read(PAGE), "# changed\n");
    assert_eq!(state(&s).0, "unlocked");
}

fn stale_filter(s: &Sandbox) {
    for (key, verb) in FILTER {
        s.git(&["config", key, &format!("/nonexistent/old/git-crypt {verb}")]).set_up();
    }
    s.git(&["config", "--unset", "filter.git-crypt.required"]).set_up();
}

#[test]
fn repoint_names_git_crypt_by_its_absolute_path_and_requires_it() {
    let s = Sandbox::new();
    s.crypt_store();
    stale_filter(&s);
    let (name, detail, remedy) = state(&s);
    assert_eq!(name, "locked");
    assert!(detail.starts_with("the git-crypt filter cannot run"), "{detail}");
    assert_eq!(remedy.as_deref(), Some("pinax hooks --install first, then pinax encrypt --repoint"));
    let gc = git_crypt();
    let run = s.pinax(&["encrypt", "--repoint"]).ok();
    assert_eq!(run.stdout, format!("git-crypt filter → {}\n", gc.display()));
    for (key, verb) in FILTER {
        assert_eq!(config(&s, key), Some(format!("{} {verb}", gc.display())), "{key}");
    }
    assert_eq!(config(&s, "filter.git-crypt.required").as_deref(), Some("true"));
    assert_eq!(state(&s).0, "unlocked");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

#[test]
fn repoint_names_the_git_crypt_pinax_gitcrypt_names() {
    let s = Sandbox::new();
    s.crypt_store();
    stale_filter(&s);
    let bin = s.root().join("bin");
    std::fs::create_dir_all(&bin).expect("setting up the test: a directory");
    let named: PathBuf = bin.join("git-crypt");
    std::os::unix::fs::symlink(git_crypt(), &named).expect("setting up the test: a link to git-crypt");
    let run = s.pinax_env(&[("PINAX_GITCRYPT", path(&named))], &["encrypt", "--repoint"]).ok();
    assert_eq!(run.stdout, format!("git-crypt filter → {}\n", named.display()));
    assert_eq!(config(&s, "filter.git-crypt.clean"), Some(format!("{} clean", named.display())));
}

#[test]
fn repoint_does_nothing_where_there_is_no_key_to_decrypt_with() {
    let s = Sandbox::new();
    std::fs::create_dir_all(s.store()).expect("setting up the test: a directory");
    let run = s.pinax(&["encrypt", "--repoint"]).ok();
    assert_eq!((run.stdout.as_str(), run.said()), ("", Vec::<&str>::new()), "not a repository");

    let s = Sandbox::new();
    s.locked_clone();
    let run = s.pinax(&["encrypt", "--repoint"]).ok();
    assert_eq!((run.stdout.as_str(), run.said()), ("", Vec::<&str>::new()), "a checkout without the key");
    assert_eq!(config(&s, "filter.git-crypt.clean"), None);
    assert_eq!(config(&s, "filter.git-crypt.required"), None);
}

#[test]
fn repoint_without_a_git_crypt_says_where_it_looked() {
    let s = Sandbox::new();
    s.crypt_store();
    let nowhere = s.root().join("nowhere").join("git-crypt");
    let before = config(&s, "filter.git-crypt.clean");
    let run = s.pinax_env(&[("PINAX_GITCRYPT", path(&nowhere))], &["encrypt", "--repoint"]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.said(),
        [format!(
            "pinax: git-crypt not found ({}) — set PINAX_GITCRYPT to a git-crypt that runs, or unset it for the \
             git-crypt on PATH",
            nowhere.display()
        )]
    );
    assert_eq!(config(&s, "filter.git-crypt.clean"), before);
}

#[test]
fn ac193a_without_git_what_needs_it_names_the_package_to_install() {
    let s = Sandbox::new();
    s.crypt_store();
    let key = s.export_key_at(&s.store(), "store");
    let path_var = s.path_without("git");
    let without = [("PATH", path_var.as_str())];
    let before = s.tree();
    for args in [
        &["encrypt", "--unlock", "--key-file", path(&key)][..],
        &["encrypt", "--lock"],
        &["encrypt", "--repoint"],
        &["encrypt", "--verify-key"],
        &["hooks", "--install"],
        &["hooks", "--check"],
        &["normalize"],
        &["reindex"],
        &["sync", "--dry-run"],
        &["q"],
    ] {
        let run = s.pinax_env(&without, args).code(1);
        assert_eq!((run.stdout.as_str(), run.said()), ("", vec![not_here("git", "git").as_str()]), "{args:?}");
    }
    assert_eq!(s.tree(), before);
    let run = s.pinax_env(&without, &["check"]).code(1);
    assert_eq!(run.errors(), ["git is not on this machine: install the package git"]);
    let run = s.pinax_env(&without, &["encrypt", "--status"]).ok();
    assert_eq!(run.stdout, "state: locked (git is not on this machine)\nremedy: install the package git\n");
    let json = s.pinax_env(&without, &["encrypt", "--status", "--json"]).ok().json();
    let want = json!({
        "state": "locked",
        "detail": "git is not on this machine",
        "remedy": "install the package git",
        "hooks": false,
    });
    assert_eq!(json, want);
    let run = s.pinax_env(&without, &["encrypt", "--deep"]).code(1);
    assert_eq!(run.said(), ["pinax-gate: git is not on this machine: install the package git"]);
    s.pinax_env(&without, &["today"]).ok();
    let day = s.pinax_env(&without, &["day", "--json"]).ok().json();
    assert_eq!(day["summary"]["line"], "store locked — install the package git");
}

#[test]
fn ac193a_without_git_crypt_what_needs_it_names_the_package_to_install() {
    let s = Sandbox::new();
    s.crypt_store();
    let key = s.export_key_at(&s.store(), "store");
    let path_var = s.path_without("git-crypt");
    let filter = config(&s, "filter.git-crypt.clean");
    for args in
        [&["encrypt", "--unlock", "--key-file", path(&key)][..], &["encrypt", "--lock"], &["encrypt", "--repoint"]]
    {
        let run = s.pinax_env(&[("PATH", &path_var)], args).code(1);
        let want = not_here("git-crypt", "git-crypt");
        assert_eq!((run.stdout.as_str(), run.said()), ("", vec![want.as_str()]), "{args:?}");
    }
    assert_eq!(state(&s).0, "unlocked", "nothing was locked");
    assert_eq!(config(&s, "filter.git-crypt.clean"), filter);
    let run = s.pinax_env(&[("PATH", &path_var)], &["encrypt", "--status"]).ok();
    assert_eq!(
        run.stdout, "state: unlocked\nopens with: a key file alone\n",
        "what does not need git-crypt runs without it"
    );
}

#[test]
fn encrypt_takes_one_mode_and_each_modifier_goes_with_its_own() {
    let s = Sandbox::new();
    s.crypt_store();
    for args in [
        &["encrypt", "--status", "--lock"][..],
        &["encrypt", "--unlock", "--repoint"],
        &["encrypt", "--lock", "--verify-key"],
        &["encrypt", "--repoint", "--verify-key"],
        &["encrypt", "--status", "--verify-key"],
        &["encrypt", "--password", "--lock"],
        &["encrypt", "--password", "--unlock"],
        &["encrypt", "--password", "--status"],
        &["encrypt", "--password", "--repoint"],
        &["encrypt", "--password", "--verify-key"],
    ] {
        s.pinax(args).code(2);
    }
    for mode in ["--lock", "--password"] {
        let run = s.pinax(&["encrypt", mode, "--key-file", "k"]).code(1);
        assert_eq!(run.said(), ["pinax: --key-file goes with --unlock"], "{mode}");
    }
    for mode in ["--lock", "--password", "--repoint", "--verify-key"] {
        let run = s.pinax(&["encrypt", mode, "--json"]).code(1);
        assert_eq!(run.said(), ["pinax: --json goes with --status or --deep"], "{mode}");
    }
    assert_eq!(state(&s).0, "unlocked", "no refused mode ran");
}

const TASK: &str = "aaaaaaaa-0000-4000-8000-000000000001";

const A_FILE: &str = "tasks/open/aaaaaaaa-0000-4000-8000-000000000001.toml";

fn ring() -> serde_json::Value {
    let mut one = task(TASK, 1, &["x"], "");
    one["summary"] = json!("Ring the notary");
    one
}

#[track_caller]
fn holds_no_word_of_it(s: &Sandbox, when: &str) {
    let files = walkdir::WalkDir::new(s.store()).into_iter().map(|file| file.expect("a file"));
    for file in files.filter(|file| file.file_type().is_file()) {
        let bytes = std::fs::read(file.path()).expect("its bytes");
        assert!(!bytes.windows(6).any(|word| word == b"notary"), "{when}: {}", file.path().display());
    }
}

#[test]
fn ac261h_a_lock_leaves_no_task_readable_and_an_unlock_gives_them_back() {
    let s = Sandbox::new();
    s.opted_in_store();
    s.install_hooks();
    let key = s.export_key_at(&s.store(), "store");
    s.tasks(&json!([ring()]));
    let before = s.pinax(&["task", "show", TASK]).ok().stdout;
    assert!(before.contains("Ring the notary"), "{before}");
    for n in 1..=2 {
        assert_eq!(s.pinax(&["encrypt", "--lock"]).ok().stdout, LOCKED, "lock {n}");
        assert!(std::fs::read(s.store().join(A_FILE)).expect("the task's file").starts_with(CRYPT_HEADER), "lock {n}");
        holds_no_word_of_it(&s, &format!("lock {n}"));
        let day = s.day(&[]);
        assert_eq!(day["sources"]["tasks"], json!({"state": "skipped", "detail": "store locked"}), "lock {n}");
        let said = [
            s.pinax(&["day"]).stdout,
            s.pinax(&["day", "--json"]).stdout,
            s.pinax(&["health", "--json", "--no-fetch"]).stdout,
            s.pinax(&["health", "--no-fetch"]).stdout,
        ]
        .concat();
        assert!(!said.contains("notary") && !said.contains("1 open"), "lock {n}: {said}");
        for args in [&["task", "list"][..], &["task", "show", TASK], &["task", "done", TASK], &["task", "add", "a"]] {
            let run = s.pinax(args).code(1);
            assert!(run.stderr.contains("pinax: store is locked"), "lock {n} {args:?}: {}", run.stderr);
        }
        s.pinax(&["encrypt", "--unlock", "--key-file", path(&key)]).ok();
        assert_eq!(s.pinax(&["task", "show", TASK]).ok().stdout, before, "unlock {n}");
        s.pinax(&["task", "start", TASK]).ok();
        s.pinax(&["task", "stop", TASK]).ok();
        s.pinax(&["task", "set", TASK, "--tag", "x"]).ok();
        s.tasks(&json!([ring()]));
    }
}

#[test]
fn ac261h_a_task_written_by_hand_and_not_committed_keeps_the_store_open_as_a_page_does() {
    let s = Sandbox::new();
    s.opted_in_store();
    s.install_hooks();
    s.tasks(&json!([ring()]));
    let edited = format!("notes = \"by hand\"\n{}", s.read(A_FILE));
    s.write(A_FILE, &edited);
    s.pinax(&["encrypt", "--lock"]).code(1);
    assert_eq!(s.read(A_FILE), edited);
    assert_eq!(s.kept_task(TASK)["notes"], "by hand", "the store is still unlocked");
}

#[test]
fn ac261h_a_task_that_git_does_not_have_yet_is_no_task_a_lock_leaves_readable() {
    for ignores in ["", "tasks/\n"] {
        let s = Sandbox::new();
        s.opted_in_store();
        s.install_hooks();
        s.write(A_FILE, OF_BEFORE);
        std::fs::write(s.store().join(".git/info/exclude"), ignores).expect("what git leaves out");
        let said = s.pinax(&["encrypt", "--lock"]).code(1).stderr;
        assert!(said.contains(A_FILE) && said.contains("not committed"), "{said}");
        assert_eq!(
            s.pinax(&["encrypt", "--status"]).ok().stdout.lines().next(),
            Some("state: unlocked"),
            "{ignores:?}"
        );
    }
}

#[test]
fn ac261h_a_lock_that_is_refused_leaves_the_folder_of_a_store_of_before() {
    let s = Sandbox::new();
    let [folder, of_the_folder] = of_before(&s);
    s.git(&["config", "diff.git-crypt.cachetextconv", "true"]).ok();
    s.pinax(&["encrypt", "--lock"]).code(1);
    assert!(folder.exists() && of_the_folder.exists());
}

const OF_BEFORE: &str = "text = \"Ring the notary\"\nstate = \"open\"\n";

fn of_before(s: &Sandbox) -> [PathBuf; 2] {
    s.opted_in_store();
    s.install_hooks();
    s.keeps_on_the_branch(&[(&format!("open/{TASK}.toml"), Some(OF_BEFORE))]);
    s.is_of_23();
    [s.branch_folder(), s.git_dir_of(&s.branch_folder())]
}

#[test]
fn ac261h_a_lock_leaves_no_task_readable_in_a_store_whose_tasks_wait_to_be_moved_and_they_are_moved_after() {
    for is_there in [true, false] {
        let s = Sandbox::new();
        let [folder, of_the_folder] = of_before(&s);
        let key = s.export_key_at(&s.store(), "store");
        if !is_there {
            std::fs::remove_dir_all(&folder).expect("the folder removed by hand");
        }
        assert_eq!(s.pinax(&["encrypt", "--lock"]).ok().stdout, LOCKED, "{is_there}");
        assert!(!folder.exists() && !of_the_folder.exists(), "{is_there}: the folder and its key are gone");
        holds_no_word_of_it(&s, "locked");
        s.pinax(&["encrypt", "--unlock", "--key-file", path(&key)]).ok();
        s.pinax(&["sync"]).ok();
        assert_eq!(s.read(A_FILE), OF_BEFORE, "{is_there}");
    }
}

#[test]
fn ac261h_a_lock_takes_away_the_folder_of_a_store_that_git_crypt_locked() {
    let s = Sandbox::new();
    let [folder, of_the_folder] = of_before(&s);
    s.git_crypt_lock();
    assert!(folder.exists(), "git-crypt knows its own checkout alone");
    let run = s.pinax(&["encrypt", "--lock"]).code(1);
    assert!(run.stderr.contains("pinax: nothing to lock: the store is locked"), "{}", run.stderr);
    assert!(!folder.exists() && !of_the_folder.exists(), "the folder and its key are gone");
}

#[test]
fn ac261h_a_lock_is_refused_while_a_change_no_command_made_waits_in_the_folder_of_a_store_of_before() {
    let s = Sandbox::new();
    let [folder, _] = of_before(&s);
    let file = folder.join(format!("open/{TASK}.toml"));
    std::fs::write(&file, format!("notes = \"by hand\"\n{OF_BEFORE}")).expect("the task's file");
    let run = s.pinax(&["encrypt", "--lock"]).code(1);
    assert!(run.stderr.contains("holds changes no command made, not committed"), "{}", run.stderr);
    assert!(std::fs::read_to_string(&file).expect("the task's file").contains("by hand"));
    assert!(s.read("AGENTS.md").starts_with('#'), "the store is still unlocked");
}

fn words_kept(s: &Sandbox) -> PathBuf {
    s.store().join(".git/pinax/find-v1.db")
}

#[test]
fn ac207j_a_lock_takes_the_search_s_words_away_and_a_locked_store_has_none() {
    let s = Sandbox::new();
    s.opted_in_store();
    s.install_hooks();
    let key = s.export_key_at(&s.store(), "store");
    s.write(PAGE, &(pinax_spec::fm("P", "project", "active", &[], "") + "\nThe pilots wait.\n"));
    s.commit_all("projects: 1 file");
    let found = s.pinax(&["find", "pilots"]).ok().stdout;
    assert!(found.contains("The pilots wait."), "{found}");
    assert!(words_kept(&s).is_file(), "unlocked");
    assert_eq!(s.pinax(&["encrypt", "--lock"]).ok().stdout, LOCKED);
    assert!(!words_kept(&s).exists(), "locked");
    let run = s.pinax(&["find", "pilots"]).code(1);
    assert!(run.stderr.contains("pinax: store is locked"), "{}", run.stderr);
    let doc = s.pinax(&["find", "pilots", "--json"]).ok().json();
    assert_eq!((&doc["store"]["state"], &doc["current"], &doc["records"]), (&json!("locked"), &json!([]), &json!([])));
    assert!(!words_kept(&s).exists(), "a search of a locked store keeps nothing");
    s.pinax(&["encrypt", "--unlock", "--key-file", path(&key)]).ok();
    assert_eq!(s.pinax(&["find", "pilots"]).ok().stdout, found);
}

#[test]
fn ac207j_the_words_go_before_the_lock_and_those_an_earlier_one_left_go_too() {
    let s = Sandbox::new();
    s.opted_in_store();
    s.write(PAGE, "---\ntitle: P\nkind: project\nstatus: active\n---\n\nThe pilots.\n");
    s.pinax(&["find", "pilots"]).ok();
    let run = s.pinax(&["encrypt", "--lock"]).code(1);
    assert!(run.stderr.contains("pinax: git-crypt lock failed: "), "{}", run.stderr);
    assert!(!words_kept(&s).exists(), "they went before git-crypt was asked");

    s.commit_all("projects: 1 file");
    s.pinax(&["find", "pilots"]).ok();
    std::fs::write(words_kept(&s).with_file_name("find-v0.db"), "the pilots").expect("one of another Pinax");
    s.git_crypt_lock();
    assert!(words_kept(&s).exists(), "git-crypt knows nothing of them");
    let run = s.pinax(&["encrypt", "--lock"]).code(1);
    assert!(run.stderr.contains("pinax: nothing to lock: the store is locked"), "{}", run.stderr);
    let left = std::fs::read_dir(s.store().join(".git/pinax")).expect("the folder");
    let left: Vec<_> = left.map(|file| file.expect("a file").file_name()).collect();
    assert!(!left.iter().any(|name| name.to_string_lossy().starts_with("find")), "{left:?}");
}

type Beside = (&'static str, fn(&Sandbox), &'static [&'static str]);

fn is_searched_for_the_first_time(_: &Sandbox) {}

fn was_searched_by_another_version(s: &Sandbox) {
    s.pinax(&["find", "pilots"]).set_up();
    s.search_was_kept_by_another_version();
}

fn was_searched_before_a_page_changed(s: &Sandbox) {
    s.pinax(&["find", "pilots"]).set_up();
    s.write("projects/z.md", &(s.read("projects/z.md") + "\nStill, the pilots wait.\n"));
    s.commit_all("projects: 1 file");
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "strace, which stops a run at what it opens, is Linux's alone")]
fn ac216b_a_search_that_a_lock_falls_beside_is_refused_or_answers_and_leaves_no_words() {
    let (first, last) = ("projects/a.md", "projects/z.md");
    let cases: [Beside; 8] = [
        (SEARCH_DATABASE, is_searched_for_the_first_time, &[]),
        (SEARCH_DATABASE, was_searched_by_another_version, &[]),
        (SEARCH_DATABASE, was_searched_before_a_page_changed, &["--json"]),
        (first, is_searched_for_the_first_time, &["--json"]),
        (first, was_searched_before_a_page_changed, &["--changed", "p"]),
        (last, is_searched_for_the_first_time, &["--json"]),
        (last, was_searched_by_another_version, &["--changed", "p"]),
        (last, was_searched_before_a_page_changed, &[]),
    ];
    for (at, before, more) in cases {
        let s = Sandbox::new();
        s.opted_in_store();
        for name in ["a", "z"] {
            let says = pinax_spec::fm(name, "project", "active", &[], "") + "\nThe pilots wait.\n";
            s.write(&format!("projects/{name}.md"), &says);
        }
        s.commit_all("projects: 2 files");
        before(&s);
        let stopped = s.stopped_as_it_opens(at, &[&["find", "pilots"], more].concat());
        assert_eq!(s.pinax(&["encrypt", "--lock"]).ok().stdout, LOCKED);
        let run = stopped.goes_on();
        s.keeps_no_words(&["projects/", "pilot"]);
        let as_it_said = format!("at {at}, {more:?}: {}{}", run.stdout, run.stderr);
        let is_refused = run.stderr.contains("is still ciphertext — run `pinax encrypt --unlock");
        let is_stopped = run.stderr.contains("pinax: the search's database, .git/pinax/find-v1.db: ");
        match run.code {
            0 => assert!(at == last && run.stdout.contains("The pilots wait."), "{as_it_said}"),
            code => assert!(code == 1 && run.stdout.is_empty(), "{as_it_said}"),
        }
        assert!(run.code == 0 || is_refused || is_stopped && at != first, "{as_it_said}");
    }
}

const GIVEN: &str = "the store has a password now, and its key locked with it is in .git-crypt/password.age: commit that file\n  \
                     pinax commit .git-crypt/password.age\n";

const NOT_THE_COPIES: &str =
    "A copy of the store from before, its history here among them, still opens with the old password.\n";

const ANOTHER: &str = "eleven otters mended a brass kettle";

fn typed_twice(password: &str) -> [(&str, &str); 2] {
    [(OFFERED, password), (AGAIN, password)]
}

#[test]
fn ac262b_an_unlocked_store_is_given_a_password_beside_its_gpg_key_and_then_another() {
    let s = Sandbox::new();
    s.committed_store();
    let fpr = s.gpg_key("main");
    let recipient = s.add_recipient_at(&s.store(), &fpr);
    let gpg_s = std::fs::read(s.store().join(&recipient)).expect("the file");
    assert_eq!(s.typing(&["encrypt", "--password"], &OWN).ok().run.stdout, GIVEN);
    s.pinax(&["commit", LOCKED_KEY]).ok();
    let first = s.read(LOCKED_KEY);
    let made = s.typing(&["encrypt", "--password"], &typed_twice(ANOTHER)).ok();
    assert_eq!(made.run.stdout, format!("{GIVEN}{NOT_THE_COPIES}"));
    assert_ne!(s.read(LOCKED_KEY), first);
    s.pinax(&["commit", LOCKED_KEY]).ok();
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
    assert_eq!(std::fs::read(s.store().join(&recipient)).expect("the file"), gpg_s, "the GPG key's file is as it was");
    s.pinax(&["encrypt", "--verify-key"]).ok();

    s.write_bytes(&recipient, b"not an OpenPGP message\n");
    s.commit_all("store: 1 file");
    s.pinax(&["encrypt", "--lock"]).ok();
    let opened = s.typing(&["encrypt", "--unlock"], &[(ASKED, PASSWORD), (ASKED, ANOTHER)]).ok().run;
    assert_eq!(opened.stderr.matches(NOT_IT).count(), 1, "the old one opens it no more: {}", opened.stderr);
    assert_eq!(state(&s).0, "unlocked");
}

#[test]
fn ac262b_two_that_differ_three_times_over_leave_the_password_there_was() {
    let s = Sandbox::new();
    s.password_store();
    let before = s.tree();
    let apart = [(OFFERED, ANOTHER), (AGAIN, "ten otters")];
    let run = s.typing(&["encrypt", "--password"], &[apart, apart, apart].concat()).code(1).run;
    assert_eq!((run.stdout.as_str(), run.stderr.matches(APART).count()), ("", 3), "{}", run.stderr);
    assert_eq!(s.tree(), before);
}

#[test]
fn ac262b_six_words_are_offered_to_a_store_that_is_given_a_password() {
    let s = Sandbox::new();
    s.password_store();
    let made = s.typing(&["encrypt", "--password"], &TAKEN).ok();
    let words = made.six_words();
    assert!(!made.run.stdout.contains(&words) && !made.run.stderr.contains(&words), "{:?}", made.run);
    s.commit_all("store: 1 file");
    s.pinax(&["encrypt", "--lock"]).ok();
    s.typing(&["encrypt", "--unlock"], &[(ASKED, &words)]).ok();
}

#[test]
fn ac262b_only_an_unlocked_store_is_given_a_password_and_nothing_is_asked_first() {
    let s = Sandbox::new();
    s.password_clone();
    let before = s.tree();
    let run = s.typing(&["encrypt", "--password"], &[]).code(1);
    let refused = "pinax: store is locked (git-crypt): run `pinax encrypt --unlock` in a terminal (needs its password)";
    assert_eq!((run.shown.as_str(), run.run.said()), ("", vec![refused]));
    assert_eq!(s.tree(), before);
    let s = Sandbox::new();
    s.git_init();
    let run = s.typing(&["encrypt", "--password"], &[]).code(1);
    assert!(run.shown.is_empty() && run.run.stderr.contains("this store is not encrypted"), "{}", run.run.stderr);
    assert!(!s.store().join(LOCKED_KEY).exists());
}

#[test]
fn ac262e_a_password_is_given_at_a_terminal_alone() {
    let s = Sandbox::new();
    s.password_store();
    let before = s.tree();
    let refused = "pinax: a password is typed by a person, at a terminal, and there is none here: run `pinax encrypt \
                   --password` in one";
    let typed = format!("{ANOTHER}\n{ANOTHER}\n");
    for run in [s.pinax(&["encrypt", "--password"]), s.pinax_with_input(&["encrypt", "--password"], &typed)] {
        assert_eq!(run.code(1).said(), [refused]);
    }
    s.pinax(&["encrypt", "--password", ANOTHER]).code(2);
    assert_eq!(s.tree(), before);
}

#[test]
fn ac262h_a_lock_says_that_the_copy_of_the_key_in_the_home_opens_the_store_and_locks() {
    let s = Sandbox::new();
    s.crypt_store();
    let copy = s.home().join("pinax.key");
    std::fs::copy(s.other_key(), &copy).expect("another store's key");
    assert_eq!(s.pinax(&["encrypt", "--lock"]).ok().stdout, LOCKED, "another store's key opens nothing here");
    let s = Sandbox::new();
    s.crypt_store();
    let key = s.export_key_at(&s.store(), "store");
    let elsewhere = s.home().join("elsewhere.key");
    std::fs::copy(&key, &elsewhere).expect("a copy elsewhere");
    assert_eq!(s.pinax(&["encrypt", "--lock"]).ok().stdout, LOCKED, "it looks nowhere else");
    s.pinax(&["encrypt", "--unlock", "--key-file", path(&key)]).ok();
    let copy = s.home().join("pinax.key");
    std::fs::copy(&key, &copy).expect("the copy init proposes");
    let said = s.pinax(&["encrypt", "--lock"]).ok().stdout;
    let told = "~/pinax.key is this store's key, and whoever has it opens the store: put it where you keep your \
                secrets, off this computer, then delete it here\n";
    assert_eq!(said, format!("{LOCKED}{told}"));
    assert!(is_ciphertext(&s, PAGE) && copy.is_file());

    let relocks = || {
        s.pinax(&["encrypt", "--unlock", "--key-file", path(&key)]).ok();
        assert_eq!(s.pinax(&["encrypt", "--lock"]).ok().stdout, LOCKED, "what is no key there stops no lock");
    };
    std::fs::write(&copy, "no key\n").expect("written over");
    relocks();
    std::fs::remove_file(&copy).expect("taken away");
    std::fs::create_dir(&copy).expect("a folder of that name");
    relocks();
}
