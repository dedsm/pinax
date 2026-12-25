use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use pinax_spec::{HOOKS, Sandbox, bin, fm};

const BAD_PAGE: &str = "---\ntitle: Bad\nkind: project\nstatus: sideways\n---\n";

const NOT_INSTALLED: &str = "pinax hooks: commit gate not installed — `pinax hooks --install`:";

const BY_HAND: &str = "pinax: a commit is made with `pinax commit <paths>`, never with `git commit`";

fn pre_commit() -> String {
    format!("#!/bin/sh\n# pinax-hook pre-commit v2\nprintf '%s\\n' '{BY_HAND}' >&2\nexit 1\n")
}

fn shim(target: &str) -> String {
    format!("#!/bin/sh\n# pinax-hook pre-push v2\nexec {target} hook pre-push \"$@\"\n")
}

fn target(text: &str) -> String {
    let line = text.lines().nth(2).unwrap_or_default();
    let tail = " hook pre-push \"$@\"";
    assert!(line.starts_with("exec ") && line.ends_with(tail), "{line:?}");
    line["exec ".len()..line.len() - tail.len()].to_owned()
}

fn real(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|e| panic!("resolving {}: {e}", path.display()))
}

fn shims(s: &Sandbox) -> Vec<(String, u32)> {
    HOOKS
        .iter()
        .map(|name| {
            let path = s.hooks_dir().join(name);
            let mode = fs::metadata(&path).expect("a hook").permissions().mode() & 0o777;
            (fs::read_to_string(&path).expect("a hook's text"), mode)
        })
        .collect()
}

fn listing(dir: &Path) -> Vec<(String, Vec<u8>, u32)> {
    let mut files: Vec<_> = fs::read_dir(dir)
        .expect("the hooks directory")
        .map(|e| {
            let e = e.expect("an entry");
            let mode = e.metadata().expect("its metadata").permissions().mode();
            (e.file_name().to_string_lossy().into_owned(), fs::read(e.path()).expect("its bytes"), mode)
        })
        .collect();
    files.sort();
    files
}

#[track_caller]
fn problems(s: &Sandbox) -> Vec<String> {
    let run = s.pinax(&["hooks", "--check"]).code(1);
    assert_eq!(run.stdout, "");
    let said: Vec<String> = run.said().into_iter().map(str::to_owned).collect();
    assert_eq!(said.first().map(String::as_str), Some(NOT_INSTALLED), "{said:?}");
    said
}

fn hooked() -> Sandbox {
    let s = Sandbox::new();
    s.hooked_store();
    s
}

#[test]
fn ac162e_install_writes_the_two_hooks_and_pins_the_local_hooks_path() {
    let s = Sandbox::new();
    s.opted_in_store();
    let run = s.install_hooks();
    assert_eq!(
        run.stdout,
        format!("installed pre-commit, pre-push in {}\n", real(&s.hooks_dir()).display())
    );
    assert_eq!(run.said(), Vec::<&str>::new());
    let [(by_hand, its_mode), (push, mode)] = shims(&s).try_into().expect("two hooks");
    assert_eq!((by_hand, its_mode), (pre_commit(), 0o755), "no `pinax` is started to refuse a commit");
    let target = target(&push);
    assert_eq!((push, mode), (shim(&target), 0o755));
    assert_eq!(real(Path::new(&target)), real(&bin()), "it runs this binary");
    let mut names: Vec<String> = listing(&s.hooks_dir()).into_iter().map(|(name, ..)| name).collect();
    names.retain(|name| !name.ends_with(".sample"));
    assert_eq!(names, HOOKS, "no hook runs after a commit");
    let pinned = s.git(&["config", "--local", "--get", "core.hooksPath"]).ok().stdout.trim().to_owned();
    assert!(Path::new(&pinned).is_absolute(), "{pinned}");
    assert_eq!(real(Path::new(&pinned)), real(&s.hooks_dir()));
}

#[test]
fn install_again_changes_nothing_and_check_says_installed() {
    let s = hooked();
    let before = shims(&s);
    s.install_hooks();
    assert_eq!(shims(&s), before);
    for args in [&["hooks", "--check"][..], &["hooks"]] {
        let run = s.pinax(args).ok();
        assert_eq!(run.stdout, "hooks: installed\n", "{args:?}");
        assert_eq!(run.said(), Vec::<&str>::new(), "{args:?}");
    }
    let run = s.pinax(&["hooks", "--install", "--check"]).ok();
    assert!(run.stdout.starts_with("installed pre-commit, pre-push in "), "{}", run.stdout);
    assert_eq!(shims(&s), before, "both flags: install, then check");
}

#[test]
fn a_broken_hook_blocks_pinax_commit_until_install_mends_it() {
    let s = hooked();
    let pre = s.hooks_dir().join("pre-commit");
    fs::write(&pre, "#!/bin/sh\nexit 0\n").expect("written");
    fs::set_permissions(&pre, fs::Permissions::from_mode(0o644)).expect("its mode");
    let said = problems(&s);
    assert!(said.contains(&"  pre-commit: not executable".to_owned()), "{said:?}");
    assert!(said.contains(&"  pre-commit: no `# pinax-hook pre-commit v2` marker".to_owned()), "{said:?}");

    s.pinax(&["new", "project", "p0", "--status", "active"]).ok();
    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    let run = s.pinax(&["commit", "projects/p0.md"]).code(1);
    assert_eq!(
        run.said(),
        [
            "pinax: commit gate not installed: run `pinax hooks --install`",
            "  pre-commit: not executable",
            "  pre-commit: no `# pinax-hook pre-commit v2` marker",
        ]
    );
    assert_eq!(s.git(&["rev-parse", "HEAD"]).ok().stdout, head);
    assert_eq!(s.git(&["diff", "--cached", "--name-only"]).ok().stdout, "", "nothing staged");

    s.install_hooks();
    s.pinax(&["hooks", "--check"]).ok();
    assert!(fs::read_to_string(&pre).expect("the shim").contains("# pinax-hook pre-commit v2"));
    s.pinax(&["commit", "projects/p0.md"]).ok();
    let index = s.git(&["show", "--textconv", "HEAD:index.md"]).ok().stdout;
    assert!(index.contains("[[p0]]"), "the commit regenerated the index: {index}");
}

#[test]
fn a_store_without_hooks_refuses_pinax_commit() {
    let s = Sandbox::new();
    s.opted_in_store();
    s.write("projects/p0.md", &fm("P0", "project", "active", &[], ""));
    let run = s.pinax(&["commit", "projects/p0.md"]).code(1);
    let said = run.said();
    assert_eq!(said[0], "pinax: commit gate not installed: run `pinax hooks --install`");
    assert_eq!(
        said[1..],
        ["  pre-commit: missing", "  pre-push: missing"]
    );
}

#[test]
fn another_program_s_shims_are_replaced() {
    let s = Sandbox::new();
    s.opted_in_store();
    fs::create_dir_all(s.hooks_dir()).expect("the hooks directory");
    for name in HOOKS {
        let path = s.hooks_dir().join(name);
        let text = format!("#!/bin/sh\n# other-hook {name} v1\nexec /nix/store/x-other/bin/other hook {name} \"$@\"\n");
        fs::write(&path, text).expect("the other shim");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("its mode");
    }
    let said = problems(&s);
    for name in HOOKS {
        assert!(said.contains(&format!("  {name}: no `# pinax-hook {name} v2` marker")), "{said:?}");
    }
    s.install_hooks();
    let [(by_hand, _), (push, _)] = shims(&s).try_into().expect("two hooks");
    assert_eq!((by_hand, &push), (pre_commit(), &shim(&target(&push))));
    s.pinax(&["hooks", "--check"]).ok();
}

#[test]
fn a_directory_that_is_no_git_repository_is_refused() {
    let s = Sandbox::new();
    fs::create_dir_all(s.store()).expect("the store");
    for args in [&["hooks", "--install"][..], &["hooks", "--check"]] {
        let run = s.pinax(args).code(1);
        assert_eq!(run.stdout, "", "{args:?}");
        assert_eq!(run.said(), [format!("pinax: {} is not a git repository", s.store().display())], "{args:?}");
    }
    assert!(!s.store().join(".git").exists());
}

#[test]
fn check_names_every_problem_and_repairs_nothing() {
    let s = hooked();
    let dir = s.hooks_dir();
    fs::write(dir.join("pre-commit"), "#!/bin/sh\n# pinax-hook pre-commit v2\nexit 0\n").expect("written");
    fs::write(
        dir.join("pre-push"),
        "#!/bin/sh\n# pinax-hook pre-push v2\nexec /nonexistent/pinax hook pre-push \"$@\"\n",
    )
    .expect("written");
    fs::set_permissions(dir.join("pre-push"), fs::Permissions::from_mode(0o644)).expect("its mode");
    let before = listing(&dir);
    assert_eq!(
        problems(&s),
        [
            NOT_INSTALLED,
            "  pre-commit: not the hook pinax writes",
            "  pre-push: not executable",
            "  pre-push: /nonexistent/pinax does not exist",
        ]
    );
    let after = listing(&dir);
    assert_eq!(after, before, "--check never repairs");
}

#[test]
fn a_git_that_cannot_say_where_it_runs_hooks_from_is_a_problem() {
    let s = hooked();
    let s = s.with_failing_git("--git-path");
    let said = problems(&s);
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[1].starts_with("  git cannot say where it runs hooks from: "), "{said:?}");
    assert!(said[1].contains("simulated --git-path failure"), "{said:?}");
}

#[test]
fn git_must_run_the_store_s_own_hooks_directory() {
    let s = hooked();
    let elsewhere = s.root().join("elsewhere-hooks");
    fs::create_dir_all(&elsewhere).expect("another hooks directory");
    let elsewhere = elsewhere.to_str().expect("UTF-8").to_owned();
    let global = s.root().join("gitconfig");
    s.git(&["config", "--file", global.to_str().expect("UTF-8"), "core.hooksPath", &elsewhere]).ok();

    let runs_from = s.git(&["rev-parse", "--git-path", "hooks"]).ok().stdout.trim().to_owned();
    assert_eq!(real(&s.store().join(runs_from)), real(&s.hooks_dir()));
    s.pinax(&["hooks", "--check"]).ok();
    s.stage("projects/bad.md", BAD_PAGE);
    let run = s.git(&["commit", "-qm", "projects: 1 file"]).code(1);
    assert_eq!(run.said(), [BY_HAND]);

    s.git(&["config", "--local", "core.hooksPath", &elsewhere]).ok();
    let moved = format!(
        "  git runs hooks from {}, not {} — core.hooksPath is set elsewhere (`pinax hooks --install` pins it for \
         this store)",
        real(Path::new(&elsewhere)).display(),
        real(&s.hooks_dir()).display()
    );
    assert_eq!(problems(&s), [NOT_INSTALLED, &moved]);

    s.git(&["config", "--local", "--unset", "core.hooksPath"]).ok();
    assert_eq!(problems(&s), [NOT_INSTALLED, &moved]);
    s.install_hooks();
    s.pinax(&["hooks", "--check"]).ok();
}

#[test]
fn an_unknown_hook_is_refused() {
    let s = hooked();
    let run = s.hook(&["post-merge"], &[]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(run.said(), ["pinax: unknown hook 'post-merge' (hooks: pre-push)"]);
}

#[test]
fn ac162e_a_git_commit_made_by_hand_is_refused_in_words_that_name_pinax_commit_and_starts_no_pinax() {
    let s = hooked();
    let page = fm("P1", "project", "active", &[], "");
    s.stage("projects/p1.md", &page);
    let before = (s.git(&["rev-parse", "HEAD"]).ok().stdout, s.git(&["diff", "--cached", "--name-only"]).ok().stdout);
    for args in [&["commit", "-qm", "projects: 1 file"][..], &["commit", "-qam", "notes"]] {
        let run = s.git(args).code(1);
        assert_eq!(run.said(), [BY_HAND], "{args:?}");
    }
    let after = (s.git(&["rev-parse", "HEAD"]).ok().stdout, s.git(&["diff", "--cached", "--name-only"]).ok().stdout);
    assert_eq!(after, before);
    for name in ["pre-commit", "commit-msg", "post-commit"] {
        let run = s.hook(&[name], &[]).code(1);
        assert_eq!(run.said(), [format!("pinax: unknown hook '{name}' (hooks: pre-push)")]);
    }
    s.pinax(&["commit", "projects/p1.md"]).ok();
}

#[test]
fn pre_push_judges_what_git_would_send() {
    let s = hooked();
    s.bare_remote();
    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned();
    let zero = "0".repeat(40);
    let lines = format!("refs/tags/t1 {head} refs/tags/t1 {zero}\n");
    let remote = s.root().join("remote.git");
    for args in [vec!["pre-push", "origin", remote.to_str().expect("UTF-8")], vec!["pre-push"]] {
        let mut all = vec!["hook"];
        all.extend(&args);
        let run = s.pinax_with_input(&all, &lines).code(1);
        assert_eq!(run.said(), ["pinax-gate: refs/tags/t1: only branches are pushed"], "{args:?}");
    }
    let lines = format!("refs/heads/main {head} refs/heads/main {zero}\n");
    let run = s.pinax_with_input(&["hook", "pre-push", "origin", "url"], &lines).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
}

#[test]
fn ac162e_the_hooks_an_older_pinax_wrote_are_named_and_taken_away_and_nobody_else_s_is() {
    let s = hooked();
    let program = bin().display().to_string();
    for name in ["pre-commit", "commit-msg", "pre-push", "post-commit"] {
        let path = s.hooks_dir().join(name);
        let text = format!("#!/bin/sh\n# pinax-hook {name} v1\nexec {program} hook {name} \"$@\"\n");
        fs::write(&path, text).expect("written");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("its mode");
    }
    fs::write(s.hooks_dir().join("post-merge"), "#!/bin/sh\nexit 0\n").expect("a hook of the person's own");
    let run = s.pinax(&["hooks", "--check"]).code(1);
    assert_eq!(
        run.said()[1..],
        [
            "  pre-commit: no `# pinax-hook pre-commit v2` marker",
            "  pre-push: no `# pinax-hook pre-push v2` marker",
            "  commit-msg: an older pinax wrote it, and no such hook is run any more",
            "  post-commit: an older pinax wrote it, and no such hook is run any more",
        ]
    );
    s.pinax(&["hooks", "--install"]).ok();
    for name in ["commit-msg", "post-commit"] {
        assert!(!s.hooks_dir().join(name).exists(), "{name}");
    }
    assert!(s.hooks_dir().join("post-merge").exists());
    s.pinax(&["hooks", "--check"]).ok();
    s.write("projects/p1.md", &fm("P1", "project", "active", &[], ""));
    s.pinax(&["commit", "projects/p1.md"]).ok();
}
