use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::starting::Runs;
use crate::{Run, Sandbox, SetUp};

pub const HOOKS: [&str; 4] = ["pre-commit", "commit-msg", "pre-push", "post-commit"];

impl Sandbox {
    pub fn hooks_dir(&self) -> PathBuf {
        self.store().join(".git").join("hooks")
    }

    #[track_caller]
    pub fn install_hooks(&self) -> Run {
        self.pinax(&["hooks", "--install"]).ok()
    }

    pub fn warm(&self, mode: &str) {
        self.write_local(&format!("[stores.\"{}\".hooks]\nwarm = \"{mode}\"\n", self.store().display()));
    }

    #[track_caller]
    pub fn hooked_store(&self) {
        self.starting("hooked", Runs::Pinax, Sandbox::build_hooked_store);
    }

    #[track_caller]
    fn build_hooked_store(&self) {
        self.opted_in_store();
        self.write("index.md", "# Index\n");
        self.commit_all("store: 1 file");
        self.warm("off");
        self.install_hooks();
    }

    #[track_caller]
    pub fn passing_hooks_store(&self) {
        self.hooked_store();
        let pass = self.root().join("pass");
        fs::write(&pass, "#!/bin/sh\nexit 0\n").set_up("a program");
        fs::set_permissions(&pass, fs::Permissions::from_mode(0o755)).set_up("executable");
        for name in HOOKS {
            let shim = format!("#!/bin/sh\n# pinax-hook {name} v1\nexec {} hook {name} \"$@\"\n", pass.display());
            fs::write(self.hooks_dir().join(name), shim).set_up("a shim");
        }
        self.pinax(&["hooks", "--check"]).ok();
    }

    #[track_caller]
    pub fn bare_remote(&self) -> PathBuf {
        let remote = self.root().join("remote.git");
        let path = remote.to_str().expect("UTF-8");
        self.git_in(self.root(), &["init", "-q", "--bare", path]).set_up();
        self.git(&["remote", "add", "origin", path]).set_up();
        self.git(&["push", "-q", "--no-verify", "-u", "origin", "main"]).set_up();
        remote
    }

    #[track_caller]
    pub fn remote_head(&self) -> String {
        let remote = self.root().join("remote.git");
        let run = self.git_in(&remote, &["rev-parse", "main"]).ok();
        run.stdout.trim().to_owned()
    }

    #[track_caller]
    pub fn other_machine(&self) -> PathBuf {
        let clone = self.root().join("clone");
        let key = self.root().join("store.key");
        let (remote, at) = (self.root().join("remote.git"), clone.to_str().expect("UTF-8"));
        self.git_in(self.root(), &["clone", "-q", remote.to_str().expect("UTF-8"), at]).set_up();
        self.crypt(&self.store(), &["export-key", key.to_str().expect("UTF-8")]);
        self.crypt(&clone, &["unlock", key.to_str().expect("UTF-8")]);
        self.filter_at(&clone);
        self.git_in(&clone, &["config", "core.hooksPath", "/dev/null"]).set_up();
        clone
    }

    #[track_caller]
    pub fn push_from(&self, dir: &Path, rel: &str, text: &str, message: &str) {
        let p = dir.join(rel);
        fs::create_dir_all(p.parent().set_up("a parent")).set_up("directories");
        fs::write(&p, text).set_up(&format!("{rel} written"));
        self.commit_all_at(dir, message);
        self.git_in(dir, &["push", "-q", "origin", "main"]).set_up();
    }

    pub fn hook(&self, args: &[&str], env: &[(&str, &str)]) -> Run {
        self.hook_in(&self.store(), args, env)
    }

    pub fn hook_in(&self, cwd: &Path, args: &[&str], env: &[(&str, &str)]) -> Run {
        let argv: Vec<&str> = std::iter::once("hook").chain(args.iter().copied()).collect();
        self.runner(crate::bin()).cwd(cwd).env(env).run(&argv)
    }
}
