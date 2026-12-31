use std::os::unix::fs::PermissionsExt;

use pinax_spec::typed::OWN;
use pinax_spec::{CRYPT_HEADER, GITATTRIBUTES, PAGE, Sandbox};
use serde_json::{Value, json};

const NO_KEY: &str = "no key on this checkout";
const UNLOCK: &str = "pinax encrypt --unlock (needs its key file: --key-file <file>)";
const REPOINT: &str = "pinax encrypt --repoint";
const PLAIN_REMEDY: &str = "create an encrypted store with `pinax init` and copy its content in";
const LOCKED_REFUSAL: &str =
    "pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs its key file: --key-file <file>)";
const HOOKS_UNLOCK: &str =
    "pinax hooks --install first, then pinax encrypt --unlock (needs its key file: --key-file <file>)";
const HOOKS_REPOINT: &str = "pinax hooks --install first, then pinax encrypt --repoint";
const HOOKS_LOCKED_REFUSAL: &str = "pinax: store is locked (git-crypt): run `pinax hooks --install` first, then `pinax \
                                    encrypt --unlock` (needs its key file: --key-file <file>)";
const HOOKS_REPOINT_REFUSAL: &str =
    "pinax: store is locked (git-crypt): run `pinax hooks --install` first, then `pinax encrypt --repoint`";

fn status(s: &Sandbox) -> Value {
    s.pinax(&["encrypt", "--status", "--json"]).ok().json()
}

fn doc(state: &str, detail: &str, remedy: Option<&str>) -> Value {
    let doc = json!({"state": state, "detail": detail, "remedy": remedy, "hooks": true});
    if ["locked", "unlocked"].contains(&state) { opens_with(doc, &["key-file"]) } else { doc }
}

fn hookless(detail: &str, remedy: &str) -> Value {
    opens_with(json!({"state": "locked", "detail": detail, "remedy": remedy, "hooks": false}), &["key-file"])
}

fn opens_with(mut doc: Value, ways: &[&str]) -> Value {
    doc["opens_with"] = json!(ways);
    doc
}

fn state(s: &Sandbox) -> (String, String, Option<String>) {
    let d = status(s);
    let text = |k: &str| d[k].as_str().map(str::to_owned);
    (text("state").unwrap_or_default(), text("detail").unwrap_or_default(), text("remedy"))
}

fn plain() -> Sandbox {
    let s = Sandbox::new();
    s.git_init();
    s.write("projects/p.md", "# p\n");
    s.commit_all("projects: 1 file");
    s
}

#[test]
fn a_directory_that_is_no_git_repository_is_off() {
    let s = Sandbox::new();
    let run = s.pinax(&["encrypt", "--status"]).ok();
    assert_eq!(run.stdout, "state: off (not a git repository)\n", "no store at all");
    s.write("projects/p.md", "# p\n");
    let run = s.pinax(&["encrypt", "--status"]).ok();
    assert_eq!(run.stdout, "state: off (not a git repository)\n");
    assert_eq!(run.said(), Vec::<&str>::new());
    assert_eq!(status(&s), doc("off", "not a git repository", None));
}

#[test]
fn a_store_inside_another_repository_is_off_when_it_has_no_git_of_its_own() {
    let s = Sandbox::new();
    s.git_init_at(s.root());
    s.write("projects/p.md", "# p\n");
    assert_eq!(status(&s), doc("off", "not a git repository", None), "the parent's repository is not the store's");
}

#[test]
fn a_repository_with_no_sign_of_encryption_is_plain() {
    let s = plain();
    let run = s.pinax(&["encrypt", "--status"]).ok();
    assert_eq!(run.stdout, format!("state: plain\nremedy: {PLAIN_REMEDY}\n"));
    let run = s.pinax(&["encrypt", "--status", "--json"]).ok();
    assert_eq!(
        run.stdout,
        format!(
            "{{\n  \"state\": \"plain\",\n  \"detail\": \"plain\",\n  \"remedy\": \"{PLAIN_REMEDY}\",\n  \
             \"hooks\": true\n}}\n"
        )
    );
    let s = Sandbox::new();
    s.git_init();
    assert_eq!(status(&s), doc("plain", "plain", Some(PLAIN_REMEDY)), "a repository with no commit");
}

#[test]
fn filter_keys_in_the_global_config_do_not_make_a_plain_store_locked() {
    let s = plain();
    let global = s.root().join("gitconfig");
    let global = global.to_str().expect("UTF-8");
    for (key, verb) in [
        ("filter.git-crypt.clean", "clean"),
        ("filter.git-crypt.smudge", "smudge"),
        ("diff.git-crypt.textconv", "diff"),
    ] {
        s.git(&["config", "--file", global, key, &format!("/usr/bin/git-crypt {verb}")]).ok();
    }
    s.git(&["config", "--file", global, "filter.git-crypt.required", "true"]).ok();
    assert_eq!(state(&s).0, "plain");
}

#[test]
fn the_filter_is_read_from_every_scope_the_global_config_included() {
    let s = Sandbox::new();
    s.crypt_store();
    let global = s.root().join("gitconfig");
    let global = global.to_str().expect("UTF-8");
    let clean = s.git(&["config", "--get", "filter.git-crypt.clean"]).ok().stdout.trim().to_owned();
    s.git(&["config", "--file", global, "filter.git-crypt.clean", &clean]).ok();
    s.git(&["config", "--unset", "filter.git-crypt.clean"]).ok();
    assert_eq!(state(&s).0, "unlocked", "the global config's clean filter is the one in force");
}

#[test]
fn a_repository_git_cannot_place_is_locked_with_the_check_remedy() {
    let s = Sandbox::new();
    s.write(".git", "gitdir: /nonexistent/repository\n");
    let store = s.store();
    assert_eq!(
        state(&s),
        (
            "locked".into(),
            "git cannot say where the repository is".into(),
            Some(format!("check the repository: git -C {} status", store.display()))
        )
    );
}

#[test]
fn a_store_with_its_key_and_a_filter_that_runs_is_unlocked() {
    let s = Sandbox::new();
    s.crypt_store();
    let run = s.pinax(&["encrypt", "--status"]).ok();
    assert_eq!(run.stdout, "state: unlocked\nopens with: a key file alone\n");
    assert_eq!(status(&s), doc("unlocked", "unlocked", None));
    std::fs::remove_file(s.store().join(".gitattributes")).expect("removed");
    assert_eq!(state(&s).0, "unlocked", "the key and the filter decide, not the working .gitattributes");
}

#[test]
fn a_clone_without_the_key_is_locked() {
    let s = Sandbox::new();
    s.locked_store();
    let run = s.pinax(&["encrypt", "--status"]).ok();
    assert_eq!(run.stdout, format!("state: locked ({NO_KEY})\nopens with: a key file alone\nremedy: {UNLOCK}\n"));
    assert_eq!(status(&s), doc("locked", NO_KEY, Some(UNLOCK)));
    let ga = s.store().join(".gitattributes");
    let mut bytes = std::fs::read(&ga).expect("read");
    bytes.push(b' ');
    std::fs::write(&ga, bytes).expect("written");
    assert_eq!(status(&s), doc("locked", NO_KEY, Some(UNLOCK)), "its .gitattributes one byte off");
    std::fs::remove_file(&ga).expect("removed");
    assert_eq!(status(&s), doc("locked", NO_KEY, Some(UNLOCK)), "its .gitattributes deleted");
}

#[test]
fn a_clone_without_its_hooks_says_hooks_first() {
    let s = Sandbox::new();
    s.locked_clone();
    let run = s.pinax(&["encrypt", "--status"]).ok();
    assert_eq!(run.stdout, format!("state: locked ({NO_KEY})\nopens with: a key file alone\nremedy: {HOOKS_UNLOCK}\n"));
    assert_eq!(status(&s), hookless(NO_KEY, HOOKS_UNLOCK));
    let run = s.pinax(&["config"]).code(1);
    assert_eq!(run.said(), [HOOKS_LOCKED_REFUSAL], "every refusal says hooks first");
    s.install_hooks();
    assert_eq!(status(&s), doc("locked", NO_KEY, Some(UNLOCK)), "installed, the hooks go in no more");
    assert_eq!(s.pinax(&["config"]).code(1).said(), [LOCKED_REFUSAL]);
    std::fs::remove_file(s.hooks_dir().join("pre-push")).expect("removed");
    assert_eq!(status(&s), hookless(NO_KEY, HOOKS_UNLOCK), "one hook gone fails the check");
}

#[test]
fn only_a_locked_store_judges_its_hooks() {
    let s = plain();
    assert_eq!(status(&s)["hooks"], json!(true), "plain");
    let s = Sandbox::new();
    s.crypt_store();
    assert_eq!(status(&s), doc("unlocked", "unlocked", None), "unlocked, without its hooks");
    assert_eq!(Sandbox::new().pinax(&["encrypt", "--status", "--json"]).ok().json()["hooks"], json!(true), "off");
}

#[test]
fn a_working_gitattributes_that_names_the_filter_is_a_sign() {
    let s = plain();
    s.write(".gitattributes", "*.md filter=git-crypt diff=git-crypt\n");
    assert_eq!(state(&s), ("locked".into(), NO_KEY.into(), Some(HOOKS_UNLOCK.into())));
    s.write(".gitattributes", "*.md filter=git-cryptx\n");
    assert_eq!(state(&s).0, "plain", "another filter's name is no sign");
}

#[test]
fn heads_gitattributes_that_names_the_filter_is_a_sign() {
    let s = plain();
    s.write(".gitattributes", GITATTRIBUTES);
    s.commit_all("store: 1 file");
    std::fs::remove_file(s.store().join(".gitattributes")).expect("removed");
    assert_eq!(state(&s), ("locked".into(), NO_KEY.into(), Some(HOOKS_UNLOCK.into())));
}

#[test]
fn a_git_crypt_directory_in_head_is_a_sign() {
    let s = plain();
    s.write(".git-crypt/.gitattributes", "* !filter !diff\n");
    s.commit_all("store: 1 file");
    std::fs::remove_dir_all(s.store().join(".git-crypt")).expect("removed");
    assert_eq!(state(&s), ("locked".into(), NO_KEY.into(), Some(HOOKS_UNLOCK.into())));
}

#[test]
fn a_tracked_file_that_is_still_ciphertext_is_a_sign() {
    let s = plain();
    let mut cipher = CRYPT_HEADER.to_vec();
    cipher.extend_from_slice(b"\x01\x02 rest");
    s.write_bytes(".gitignore", &cipher);
    s.write_bytes(".gitattributes", &cipher);
    s.commit_all("store: 2 files");
    assert_eq!(state(&s).0, "plain", "the fixed files are plaintext by rule: their bytes are no sign");
    s.write_bytes("raw/x.md", &cipher);
    assert_eq!(state(&s).0, "plain", "an untracked file is no sign");
    s.commit_all("raw: 1 file");
    assert_eq!(state(&s), ("locked".into(), NO_KEY.into(), Some(HOOKS_UNLOCK.into())));
}

#[test]
fn a_filter_that_cannot_run_locks_a_store_whose_key_is_here() {
    let s = Sandbox::new();
    s.crypt_store();
    let filter = |detail: &str| ("locked".to_owned(), format!("the git-crypt filter cannot run ({detail})"));
    let check = |s: &Sandbox, want: (String, String)| {
        let (state, detail, remedy) = state(s);
        assert_eq!((state, detail), want);
        assert_eq!(remedy.as_deref(), Some(HOOKS_REPOINT), "a crypt store without its hooks");
    };
    let clean = s.git(&["config", "--get", "filter.git-crypt.clean"]).ok().stdout.trim().to_owned();

    s.git(&["config", "--unset", "filter.git-crypt.clean"]).ok();
    check(&s, filter("filter.git-crypt.clean is not set"));
    let run = s.pinax(&["encrypt", "--status"]).ok();
    assert_eq!(
        run.stdout,
        format!(
            "state: locked (the git-crypt filter cannot run (filter.git-crypt.clean is not set))\nopens with: \
             a key file alone\nremedy: {HOOKS_REPOINT}\n"
        )
    );

    s.git(&["config", "filter.git-crypt.clean", "cat"]).ok();
    check(&s, filter("filter.git-crypt.clean is not `<absolute git-crypt> clean`: 'cat'"));

    s.git(&["config", "filter.git-crypt.clean", "\"/x clean"]).ok();
    check(&s, filter("filter.git-crypt.clean cannot be read: '\"/x clean'"));

    s.git(&["config", "filter.git-crypt.clean", &clean]).ok();
    assert_eq!(state(&s).0, "unlocked", "mended");

    s.git(&["config", "diff.git-crypt.textconv", "/nonexistent/git-crypt diff"]).ok();
    check(&s, filter("diff.git-crypt.textconv names a missing program: /nonexistent/git-crypt"));
    let textconv = clean.replace(" clean", " diff");
    s.git(&["config", "diff.git-crypt.textconv", &textconv]).ok();

    s.git(&["config", "filter.git-crypt.required", "false"]).ok();
    check(&s, filter("filter.git-crypt.required is not true"));
    s.git(&["config", "filter.git-crypt.required", "maybe"]).ok();
    check(&s, filter("filter.git-crypt.required is not true"));
    s.git(&["config", "filter.git-crypt.required", "yes"]).ok();
    assert_eq!(state(&s).0, "unlocked", "yes is true");

    s.git(&["config", "--unset", "filter.git-crypt.required"]).ok();
    check(&s, filter("filter.git-crypt.required is not true"));
    let config = s.root().join("store/.git/config");
    let mut text = std::fs::read_to_string(&config).expect("the store's config");
    text.push_str("[filter \"git-crypt\"]\n\trequired\n");
    std::fs::write(&config, text).expect("written");
    assert_eq!(s.git(&["config", "--type=bool", "--get", "filter.git-crypt.required"]).ok().stdout, "true\n");
    assert_eq!(state(&s).0, "unlocked", "a key with no value is true");
}

#[test]
fn status_reads_the_filter_and_never_runs_it() {
    let s = Sandbox::new();
    s.crypt_store();
    let log = s.root().join("filter.log");
    let filter = s.root().join("bin").join("git-crypt");
    std::fs::create_dir_all(filter.parent().expect("a parent")).expect("bin");
    std::fs::write(&filter, format!("#!/bin/sh\necho \"$*\" >> '{}'\nexit 1\n", log.display())).expect("the filter");
    std::fs::set_permissions(&filter, std::fs::Permissions::from_mode(0o755)).expect("executable");
    let filter = filter.to_str().expect("UTF-8");
    for (key, verb) in [
        ("filter.git-crypt.clean", "clean"),
        ("filter.git-crypt.smudge", "smudge"),
        ("diff.git-crypt.textconv", "diff"),
    ] {
        s.git(&["config", key, &format!("{filter} {verb}")]).ok();
    }
    assert_eq!(state(&s).0, "unlocked", "a filter that names an executable by absolute path can run");
    s.pinax(&["config"]).ok();
    assert!(!log.exists(), "the filter ran: {}", std::fs::read_to_string(&log).unwrap_or_default());
}

#[test]
fn pinax_git_names_the_git_that_runs() {
    let s = Sandbox::new();
    s.crypt_store();
    let log = s.root().join("git.log");
    let wrapper = s.root().join("bin").join("git");
    std::fs::create_dir_all(wrapper.parent().expect("a parent")).expect("bin");
    std::fs::write(&wrapper, format!("#!/bin/sh\necho \"$*\" >> '{}'\nexec git \"$@\"\n", log.display()))
        .expect("the wrapper");
    std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o755)).expect("executable");
    let s = s.with_env("PINAX_GIT", wrapper.to_str().expect("UTF-8"));
    assert_eq!(state(&s).0, "unlocked");
    let ran = std::fs::read_to_string(&log).unwrap_or_default();
    assert!(!ran.is_empty(), "pinax ran the git PINAX_GIT names");
}

#[test]
fn an_empty_pinax_git_is_the_git_on_path() {
    let s = Sandbox::new();
    s.crypt_store();
    let s = s.with_env("PINAX_GIT", "");
    assert_eq!(state(&s).0, "unlocked");
}

#[test]
fn a_git_that_does_not_run_gives_its_remedy() {
    let s = plain().with_env("PINAX_GIT", "/nonexistent/git");
    let (state, detail, remedy) = state(&s);
    assert_eq!(state, "locked");
    assert!(detail.starts_with("git does not run") && detail.contains("/nonexistent/git"), "{detail}");
    assert_eq!(remedy.as_deref(), Some("set PINAX_GIT to a git that runs, or unset it for the git on PATH"));
    let line = s.pinax(&["day", "--json"]).ok().json()["summary"]["line"].clone();
    assert_eq!(line, "store locked — set PINAX_GIT to a git that runs, or unset it for the git on PATH");
    let run = s.pinax(&["config"]).code(1);
    let said = run.said().join("\n");
    assert!(said.contains("git does not run") && said.contains("PINAX_GIT"), "{said}");
}

#[test]
fn git_variables_inherited_from_a_caller_do_not_move_the_store() {
    let s = plain();
    let other = s.root().join("other");
    s.crypt_store_at(&other);
    let s = s
        .with_env("GIT_DIR", other.join(".git").to_str().expect("UTF-8"))
        .with_env("GIT_WORK_TREE", other.to_str().expect("UTF-8"));
    assert_eq!(state(&s).0, "plain", "the store's own repository, not the caller's");
}

#[test]
fn encrypt_needs_its_mode() {
    let s = Sandbox::new();
    for args in [&["encrypt"][..], &["encrypt", "--json"]] {
        let run = s.pinax(args).code(2);
        assert!(run.stderr.contains("--status"), "the usage error names the mode: {args:?}\n{}", run.stderr);
    }
}

#[test]
fn a_locked_store_refuses_the_commands_that_read_pages() {
    let s = Sandbox::new();
    s.locked_store();
    for args in [&["config"][..], &["config", "--json"], &["config", "--check"]] {
        let run = s.pinax(args).code(1);
        assert_eq!(run.stdout, "", "{args:?}");
        assert_eq!(run.said(), [LOCKED_REFUSAL], "{args:?}");
    }
}

#[test]
fn a_locked_store_still_answers_the_commands_that_read_no_page() {
    let s = Sandbox::new();
    s.locked_store();
    s.pinax(&["config", "--defaults"]).ok();
    assert_eq!(s.pinax(&["today"]).ok().stdout, "2026-01-15\n");
    assert_eq!(s.pinax(&["version"]).code(1).stdout, "cli v24, store unknown (locked)\n");
    s.pinax(&["encrypt", "--status"]).ok();
}

#[test]
fn a_store_whose_filter_cannot_run_refuses_with_the_repoint_remedy() {
    let s = Sandbox::new();
    s.crypt_store();
    s.git(&["config", "--unset", "filter.git-crypt.clean"]).ok();
    let run = s.pinax(&["config"]).code(1);
    assert_eq!(run.said(), [HOOKS_REPOINT_REFUSAL], "a crypt store without its hooks");
    s.install_hooks();
    let run = s.pinax(&["config"]).code(1);
    assert_eq!(run.said(), ["pinax: store is locked (git-crypt): run `pinax encrypt --repoint`"]);
    let (_, _, remedy) = state(&s);
    assert_eq!(remedy.as_deref(), Some(REPOINT));
}

#[test]
fn plain_unlocked_and_off_stores_are_read() {
    plain().pinax(&["config"]).ok();
    let s = Sandbox::new();
    s.crypt_store();
    s.pinax(&["config"]).ok();
    assert!(s.read(PAGE).starts_with("# p"), "the page is plaintext in an unlocked store");
    Sandbox::new().pinax(&["config"]).ok();
}

#[test]
fn ac262i_the_status_says_what_opens_the_store_whether_it_is_locked_or_not() {
    let of = |s: &Sandbox, text: &str, ways: &[&str]| {
        let said = s.pinax(&["encrypt", "--status"]).ok().stdout;
        assert_eq!(said.lines().nth(1), Some(format!("opens with: {text}").as_str()), "{said}");
        assert_eq!(status(s)["opens_with"], json!(ways));
    };
    let s = Sandbox::new();
    s.crypt_store();
    of(&s, "a key file alone", &["key-file"]);
    s.install_hooks();
    let fpr = s.gpg_key("main");
    s.add_recipient_at(&s.store(), &fpr);
    of(&s, "a GPG key", &["gpg"]);
    s.typing(&["encrypt", "--password"], &OWN).ok();
    of(&s, "a GPG key, a password", &["gpg", "password"]);
    s.commit_all("store: 1 file");
    s.pinax(&["encrypt", "--lock"]).ok();
    of(&s, "a GPG key, a password", &["gpg", "password"]);

    let s = Sandbox::new();
    s.password_store();
    of(&s, "a password", &["password"]);
}

#[test]
fn ac262d_every_line_of_a_locked_store_names_what_opens_it() {
    let by_password = Sandbox::new();
    by_password.password_clone();
    let by_gpg = Sandbox::new();
    by_gpg.gpg_locked_clone();
    by_gpg.install_hooks();
    let by_both = Sandbox::new();
    by_both.password_store();
    let fpr = by_both.gpg_key("main");
    by_both.add_recipient_at(&by_both.store(), &fpr);
    by_both.pinax(&["encrypt", "--lock"]).ok();
    for (s, note, ways) in [
        (by_password, "in a terminal (needs its password)", &["password"][..]),
        (by_gpg, "(needs your GPG key)", &["gpg"]),
        (by_both, "in a terminal (needs your GPG key or its password)", &["gpg", "password"]),
    ] {
        let remedy = format!("pinax encrypt --unlock {note}");
        let locked = json!({"state": "locked", "detail": NO_KEY, "remedy": remedy, "hooks": true});
        assert_eq!(status(&s), opens_with(locked, ways));
        let refused = format!("pinax: store is locked (git-crypt): run `pinax encrypt --unlock` {note}");
        for args in [&["q"][..], &["log", "an entry"], &["config"]] {
            assert_eq!(s.pinax(args).code(1).said(), [refused.as_str()], "{args:?}");
        }
        let links = s.pinax(&["links", "--to", "p", "--json"]).json();
        assert_eq!(links["store"]["remedy"], json!(remedy), "{links}");
        let day = s.pinax(&["day", "--json"]).ok().json();
        assert_eq!(day["sources"]["encryption"]["detail"], json!(format!("{NO_KEY} — {remedy}")));
        let health = s.pinax(&["health", "--json", "--no-fetch"]).json();
        let told = health["tokens"].as_array().and_then(|all| all.iter().find(|token| token["key"] == "locked"));
        assert_eq!(told.map(|token| &token["remedy"]), Some(&json!(remedy)), "{health}");
        let hook = s.pinax(&["where", "--hook"]).ok().stdout;
        let line =
            format!("store is locked (git-crypt): pages are ciphertext here — run `pinax encrypt --unlock` {note}");
        assert_eq!(hook.lines().last(), Some(line.as_str()));
        assert!(s.pinax(&["check"]).stderr.contains(note), "a check of a locked store");
    }
}
