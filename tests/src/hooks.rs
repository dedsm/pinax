//! The store's git hooks and its remote: the hooks `pinax hooks --install` writes (the store's own, then installed
//! with the activity warm off, so no run leaves a process behind it), a bare repository as `origin`, and another
//! machine's clone of it, unlocked with the store's key.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::{Run, Sandbox, SetUp};

/// The hooks Pinax installs, in the order it names them.
pub const HOOKS: [&str; 4] = ["pre-commit", "commit-msg", "pre-push", "post-commit"];

impl Sandbox {
    /// The store's hooks directory: `.git/hooks`.
    pub fn hooks_dir(&self) -> PathBuf {
        self.store().join(".git").join("hooks")
    }

    /// `pinax hooks --install`, which must exit 0.
    #[track_caller]
    pub fn install_hooks(&self) -> Run {
        self.pinax(&["hooks", "--install"]).ok()
    }

    /// Sets how the post-commit hook warms the activity cache (`hooks.warm`: detach, inline or off) for the store,
    /// in this machine's local.toml.
    pub fn warm(&self, mode: &str) {
        self.write_local(&format!("[stores.\"{}\".hooks]\nwarm = \"{mode}\"\n", self.store().display()));
    }

    /// Makes the store's path an opted-in store (`opted_in_store`) with an index.md of its own (the default one links
    /// to a `now` page this store lacks), whose hooks are installed, the activity warm off.
    #[track_caller]
    pub fn hooked_store(&self) {
        self.opted_in_store();
        self.write("index.md", "# Index\n");
        self.commit_all("store: 1 file");
        self.warm("off");
        self.install_hooks();
    }

    /// Makes the store's path an opted-in store whose hooks pass the hooks check (so `pinax commit` runs) but run a
    /// program that judges nothing and pushes nothing: for tests of what a commit records, whatever its files hold,
    /// which pay for no gate (the gate's own tests are check_staged.rs' and hooks.rs').
    #[track_caller]
    pub fn passing_hooks_store(&self) {
        self.hooked_store();
        let pass = self.root().join("pass");
        fs::write(&pass, "#!/bin/sh\nexit 0\n").expect("a program");
        fs::set_permissions(&pass, fs::Permissions::from_mode(0o755)).expect("executable");
        for name in HOOKS {
            let shim = format!("#!/bin/sh\n# pinax-hook {name} v1\nexec {} hook {name} \"$@\"\n", pass.display());
            fs::write(self.hooks_dir().join(name), shim).expect("a shim");
        }
        self.pinax(&["hooks", "--check"]).ok();
    }

    /// Makes a bare repository beside the store (`remote.git` under the sandbox's root) the store's `origin`, and
    /// pushes `main` to it past the hooks; its path.
    #[track_caller]
    pub fn bare_remote(&self) -> PathBuf {
        let remote = self.root().join("remote.git");
        let path = remote.to_str().expect("UTF-8");
        self.git_in(self.root(), &["init", "-q", "--bare", path]).set_up();
        self.git(&["remote", "add", "origin", path]).set_up();
        self.git(&["push", "-q", "--no-verify", "-u", "origin", "main"]).set_up();
        remote
    }

    /// The commit `main` names in the bare remote.
    #[track_caller]
    pub fn remote_head(&self) -> String {
        let remote = self.root().join("remote.git");
        let run = self.git_in(&remote, &["rev-parse", "main"]).ok();
        run.stdout.trim().to_owned()
    }

    /// Another machine: a clone of the bare remote (`clone` under the sandbox's root), unlocked with the store's
    /// key, whose own commits run no hook; its path.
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

    /// Writes `text` at `rel` in the repository at `dir`, commits every change there with `message` and pushes it to
    /// its `origin`.
    #[track_caller]
    pub fn push_from(&self, dir: &Path, rel: &str, text: &str, message: &str) {
        let p = dir.join(rel);
        fs::create_dir_all(p.parent().set_up("a parent")).set_up("directories");
        fs::write(&p, text).set_up(&format!("{rel} written"));
        self.commit_all_at(dir, message);
        self.git_in(dir, &["push", "-q", "origin", "main"]).set_up();
    }

    /// `pinax hook <args>` from the store, as git runs a hook, with `env` set beside the sandbox's environment.
    pub fn hook(&self, args: &[&str], env: &[(&str, &str)]) -> Run {
        self.hook_in(&self.store(), args, env)
    }

    /// `pinax hook <args>` from `cwd`, with `env` set beside the sandbox's environment.
    pub fn hook_in(&self, cwd: &Path, args: &[&str], env: &[(&str, &str)]) -> Run {
        let mut c = self.command(&crate::bin(), cwd);
        for (k, v) in env {
            c.env(k, v);
        }
        Run::from(c.arg("hook").args(args).output().expect("pinax runs (is PINAX_BIN built?)"))
    }
}
