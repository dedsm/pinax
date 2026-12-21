//! git repositories in the sandbox: the store made one, and its changes committed.

use std::fs;
use std::path::Path;

use crate::{Run, Sandbox, SetUp};

// Every commit the harness makes for a test's setup skips git's automatic maintenance, which a commit otherwise starts
// after it: a test's repository never grows enough to need it, and it costs each setup commit processes.
const NO_MAINTENANCE: [&str; 2] = ["-c", "maintenance.auto=false"];

impl Sandbox {
    /// `git <args>` from `cwd`, with the sandbox's environment.
    pub fn git_in(&self, cwd: &Path, args: &[&str]) -> Run {
        self.runner("git").cwd(cwd).run(args)
    }

    /// Makes `dir` (and its parents) a new git repository on `main`.
    #[track_caller]
    pub fn git_init_at(&self, dir: &Path) {
        fs::create_dir_all(dir).set_up(&format!("making {}", dir.display()));
        self.git_in(dir, &["init", "-q"]).set_up();
    }

    /// Makes the store's path a new git repository.
    #[track_caller]
    pub fn git_init(&self) {
        self.git_init_at(&self.store());
    }

    /// Stages every change in the repository at `dir` and commits it with `message`.
    #[track_caller]
    pub fn commit_all_at(&self, dir: &Path, message: &str) {
        self.git_in(dir, &["add", "-A"]).set_up();
        self.git_in(dir, &[&NO_MAINTENANCE[..], &["commit", "-q", "-m", message]].concat()).set_up();
    }

    /// Stages every change in the store and commits it with `message`.
    #[track_caller]
    pub fn commit_all(&self, message: &str) {
        self.commit_all_at(&self.store(), message);
    }

    /// `git <args>` in the store, with `env` set beside the sandbox's environment.
    pub fn git_env(&self, env: &[(&str, &str)], args: &[&str]) -> Run {
        self.runner("git").cwd(&self.store()).env(env).run(args)
    }

    /// `git <args>` in the store, authored and committed at noon UTC on `date` (YYYY-MM-DD; GIT_AUTHOR_DATE and
    /// GIT_COMMITTER_DATE), no hook run: a merge or a commit of a history whose dates the test chooses.
    pub fn git_on(&self, date: &str, args: &[&str]) -> Run {
        let at = format!("{date}T12:00:00+00:00");
        let argv: Vec<&str> =
            NO_MAINTENANCE.into_iter().chain(["-c", "core.hooksPath=/dev/null"]).chain(args.iter().copied()).collect();
        self.git_env(&[("GIT_AUTHOR_DATE", &at), ("GIT_COMMITTER_DATE", &at)], &argv)
    }

    /// The same sandbox, its git (PINAX_GIT) the git on PATH, except that a run naming `word` fails as git fails
    /// (`failing_git`).
    pub fn with_failing_git(self, word: &str) -> Sandbox {
        let shim = self.failing_git(word);
        let shim = shim.to_str().expect("UTF-8").to_owned();
        self.with_env("PINAX_GIT", &shim)
    }

    /// Stages every change in the store and commits it with `message` on `date` (`git_on`), an empty commit
    /// allowed; the commit's id.
    #[track_caller]
    pub fn commit_on(&self, date: &str, message: &str) -> String {
        self.git(&["add", "-A"]).set_up();
        self.git_on(date, &["commit", "-q", "--allow-empty", "-m", message]).set_up();
        self.git(&["rev-parse", "HEAD"]).set_up().stdout.trim().to_owned()
    }

    /// Writes `text` at `rel` under the store and stages it.
    #[track_caller]
    pub fn stage(&self, rel: &str, text: &str) {
        self.write(rel, text);
        self.git(&["add", "--", rel]).set_up();
    }

    /// Writes and stages each of `files` (a path under the store and its text) as another session would: staged
    /// paths a commit given other paths does not own.
    #[track_caller]
    pub fn stage_foreign(&self, files: &[(&str, &str)]) {
        for (rel, text) in files {
            self.stage(rel, text);
        }
    }
}

impl Sandbox {
    /// `git <args>` in the store with `input` on its stdin, the sandbox's environment.
    pub fn git_with_input(&self, args: &[&str], input: &[u8]) -> Run {
        self.runner("git").cwd(&self.store()).input(input).run(args)
    }

    /// The bytes `git <args>` writes to stdout in the store, which must exit 0: a blob as git stores it,
    /// ciphertext included (`Run`'s text would not keep its bytes).
    #[track_caller]
    pub fn git_bytes(&self, args: &[&str]) -> Vec<u8> {
        self.git_bytes_in(&self.store(), args)
    }

    /// The bytes `git <args>` writes to stdout in `dir`, which must exit 0 (`git_bytes`, in another repository).
    #[track_caller]
    pub fn git_bytes_in(&self, dir: &Path, args: &[&str]) -> Vec<u8> {
        let out = self.runner("git").cwd(dir).output(args);
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        out.stdout
    }

    /// The raw bytes git stores for `spec` (`HEAD:<path>`, `:<path>`), past every filter: ciphertext stays
    /// ciphertext.
    #[track_caller]
    pub fn blob(&self, spec: &str) -> Vec<u8> {
        self.git_bytes(&["cat-file", "blob", spec])
    }

    /// The id of a blob of `data`, written to the store's repository as it is, past every filter
    /// (`hash-object -w --no-filters`).
    #[track_caller]
    pub fn raw_blob(&self, data: &[u8]) -> String {
        let run = self.git_with_input(&["hash-object", "-w", "--no-filters", "--stdin"], data).set_up();
        run.stdout.trim().to_owned()
    }

    /// The id of a blob of `data` cleaned as git cleans a file at `path` (its filters, git-crypt's encryption
    /// included), written to the store's repository.
    #[track_caller]
    pub fn filtered_blob(&self, path: &str, data: &[u8]) -> String {
        let run = self.git_with_input(&["hash-object", "-w", &format!("--path={path}"), "--stdin"], data).set_up();
        run.stdout.trim().to_owned()
    }

    /// Stages `data` at `path` with `mode` as it is, past every filter: plaintext where git would encrypt, a link,
    /// a key file.
    #[track_caller]
    pub fn stage_raw(&self, path: &str, data: &[u8], mode: &str) {
        let id = self.raw_blob(data);
        self.git(&["update-index", "--add", "--cacheinfo", &format!("{mode},{id},{path}")]).set_up();
    }

    /// `git add <paths>` with git-crypt's clean filter overridden: the files' plaintext in the index.
    #[track_caller]
    pub fn add_past_the_filter(&self, paths: &[&str]) {
        let mut args = vec!["-c", "filter.git-crypt.clean=cat", "-c", "filter.git-crypt.required=false", "add", "--"];
        args.extend(paths);
        self.git(&args).set_up();
    }

    /// A commit of what is staged, with `message`, past every hook.
    #[track_caller]
    pub fn commit_past_hooks(&self, message: &str) {
        let past = ["-c", "core.hooksPath=/dev/null", "commit", "-q", "--no-verify", "--allow-empty", "-m", message];
        self.git(&[&NO_MAINTENANCE[..], &past].concat()).set_up();
    }

    /// Stages every change in the store, its generated files first regenerated (`pinax reindex`) as the pre-commit hook
    /// regenerates them, and commits it past the hooks: a test's starting state in a hooked store, the same commit the
    /// hooks would make without the gate's run, which no test of what follows needs.
    #[track_caller]
    pub fn commit_all_past_the_gate(&self, message: &str) {
        self.pinax(&["reindex"]).set_up();
        self.git(&["add", "-A"]).set_up();
        self.commit_past_hooks(message);
    }

    /// A commit of `files` (each a path and the id of the blob it holds) on top of `parent`, with `message`, made
    /// with git's plumbing (no filter, no hook, the working tree and the index untouched), at `reference`; its id.
    #[track_caller]
    pub fn plumb(&self, files: &[(&str, &str)], parent: &str, message: &str, reference: &str) -> String {
        let index = self.root().join("plumb.index");
        let _ = fs::remove_file(&index);
        let index = index.display().to_string();
        let with_index =
            |args: &[&str]| self.git_env(&[("GIT_INDEX_FILE", &index)], args).set_up().stdout.trim().to_owned();
        with_index(&["read-tree", parent]);
        for (path, id) in files {
            with_index(&["update-index", "--add", "--cacheinfo", &format!("100644,{id},{path}")]);
        }
        let tree = with_index(&["write-tree"]);
        let commit = self.git(&["commit-tree", &tree, "-p", parent, "-m", message]).set_up().stdout.trim().to_owned();
        self.git(&["update-ref", reference, &commit]).set_up();
        commit
    }
}

impl Sandbox {
    /// A git that fails, as git fails (`fatal: simulated <word> failure`, exit 128), every run one of whose arguments
    /// holds `word`, and runs the git on PATH otherwise: the program to name in PINAX_GIT.
    #[track_caller]
    pub fn failing_git(&self, word: &str) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = self.root().join(format!("git-failing-{}", word.trim_start_matches('-')));
        let script = format!(
            "#!/bin/sh\nfor a in \"$@\"; do case \"$a\" in *'{word}'*) echo 'fatal: simulated {word} failure' >&2; exit \
             128;; esac; done\nexec git \"$@\"\n"
        );
        fs::write(&path, script).set_up("a failing git");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).set_up("its mode");
        path
    }

    /// A git that runs the git on PATH, but takes `seconds` more before a run one of whose arguments is `word`: the
    /// program to name in PINAX_GIT, for a bound that must tell a short wait from a shorter one.
    #[track_caller]
    pub fn slow_git(&self, word: &str, seconds: u32) -> String {
        use std::os::unix::fs::PermissionsExt;
        let path = self.root().join(format!("git-slow-{word}"));
        let script = format!(
            "#!/bin/sh\nfor a in \"$@\"; do case \"$a\" in {word}) sleep {seconds};; esac; done\nexec git \"$@\"\n"
        );
        fs::write(&path, script).set_up("a slow git");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).set_up("its mode");
        path.display().to_string()
    }

    /// A git that runs the git on PATH, but hangs (sleeps a minute) on a run one of whose arguments is `word`: the
    /// program to name in PINAX_GIT.
    #[track_caller]
    pub fn hanging_git(&self, word: &str) -> String {
        use std::os::unix::fs::PermissionsExt;
        let path = self.root().join(format!("git-hanging-{word}"));
        let script = format!(
            "#!/bin/sh\nfor a in \"$@\"; do case \"$a\" in {word}) exec sleep 60;; esac; done\nexec git \"$@\"\n"
        );
        fs::write(&path, script).set_up("a hanging git");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).set_up("its mode");
        path.display().to_string()
    }
}
