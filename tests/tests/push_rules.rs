use pinax_spec::typed::{LOCKED_KEY, TAKEN};
use pinax_spec::{BRAIN_GITATTRIBUTES, CRYPT_HEADER, GITATTRIBUTES, GITCRYPT_ATTRIBUTES, GITIGNORE, Run, Sandbox, fm};

const ZERO: &str = "0000000000000000000000000000000000000000";

const KEY: &str = ".git-crypt/keys/default/0/0123456789abcdef0123456789abcdef01234567.gpg";

fn pushed() -> Sandbox {
    let s = Sandbox::new();
    s.opted_in_store();
    s.bare_remote();
    s
}

fn remote(s: &Sandbox) -> String {
    s.root().join("remote.git").display().to_string()
}

fn pre_push(s: &Sandbox, lines: &str) -> Run {
    s.pinax_with_input(&["check", "--pre-push", "origin", &remote(s)], lines)
}

fn id(s: &Sandbox, spec: &str) -> String {
    s.git(&["rev-parse", spec]).ok().stdout.trim().to_owned()
}

fn main_line(local: &str, remote: &str) -> String {
    format!("refs/heads/main {local} refs/heads/main {remote}\n")
}

fn head_line(s: &Sandbox) -> String {
    main_line(&id(s, "HEAD"), &id(s, "origin/main"))
}

fn page(title: &str) -> String {
    fm(title, "project", "active", &[], "")
}

fn commit_page(s: &Sandbox, rel: &str, text: &str) -> String {
    s.stage(rel, text);
    s.commit_past_hooks("projects: 1 file");
    id(s, "HEAD")
}

#[test]
fn ciphertext_with_generated_messages_leaves_in_silence() {
    let s = pushed();
    commit_page(&s, "projects/q.md", &page("Q"));
    commit_page(&s, "projects/r.md", &page("R"));
    let run = pre_push(&s, &head_line(&s)).ok();
    assert_eq!((run.stdout.as_str(), run.said()), ("", vec![]));
}

#[test]
fn a_plaintext_blob_is_refused_naming_the_commit_that_brought_it() {
    let s = pushed();
    s.write("projects/leak.md", &page("Leak"));
    s.add_past_the_filter(&["projects/leak.md"]);
    s.commit_past_hooks("projects: 1 file");
    let leak = id(&s, "HEAD");
    commit_page(&s, "projects/q.md", &page("Q"));
    let run = pre_push(&s, &head_line(&s)).code(1);
    assert_eq!(run.said(), [format!("pinax-gate: {leak} projects/leak.md: not ciphertext")]);
    assert_eq!(run.stdout, "");
}

#[test]
fn a_replace_ref_hides_nothing_a_push_sends() {
    let s = pushed();
    s.write("projects/leak.md", &page("Leak"));
    s.add_past_the_filter(&["projects/leak.md"]);
    s.commit_past_hooks("projects: 1 file");
    let leak = id(&s, "HEAD");
    let clean = s.plumb(&[], "HEAD~1", "projects: 1 file", "refs/heads/clean");
    s.git(&["replace", &leak, &clean]).set_up();
    let run = pre_push(&s, &head_line(&s)).code(1);
    assert_eq!(run.said(), [format!("pinax-gate: {leak} projects/leak.md: not ciphertext")]);
}

#[test]
fn a_message_that_is_not_generated_is_refused() {
    let s = pushed();
    s.commit_past_hooks("notes about the day");
    let notes = id(&s, "HEAD");
    let run = pre_push(&s, &head_line(&s)).code(1);
    assert_eq!(run.said(), [format!("pinax-gate: {notes}: commit message is not generated")]);
}

#[test]
fn only_what_the_remote_lacks_is_judged() {
    let s = pushed();
    s.commit_past_hooks("notes about the day");
    s.git(&["push", "-q", "--no-verify", "origin", "main"]).ok();
    commit_page(&s, "projects/q.md", &page("Q"));
    pre_push(&s, &head_line(&s)).ok();
    let side = s.plumb(&[], "HEAD", "projects: 1 file", "refs/heads/side");
    pre_push(&s, &format!("refs/heads/side {side} refs/heads/side {ZERO}\n")).ok();
}

#[test]
fn the_remote_s_own_id_is_left_out_and_one_not_here_is_no_failure() {
    let s = pushed();
    s.commit_past_hooks("notes about the day");
    let notes = id(&s, "HEAD");
    s.git(&["push", "-q", "--no-verify", "origin", "main"]).ok();
    s.git(&["update-ref", "-d", "refs/remotes/origin/main"]).ok();
    commit_page(&s, "projects/q.md", &page("Q"));
    let run = pre_push(&s, &main_line(&id(&s, "HEAD"), &notes)).ok();
    assert_eq!(run.said(), Vec::<&str>::new(), "the remote's id is here, though no remote-tracking branch holds it");
    let s = pushed();
    commit_page(&s, "projects/q.md", &page("Q"));
    let elsewhere = "2222222222222222222222222222222222222222";
    let run = pre_push(&s, &main_line(&id(&s, "HEAD"), elsewhere)).ok();
    assert_eq!(run.said(), Vec::<&str>::new(), "another machine pushed what is not here");
}

#[test]
fn a_first_push_of_a_store_pinax_wrote_leaves() {
    let s = Sandbox::new();
    s.opted_in_store();
    let remote = remote(&s);
    s.git_in(s.root(), &["init", "-q", "--bare", &remote]).ok();
    s.git(&["remote", "add", "origin", &remote]).ok();
    let run = pre_push(&s, &main_line(&id(&s, "HEAD"), ZERO)).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
}

#[test]
fn each_fixed_file_leaves_in_today_s_form_and_no_other_unreleased_one() {
    let s = pushed();
    let today = [
        (".gitattributes", s.raw_blob(GITATTRIBUTES.as_bytes())),
        (".gitignore", s.raw_blob(GITIGNORE.as_bytes())),
        (".git-crypt/.gitattributes", s.raw_blob(GITCRYPT_ATTRIBUTES.as_bytes())),
    ];
    let mut base = s.plumb(&[(".gitattributes", &s.raw_blob(b"# x\n"))], "HEAD", "projects: 1 file", "refs/heads/base");
    s.git(&["push", "-q", "--no-verify", "origin", "base"]).ok();
    for (path, blob) in &today {
        let side = s.plumb(&[(path, blob)], &base, "projects: 1 file", "refs/heads/side");
        let run = pre_push(&s, &format!("refs/heads/side {side} refs/heads/side {ZERO}\n")).ok();
        assert_eq!(run.said(), Vec::<&str>::new(), "today's {path}");
        base = side;
    }
    for path in [".gitignore", ".git-crypt/.gitattributes"] {
        let plain = s.raw_blob(b"plain\n");
        let bad = s.plumb(&[(path, &plain)], &base, "projects: 1 file", "refs/heads/other");
        let run = pre_push(&s, &format!("refs/heads/other {bad} refs/heads/other {ZERO}\n")).code(1);
        assert_eq!(run.said(), [format!("pinax-gate: {bad} {path}: not a released form of this fixed file")]);
    }
}

#[test]
fn each_line_is_decided_before_the_history_is_read() {
    let s = pushed();
    let head = id(&s, "HEAD");
    let deletion = format!("(delete) {ZERO} refs/heads/side {head}\n");
    pre_push(&s, &deletion).ok();
    let tag = format!("refs/tags/t1 {head} refs/tags/t1 {ZERO}\n");
    let run = pre_push(&s, &format!("{deletion}refs/heads/main\n{tag}")).code(1);
    assert_eq!(run.said(), ["pinax-gate: refs/tags/t1: only branches are pushed"]);
    pre_push(&s, "").ok();
}

#[test]
fn a_locked_or_plain_checkout_pushes_nothing() {
    let s = Sandbox::new();
    s.locked_store();
    let head = id(&s, "HEAD");
    let run = s.pinax_with_input(&["check", "--pre-push", "origin", "x"], &main_line(&head, ZERO)).code(1);
    assert_eq!(run.said(), ["pinax-gate: store is locked (git-crypt): nothing is pushed from a locked checkout"]);
    let s = Sandbox::new();
    s.git_init();
    s.clean_store();
    s.commit_all("store: 2 files");
    let run = s.pinax_with_input(&["check", "--pre-push", "origin", "x"], "").code(1);
    assert_eq!(run.said(), ["pinax-gate: this store is not encrypted: nothing is pushed from it"]);
}

#[test]
fn a_fixed_file_leaves_only_in_a_released_form() {
    let s = pushed();
    let released = s.raw_blob(BRAIN_GITATTRIBUTES.as_bytes());
    let side = s.plumb(&[(".gitattributes", &released)], "HEAD", "projects: 1 file", "refs/heads/side");
    let line = |sha: &str| format!("refs/heads/side {sha} refs/heads/side {ZERO}\n");
    let run = pre_push(&s, &line(&side)).ok();
    assert_eq!(run.said(), Vec::<&str>::new(), "the .gitattributes an adopted store's history holds passes");
    let other = s.raw_blob(b"* -filter\n");
    let bad = s.plumb(&[(".gitattributes", &other)], "HEAD", "projects: 1 file", "refs/heads/other");
    let run = pre_push(&s, &line(&bad)).code(1);
    assert_eq!(run.said(), [format!("pinax-gate: {bad} .gitattributes: not a released form of this fixed file")]);
}

#[test]
fn a_key_file_leaves_only_as_an_openpgp_message() {
    let s = pushed();
    let good = s.raw_blob(b"\x85\x01key");
    let side = s.plumb(&[(KEY, &good)], "HEAD", "projects: 1 file", "refs/heads/side");
    pre_push(&s, &format!("refs/heads/side {side} refs/heads/side {ZERO}\n")).ok();
    let plain = s.raw_blob(b"plain key");
    let bad = s.plumb(&[(KEY, &plain)], "HEAD", "projects: 1 file", "refs/heads/other");
    let run = pre_push(&s, &format!("refs/heads/other {bad} refs/heads/other {ZERO}\n")).code(1);
    assert_eq!(run.said(), [format!("pinax-gate: {bad} {KEY}: not ciphertext")]);
}

#[test]
fn each_blob_that_does_not_decrypt_keeps_its_reason() {
    let s = pushed();
    let page_blob = s.blob("HEAD:projects/p.md");
    let tampered = s.raw_blob(&[page_blob.as_slice(), b"appended\n"].concat());
    let twice = s.filtered_blob("projects/twice.md", &page_blob);
    let empty = s.filtered_blob("resources/empty.md", b"");
    let files = [("projects/bad.md", tampered.as_str()), ("projects/twice.md", &twice), ("resources/empty.md", &empty)];
    let sha = s.plumb(&files, "HEAD", "projects: 3 files", "refs/heads/main");
    let run = pre_push(&s, &head_line(&s)).code(1);
    let mut said = run.said();
    said.sort_unstable();
    assert_eq!(
        said,
        [
            format!("pinax-gate: {sha} projects/bad.md: does not decrypt"),
            format!("pinax-gate: {sha} projects/twice.md: encrypted twice"),
            format!("pinax-gate: {sha} resources/empty.md: empty"),
        ]
    );
}

#[test]
fn a_range_that_cannot_be_read_is_refused() {
    let s = pushed();
    let missing = "1111111111111111111111111111111111111111";
    let run = pre_push(&s, &main_line(missing, &id(&s, "origin/main"))).code(1);
    let said = run.said();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("pinax-gate: refs/heads/main: cannot check what would be pushed: "), "{said:?}");
}

#[test]
fn ac118g_a_modules_part_in_history_is_still_generated_to_a_push() {
    let s = pushed();
    s.commit_past_hooks("modules: 2 files");
    s.commit_past_hooks("projects: 1 file; modules: 1 file, log");
    pre_push(&s, &head_line(&s)).ok();
}

#[test]
fn ac119b_the_history_of_an_adopted_store_leaves_whole_and_is_clean() {
    let s = Sandbox::new();
    s.adopted_store();
    let run = pre_push(&s, &main_line(&id(&s, "HEAD"), ZERO)).ok();
    assert_eq!((run.stdout.as_str(), run.said()), ("", vec![]));
    let run = s.pinax(&["encrypt", "--deep"]).ok();
    assert_eq!(run.said(), Vec::<&str>::new(), "every commit, message and fixed file of it is accepted");
}

#[test]
fn ac162f_a_page_in_the_clear_is_refused_at_the_push_alone_and_the_way_back_it_names_sends_it_encrypted() {
    let s = Sandbox::new();
    s.hooked_store();
    s.bare_remote();
    let sent = s.remote_head();
    let info = s.store().join(".git/info/attributes");
    std::fs::write(&info, "projects/leak*.md !filter !diff\n").expect("info/attributes");
    s.write("projects/leak.md", &page("Leak"));
    let run = s.pinax(&["commit", "--log", "[[leak]]: made", "projects/leak.md"]).ok();
    let leak = id(&s, "HEAD");
    assert_ne!(leak, sent, "the commit is made: no commit looks at the encryption");
    let store = s.store().canonicalize().expect("the store").display().to_string();
    let way_back = format!("git -C {store} reset {leak}~1");
    let told = |run: &Run| {
        assert!(
            run.said().contains(&format!("pinax-gate: {leak} projects/leak.md: not ciphertext").as_str()),
            "{}",
            run.stderr
        );
        for words in ["nothing was sent", "pinax encrypt --status", &way_back, "pinax commit <paths>"] {
            assert!(run.stderr.contains(words), "{words}: {}", run.stderr);
        }
        assert_eq!(s.remote_head(), sent, "nothing is sent");
    };
    told(&run);
    s.write("projects/q.md", &page("Q"));
    told(&s.pinax(&["commit", "projects/q.md"]).ok());
    s.write("projects/leak-too.md", &page("Leak too"));
    let run = s.pinax(&["commit", "projects/leak-too.md"]).ok();
    told(&run);
    let too = format!("pinax-gate: {} projects/leak-too.md: not ciphertext", id(&s, "HEAD"));
    assert!(run.said().contains(&too.as_str()), "{}", run.stderr);
    assert_eq!(run.stderr.matches(" reset ").count(), 1, "one way back, from the first of them: {}", run.stderr);
    told(&s.git(&["push", "-q", "origin", "main"]).code(1));

    std::fs::write(&info, "").expect("info/attributes, mended");
    s.shell(&way_back, &[]).ok();
    assert!(s.read("projects/leak.md").contains("Leak") && s.read("log.md").contains("[[leak]]: made"));
    s.pinax(&["commit", "projects/leak.md", "projects/leak-too.md", "projects/q.md", "log.md"]).ok();
    assert_eq!(s.remote_head(), id(&s, "HEAD"));
    for page in ["leak", "leak-too"] {
        assert!(s.blob(&format!("origin/main:projects/{page}.md")).starts_with(CRYPT_HEADER), "{page}");
    }
}

#[test]
fn ac162f_the_way_back_is_told_when_the_remote_moved_to_a_commit_that_is_not_here() {
    let s = pushed();
    s.write("projects/leak.md", &page("Leak"));
    s.add_past_the_filter(&["projects/leak.md"]);
    s.commit_past_hooks("projects: 1 file");
    let leak = id(&s, "HEAD");
    commit_page(&s, "projects/q.md", &page("Q"));
    let elsewhere = "2222222222222222222222222222222222222222";
    let run = s.pinax_with_input(&["hook", "pre-push", "origin", "x"], &main_line(&id(&s, "HEAD"), elsewhere)).code(1);
    assert!(
        run.said().contains(&format!("pinax-gate: {leak} projects/leak.md: not ciphertext").as_str()),
        "{}",
        run.stderr
    );
    assert!(run.stderr.contains(&format!("reset {leak}~1")), "{}", run.stderr);
}

#[test]
fn ac162f_the_first_commit_of_a_store_is_taken_back_by_the_way_its_refusal_names() {
    let s = Sandbox::new();
    s.hooked_store();
    s.git(&["checkout", "-q", "--orphan", "first"]).ok();
    s.write("projects/p.md", &page("P"));
    s.add_past_the_filter(&["projects/p.md"]);
    s.commit_past_hooks("store: 7 files");
    let remote = remote(&s);
    s.git_in(s.root(), &["init", "-q", "--bare", &remote]).ok();
    s.git(&["remote", "add", "origin", &remote]).ok();
    let run = s.git(&["push", "-q", "origin", "first"]).code(1);
    let way_back = format!("git -C {} update-ref -d HEAD", s.store().canonicalize().expect("the store").display());
    assert!(run.stderr.contains(&way_back) && !run.stderr.contains("~1"), "{}", run.stderr);
    s.shell(&way_back, &[]).ok();
    assert_ne!(s.git(&["rev-parse", "-q", "--verify", "HEAD"]).code, 0);
}

#[test]
fn ac261b_a_task_in_the_clear_is_stopped_at_the_push_and_taken_back_as_any_file_of_the_store() {
    let s = Sandbox::new();
    s.hooked_store();
    s.bare_remote();
    s.pinax(&["task", "add", "kept"]).ok();
    s.write("projects/half.md", "half written\n");
    let of_the_store = |s: &Sandbox| (id(s, "HEAD"), s.remote_head());
    let info = s.store().join(".git/info/attributes");
    std::fs::write(&info, "tasks/open/*.toml !filter !diff\n").expect("info/attributes");
    let before = of_the_store(&s);
    let run = s.pinax(&["task", "add", "leak"]).ok();
    let leak = id(&s, "HEAD");
    assert!(run.stderr.contains(&format!("pinax-gate: {leak} tasks/open/")), "{}", run.stderr);
    assert!(run.stderr.contains(": not ciphertext"), "{}", run.stderr);
    assert_eq!(s.remote_head(), before.1, "nothing is sent");

    std::fs::write(&info, "").expect("info/attributes, mended");
    let ways: Vec<&str> = run.stderr.split('`').filter(|words| words.starts_with("git -C ")).collect();
    let [way_back] = ways[..] else { panic!("one way back: {}", run.stderr) };
    s.shell(way_back, &[]).ok();
    assert_eq!(id(&s, "HEAD"), before.0);
    let listed = s.pinax(&["task", "list"]).ok().stdout;
    assert!(listed.contains("  kept\n") && listed.contains("  leak\n"), "the task is still there: {listed}");
    let again = ["nothing was sent", "pinax encrypt --status", "pinax commit <paths>"];
    assert!(again.iter().all(|words| run.stderr.contains(words)), "{}", run.stderr);
    let left = s.git(&["ls-files", "--others", "--exclude-standard", "--", "tasks"]).ok().stdout;
    let run = s.pinax(&["commit", left.trim()]).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
    assert_eq!(s.remote_head(), id(&s, "HEAD"));
    assert!(s.blob(&format!("origin/main:{}", left.trim())).starts_with(CRYPT_HEADER), "{left}");
    assert_eq!(s.read("projects/half.md"), "half written\n");
}

#[test]
fn ac261b_what_is_in_the_clear_on_another_branch_names_no_way_back_that_moves_the_branch_checked_out() {
    let s = Sandbox::new();
    s.hooked_store();
    s.bare_remote();
    s.git(&["checkout", "-q", "--orphan", "other"]).ok();
    s.write("projects/p.md", &page("P"));
    s.add_past_the_filter(&["projects/p.md"]);
    s.commit_past_hooks("store: 7 files");
    s.git(&["checkout", "-q", "-f", "main"]).ok();
    let run = s.git(&["push", "-q", "origin", "other"]).code(1);
    assert!(run.stderr.contains("not ciphertext") && run.stderr.contains("nothing was sent"), "{}", run.stderr);
    assert!(!run.stderr.contains("reset") && !run.stderr.contains("update-ref"), "{}", run.stderr);
    assert!(run.stderr.contains("refs/heads/other"), "{}", run.stderr);
}

#[test]
fn ac261b_what_is_in_the_clear_on_the_branch_checked_out_names_its_way_back_whatever_name_it_is_sent_to() {
    let s = Sandbox::new();
    s.hooked_store();
    s.bare_remote();
    s.write("projects/p.md", &page("P"));
    s.add_past_the_filter(&["projects/p.md"]);
    s.commit_past_hooks("projects: 1 file");
    let run = s.git(&["push", "-q", "origin", "main:backup"]).code(1);
    assert!(run.stderr.contains(&format!("reset {}~1", id(&s, "HEAD"))), "{}", run.stderr);
}

const LOCKED_WITH_AN_AGE_KEY: &str = "-----BEGIN AGE ENCRYPTED FILE-----
YWdlLWVuY3J5cHRpb24ub3JnL3YxCi0+IFgyNTUxOSBBUUlEQkFVR0J3Z0pDZ3NN
RFE0UEVCRVNFeFFWRmhjWUdSb2JIQjBlSHlBCktDa3FLeXd0TGk4d01USXpORFUy
TnpnNU9qczhQVDQvUUVGQ1EwUkZSa2MKLS0tIFVGRlNVMVJWVmxkWVdWcGJYRjFl
WDJCaFltTmtaV1puYUdscWEyeHRibTgKAAECAwQFBgcICQoLDA0OD2RlZmdoaWpr
bG1ub3BxcnN0dXZ3eHl6e3x9fn+AgYKDhIWGh4iJiouMjY6PkJGSk5SVlpeYmZqb
nJ2en6ChoqOkpaanqKmqq6ytrq+wsbKztLW2t7i5uru8vb6/wMHCw8TFxsc=
-----END AGE ENCRYPTED FILE-----
";

#[test]
fn ac262g_under_the_name_of_the_locked_key_nothing_leaves_but_a_key_locked_with_a_password() {
    let s = Sandbox::new();
    s.password_store();
    s.bare_remote();
    let run = pre_push(&s, &main_line(&id(&s, "HEAD"), ZERO)).ok();
    assert_eq!((run.stdout.as_str(), run.said()), ("", vec![]), "what init wrote is sent");
    s.pinax(&["encrypt", "--deep"]).ok();

    let key = std::fs::read(s.installed_key(&s.store())).expect("the store's key");
    let locked = s.read(LOCKED_KEY).into_bytes();
    let encrypted = s.filtered_blob("projects/key.md", &key);
    let refused = [
        ("the key in the clear", s.raw_blob(&key)),
        ("the key after a locked one", s.raw_blob(&[locked.as_slice(), &key].concat())),
        ("words", s.raw_blob(b"nine herons\n")),
        ("a key locked with another key", s.raw_blob(LOCKED_WITH_AN_AGE_KEY.as_bytes())),
        ("a key encrypted with itself", encrypted),
        ("nothing", s.raw_blob(b"")),
    ];
    for (what, blob) in refused {
        let bad = s.plumb(&[(LOCKED_KEY, &blob)], "HEAD", "store: 1 file", "refs/heads/bad");
        let run = pre_push(&s, &format!("refs/heads/bad {bad} refs/heads/bad {ZERO}\n")).code(1);
        assert_eq!(run.said(), [format!("pinax-gate: {bad} {LOCKED_KEY}: not a key locked with a password")], "{what}");
        let run = s.pinax(&["encrypt", "--deep"]).code(1);
        let deep = format!("pinax-gate: refs/heads/bad: {bad} {LOCKED_KEY}: not a key locked with a password");
        assert_eq!(run.said(), [deep], "{what}");
    }
}

#[test]
fn ac262g_a_key_committed_in_the_clear_is_told_with_the_way_back() {
    let s = Sandbox::new();
    s.password_store();
    s.install_hooks();
    s.bare_remote();
    let sent = s.remote_head();
    s.write_bytes(LOCKED_KEY, &std::fs::read(s.installed_key(&s.store())).expect("the store's key"));
    s.commit_all("store: 1 file");
    let bad = id(&s, "HEAD");
    let run = s.git(&["push", "-q", "origin", "main"]).code(1);
    let store = s.store().canonicalize().expect("the store").display().to_string();
    for words in ["not a key locked with a password", "nothing was sent", &format!("git -C {store} reset {bad}~1")] {
        assert!(run.stderr.contains(words), "{words}: {}", run.stderr);
    }
    assert_eq!(s.remote_head(), sent);

    assert!(run.stderr.contains("lock it with `pinax encrypt --password`"), "{}", run.stderr);
    s.git(&["reset", "-q", &format!("{bad}~1")]).ok();
    s.typing(&["encrypt", "--password"], &TAKEN).ok();
    s.pinax(&["commit", LOCKED_KEY]).ok();
    assert_ne!(s.remote_head(), sent, "what the way back says is sent");
}
