//! `pinax hooks [--install|--check]` and `pinax hook NAME [args]` (ST21; brain.py 12417–12731: `_hook_shim`,
//! `_shim_target`, `_hooks_dir`, `_hooks_problems`, `_install_hooks`, `cmd_hooks`, the four `_hook_*` and
//! `cmd_hook`; the cases of test_fast_hooks and test_slow_hooks' Install, Check and PreCommit, renamed).
//!
//! `--install` writes a three-line shim per hook into the store's hooks directory, executable, and pins the store's
//! own `core.hooksPath` to it, so a global one cannot divert git elsewhere; it rewrites a shim only when its text
//! differs (brain's shims included). `--check` (and `hooks` alone) names every reason git would not run them and
//! repairs nothing. `pinax hook <name>` is what a shim runs: it works on the repository git runs it in (its top
//! level, whatever PINAX_DIR says). pre-commit regenerates the generated files from the staged tree in silence, then
//! runs the commit gate, whose verdict alone decides; commit-msg judges the message file (G6); pre-push judges what
//! git would send (P1). The push after a commit is `hook_post_commit.rs`'s.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use pinax_spec::{HOOKS, Run, Sandbox, bin, fm};

/// A page `check` refuses: its status is none of the schema's.
const BAD_PAGE: &str = "---\ntitle: Bad\nkind: project\nstatus: sideways\n---\n";

/// The first line `hooks --check` says when a hook would not run.
const NOT_INSTALLED: &str = "pinax hooks: commit gate not installed — `pinax hooks --install`:";

/// The shim `hooks --install` writes for `name`: the marker, and the line that runs this binary's `hook <name>`.
fn shim(name: &str, target: &str) -> String {
    format!("#!/bin/sh\n# pinax-hook {name} v1\nexec {target} hook {name} \"$@\"\n")
}

/// The words a shim's `exec` line runs before ` hook <name> "$@"`.
fn target(text: &str, name: &str) -> String {
    let line = text.lines().nth(2).unwrap_or_default();
    let tail = format!(" hook {name} \"$@\"");
    assert!(line.starts_with("exec ") && line.ends_with(&tail), "{line:?}");
    line["exec ".len()..line.len() - tail.len()].to_owned()
}

/// The path a file names, its links resolved.
fn real(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|e| panic!("resolving {}: {e}", path.display()))
}

/// Each hook's text and mode.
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

/// Every file of `dir`: its name, bytes and mode, by name.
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

/// `pinax hooks --check`, failing: what it said.
#[track_caller]
fn problems(s: &Sandbox) -> Vec<String> {
    let run = s.pinax(&["hooks", "--check"]).code(1);
    assert_eq!(run.stdout, "");
    let said: Vec<String> = run.said().into_iter().map(str::to_owned).collect();
    assert_eq!(said.first().map(String::as_str), Some(NOT_INSTALLED), "{said:?}");
    said
}

/// A store opted in to fixed-clock commits, its hooks installed.
fn hooked() -> Sandbox {
    let s = Sandbox::new();
    s.hooked_store();
    s
}

// ------------------------------------------------------------------ hooks --install

#[test]
fn install_writes_a_shim_per_hook_and_pins_the_local_hooks_path() {
    let s = Sandbox::new();
    s.opted_in_store();
    let run = s.install_hooks();
    assert_eq!(
        run.stdout,
        format!("installed pre-commit, commit-msg, pre-push, post-commit in {}\n", real(&s.hooks_dir()).display())
    );
    assert_eq!(run.said(), Vec::<&str>::new());
    for (name, (text, mode)) in HOOKS.iter().zip(shims(&s)) {
        let target = target(&text, name);
        assert_eq!(text, shim(name, &target), "{name}");
        assert_eq!(real(Path::new(&target)), real(&bin()), "{name} runs this binary");
        assert_eq!(mode, 0o755, "{name}");
    }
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
    assert!(run.stdout.starts_with("installed pre-commit, commit-msg, pre-push, post-commit in "), "{}", run.stdout);
    assert_eq!(shims(&s), before, "both flags: install, then check, as brain's");
}

#[test]
fn a_broken_hook_blocks_pinax_commit_until_install_mends_it() {
    let s = hooked();
    let pre = s.hooks_dir().join("pre-commit");
    fs::write(&pre, "#!/bin/sh\nexit 0\n").expect("written");
    fs::set_permissions(&pre, fs::Permissions::from_mode(0o644)).expect("its mode");
    let said = problems(&s);
    assert!(said.contains(&"  pre-commit: not executable".to_owned()), "{said:?}");
    assert!(said.contains(&"  pre-commit: no `# pinax-hook pre-commit v1` marker".to_owned()), "{said:?}");

    // `pinax commit` refuses: the commit would skip its gate.
    s.pinax(&["new", "project", "p0", "--status", "active"]).ok();
    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    let run = s.pinax(&["commit", "projects/p0.md"]).code(1);
    assert_eq!(
        run.said(),
        [
            "pinax: commit gate not installed: run `pinax hooks --install`",
            "  pre-commit: not executable",
            "  pre-commit: no `# pinax-hook pre-commit v1` marker",
        ]
    );
    assert_eq!(s.git(&["rev-parse", "HEAD"]).ok().stdout, head);
    assert_eq!(s.git(&["diff", "--cached", "--name-only"]).ok().stdout, "", "nothing staged");

    s.install_hooks();
    s.pinax(&["hooks", "--check"]).ok();
    assert!(fs::read_to_string(&pre).expect("the shim").contains("# pinax-hook pre-commit v1"));
    s.pinax(&["commit", "projects/p0.md"]).ok();
    let index = s.git(&["show", "--textconv", "HEAD:index.md"]).ok().stdout;
    assert!(index.contains("[[p0]]"), "the mended pre-commit regenerated the index: {index}");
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
        said[1..5],
        ["  pre-commit: missing", "  commit-msg: missing", "  pre-push: missing", "  post-commit: missing"]
    );
}

#[test]
fn brain_s_shims_are_replaced() {
    let s = Sandbox::new();
    s.opted_in_store();
    fs::create_dir_all(s.hooks_dir()).expect("the hooks directory");
    for name in HOOKS {
        let path = s.hooks_dir().join(name);
        let text = format!("#!/bin/sh\n# brain-hook {name} v1\nexec /nix/store/x-brain/bin/brain hook {name} \"$@\"\n");
        fs::write(&path, text).expect("brain's shim");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("its mode");
    }
    let said = problems(&s);
    for name in HOOKS {
        assert!(said.contains(&format!("  {name}: no `# pinax-hook {name} v1` marker")), "{said:?}");
    }
    s.install_hooks();
    for (name, (text, _)) in HOOKS.iter().zip(shims(&s)) {
        assert_eq!(text, shim(name, &target(&text, name)), "{name}");
    }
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

// ------------------------------------------------------------------ hooks --check

#[test]
fn check_names_every_problem_and_repairs_nothing() {
    let s = hooked();
    let dir = s.hooks_dir();
    fs::write(dir.join("pre-commit"), "#!/bin/sh\n# pinax-hook pre-commit v1\necho hi\n").expect("written");
    fs::write(dir.join("commit-msg"), "#!/bin/sh\nexec true\n").expect("written");
    fs::write(
        dir.join("pre-push"),
        "#!/bin/sh\n# pinax-hook pre-push v1\nexec /nonexistent/pinax hook pre-push \"$@\"\n",
    )
    .expect("written");
    fs::set_permissions(dir.join("pre-push"), fs::Permissions::from_mode(0o644)).expect("its mode");
    fs::remove_file(dir.join("post-commit")).expect("removed");
    let before = listing(&dir);
    assert_eq!(
        problems(&s),
        [
            NOT_INSTALLED,
            "  pre-commit: no `exec … hook pre-commit` line",
            "  commit-msg: no `# pinax-hook commit-msg v1` marker",
            "  pre-push: not executable",
            "  pre-push: /nonexistent/pinax does not exist",
            "  post-commit: missing",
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

    // A global core.hooksPath does not divert the store's hooks: the local pin wins, and the gate really runs.
    let runs_from = s.git(&["rev-parse", "--git-path", "hooks"]).ok().stdout.trim().to_owned();
    assert_eq!(real(&s.store().join(runs_from)), real(&s.hooks_dir()));
    s.pinax(&["hooks", "--check"]).ok();
    s.stage("projects/bad.md", BAD_PAGE);
    let run = s.git(&["commit", "-qm", "projects: 1 file"]);
    assert_ne!(run.code, 0, "the gate refused the commit");
    assert!(run.stderr.contains("error: projects/bad.md: status 'sideways' not in"), "{}", run.stderr);

    // The store's own core.hooksPath elsewhere.
    s.git(&["config", "--local", "core.hooksPath", &elsewhere]).ok();
    let moved = format!(
        "  git runs hooks from {}, not {} — core.hooksPath is set elsewhere (`pinax hooks --install` pins it for \
         this store)",
        real(Path::new(&elsewhere)).display(),
        real(&s.hooks_dir()).display()
    );
    assert_eq!(problems(&s), [NOT_INSTALLED, &moved]);

    // The global one, with the store's own value removed.
    s.git(&["config", "--local", "--unset", "core.hooksPath"]).ok();
    assert_eq!(problems(&s), [NOT_INSTALLED, &moved]);
    s.install_hooks();
    s.pinax(&["hooks", "--check"]).ok();
}

// ------------------------------------------------------------------ hook

#[test]
fn an_unknown_hook_is_refused() {
    let s = hooked();
    let run = s.hook(&["post-merge"], &[]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(run.said(), ["pinax: unknown hook 'post-merge' (hooks: pre-commit, commit-msg, pre-push, post-commit)"]);
}

#[test]
fn the_hooks_run_under_git_and_pre_commit_regenerates_the_index_from_the_staged_tree() {
    let s = hooked();
    s.pinax(&["new", "project", "p0", "--status", "active"]).ok();
    s.pinax(&["commit", "projects/p0.md"]).ok();
    let index = s.git(&["show", "--textconv", "HEAD:index.md"]).ok().stdout;
    assert!(index.contains("[[p0]]"), "{index}");
}

/// `pinax hook pre-commit` from a directory inside the store (`projects/`), PINAX_DIR naming another directory: the
/// hook judges the repository it runs in, from its top level.
fn pre_commit(s: &Sandbox, env: &[(&str, &str)]) -> Run {
    let other = s.root().join("other");
    fs::create_dir_all(&other).expect("another directory");
    let mut all = vec![("PINAX_DIR", other.to_str().expect("UTF-8"))];
    all.extend_from_slice(env);
    s.hook_in(&s.store().join("projects"), &["pre-commit"], &all)
}

#[test]
fn pre_commit_judges_the_repository_it_runs_in() {
    let s = hooked();
    s.stage("projects/bad.md", BAD_PAGE);
    let run = pre_commit(&s, &[]).code(1);
    assert_eq!(run.stdout, "");
    assert!(run.stderr.contains("error: projects/bad.md: status 'sideways' not in"), "{}", run.stderr);
    s.git(&["rm", "-q", "--cached", "projects/bad.md"]).ok();
    fs::remove_file(s.store().join("projects/bad.md")).expect("removed");

    s.stage("projects/p1.md", &fm("P1", "project", "active", &[], ""));
    // Another session's page, written and not staged: no part of this commit's catalog.
    s.write("projects/unstaged.md", &fm("Unstaged", "project", "active", &[], ""));
    let run = pre_commit(&s, &[]).ok();
    assert_eq!((run.stdout.as_str(), run.said()), ("", Vec::<&str>::new()), "the reindex is silent");
    assert_eq!(s.git(&["diff", "--cached", "--name-only"]).ok().stdout, "index.md\nprojects/p1.md\n");
    let index = s.git(&["show", "--textconv", ":index.md"]).ok().stdout;
    assert!(index.contains("[[p1]]"), "the staged index lists the staged page: {index}");
    assert!(!index.contains("[[unstaged]]"), "and not the page no one staged: {index}");
}

#[test]
fn a_reindex_that_fails_is_not_the_gate_s_verdict() {
    let s = hooked();
    // The reindex writes its blobs with `hash-object -w`; the gate never does.
    let git = s.failing_git("hash-object");
    let git = git.to_str().expect("UTF-8");
    s.stage("projects/bad.md", BAD_PAGE);
    let run = pre_commit(&s, &[("PINAX_GIT", git)]).code(1);
    assert!(run.stderr.contains("error: projects/bad.md: status 'sideways' not in"), "{}", run.stderr);
    assert!(!run.stderr.contains("simulated"), "{}", run.stderr);
    s.git(&["rm", "-q", "--cached", "projects/bad.md"]).ok();
    fs::remove_file(s.store().join("projects/bad.md")).expect("removed");

    s.stage("projects/p1.md", &fm("P1", "project", "active", &[], ""));
    let run = pre_commit(&s, &[("PINAX_GIT", git)]).ok();
    assert_eq!((run.stdout.as_str(), run.said()), ("", Vec::<&str>::new()));
    assert_eq!(s.git(&["diff", "--cached", "--name-only"]).ok().stdout, "projects/p1.md\n", "nothing regenerated");
}

#[test]
fn commit_msg_judges_the_message_file() {
    let s = hooked();
    let run = s.hook(&["commit-msg"], &[]).code(1);
    assert_eq!(run.said(), ["error: the commit-msg hook needs the message file"]);
    let file = s.root().join("COMMIT_EDITMSG");
    let file = file.to_str().expect("UTF-8");
    fs::write(file, "projects: 1 file\n").expect("a message");
    let run = s.hook(&["commit-msg", file], &[]).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
    fs::write(file, "notes\n").expect("a message");
    let run = s.hook(&["commit-msg", file], &[]).code(1);
    let check = s.pinax(&["check", "--commit-msg", file]).code(1);
    assert_eq!(run.said(), check.said(), "G6, as check --commit-msg says it");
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
