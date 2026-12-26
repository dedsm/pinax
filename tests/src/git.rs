use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use crate::{Run, Sandbox, SetUp, on_path};

const OTHERS: &str = "others-write";

const NO_MAINTENANCE: [&str; 2] = ["-c", "maintenance.auto=false"];

const PAST_THE_HOOKS: [&str; 2] = ["-c", "core.hooksPath=/dev/null"];

impl Sandbox {
    pub fn git_in(&self, cwd: &Path, args: &[&str]) -> Run {
        self.runner("git").cwd(cwd).run(args)
    }

    #[track_caller]
    pub fn git_init_at(&self, dir: &Path) {
        fs::create_dir_all(dir).set_up(&format!("making {}", dir.display()));
        self.git_in(dir, &["init", "-q"]).set_up();
    }

    #[track_caller]
    pub fn git_init(&self) {
        self.git_init_at(&self.store());
    }

    #[track_caller]
    pub fn commit_all_at(&self, dir: &Path, message: &str) {
        self.git_in(dir, &["add", "-A"]).set_up();
        self.git_in(dir, &[&NO_MAINTENANCE[..], &PAST_THE_HOOKS, &["commit", "-q", "-m", message]].concat()).set_up();
    }

    #[track_caller]
    pub fn commit_all(&self, message: &str) {
        self.commit_all_at(&self.store(), message);
    }

    pub fn git_env(&self, env: &[(&str, &str)], args: &[&str]) -> Run {
        self.runner("git").cwd(&self.store()).env(env).run(args)
    }

    pub fn git_on(&self, date: &str, args: &[&str]) -> Run {
        let at = format!("{date}T12:00:00+00:00");
        let argv: Vec<&str> = NO_MAINTENANCE.into_iter().chain(PAST_THE_HOOKS).chain(args.iter().copied()).collect();
        self.git_env(&[("GIT_AUTHOR_DATE", &at), ("GIT_COMMITTER_DATE", &at)], &argv)
    }

    pub fn with_failing_git(self, word: &str) -> Sandbox {
        let shim = self.failing_git(word);
        let shim = shim.to_str().expect("UTF-8").to_owned();
        self.with_env("PINAX_GIT", &shim)
    }

    #[track_caller]
    pub fn with_git_that(self, first: &str) -> Sandbox {
        let path = self.root().join("git-that");
        let script = format!("#!/bin/sh\n{first}\nexec {} \"$@\"\n", on_path("git").display());
        fs::write(&path, script).set_up("a program");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).set_up("executable");
        self.with_env("PINAX_GIT", path.to_str().set_up("a path in UTF-8"))
    }

    #[track_caller]
    pub fn with_git_that_lets_others_write(self) -> Sandbox {
        let (script, ran) = (self.root().join(OTHERS), self.root().join("others-ran"));
        let first = format!(
            "case \" $* \" in *' commit '*) if mv '{script}' '{ran}' 2>/dev/null; then (cd '{store}' && sh '{ran}'); fi;; esac",
            script = script.display(),
            ran = ran.display(),
            store = self.store().display(),
        );
        self.with_git_that(&first)
    }

    #[track_caller]
    pub fn others_write_during_the_next_commit(&self, script: &str) {
        fs::write(self.root().join(OTHERS), script).set_up("what others write");
    }

    #[track_caller]
    pub fn commit_on(&self, date: &str, message: &str) -> String {
        self.git(&["add", "-A"]).set_up();
        self.git_on(date, &["commit", "-q", "--allow-empty", "-m", message]).set_up();
        self.git(&["rev-parse", "HEAD"]).set_up().stdout.trim().to_owned()
    }

    #[track_caller]
    pub fn stage(&self, rel: &str, text: &str) {
        self.write(rel, text);
        self.git(&["add", "--", rel]).set_up();
    }

    #[track_caller]
    pub fn stage_foreign(&self, files: &[(&str, &str)]) {
        for (rel, text) in files {
            self.stage(rel, text);
        }
    }
}

impl Sandbox {
    pub fn git_with_input(&self, args: &[&str], input: &[u8]) -> Run {
        self.runner("git").cwd(&self.store()).input(input).run(args)
    }

    #[track_caller]
    pub fn git_bytes(&self, args: &[&str]) -> Vec<u8> {
        self.git_bytes_in(&self.store(), args)
    }

    #[track_caller]
    pub fn git_bytes_in(&self, dir: &Path, args: &[&str]) -> Vec<u8> {
        let out = self.runner("git").cwd(dir).output(args);
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        out.stdout
    }

    #[track_caller]
    pub fn blob(&self, spec: &str) -> Vec<u8> {
        self.git_bytes(&["cat-file", "blob", spec])
    }

    #[track_caller]
    pub fn raw_blob(&self, data: &[u8]) -> String {
        let run = self.git_with_input(&["hash-object", "-w", "--no-filters", "--stdin"], data).set_up();
        run.stdout.trim().to_owned()
    }

    #[track_caller]
    pub fn filtered_blob(&self, path: &str, data: &[u8]) -> String {
        let run = self.git_with_input(&["hash-object", "-w", &format!("--path={path}"), "--stdin"], data).set_up();
        run.stdout.trim().to_owned()
    }

    #[track_caller]
    pub fn stage_raw(&self, path: &str, data: &[u8], mode: &str) {
        let id = self.raw_blob(data);
        self.git(&["update-index", "--add", "--cacheinfo", &format!("{mode},{id},{path}")]).set_up();
    }

    #[track_caller]
    pub fn add_past_the_filter(&self, paths: &[&str]) {
        let mut args = vec!["-c", "filter.git-crypt.clean=cat", "-c", "filter.git-crypt.required=false", "add", "--"];
        args.extend(paths);
        self.git(&args).set_up();
    }

    #[track_caller]
    pub fn commit_past_hooks(&self, message: &str) {
        let commit = ["commit", "-q", "--no-verify", "--allow-empty", "-m", message];
        self.git(&[&NO_MAINTENANCE[..], &PAST_THE_HOOKS, &commit].concat()).set_up();
    }

    #[track_caller]
    pub fn commit_all_past_the_gate(&self, message: &str) {
        self.pinax(&["reindex"]).set_up();
        self.git(&["add", "-A"]).set_up();
        self.commit_past_hooks(message);
    }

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
