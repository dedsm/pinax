use std::path::Path;

use crate::{SETUP, Sandbox};

pub const RECIPIENTS: &str = ".git-crypt/keys/default/0";

impl Sandbox {
    #[track_caller]
    pub fn gpg(&self, args: &[&str]) -> String {
        self.gpg_used.set(true);
        let run = self
            .command(Path::new("gpg"), self.root())
            .args(["--batch", "--pinentry-mode", "loopback", "--passphrase", ""])
            .args(args)
            .output()
            .unwrap_or_else(|e| panic!("{SETUP}gpg runs: {e}"));
        if !run.status.success() {
            panic!("{SETUP}gpg {args:?}: {}", String::from_utf8_lossy(&run.stderr));
        }
        String::from_utf8_lossy(&run.stdout).into_owned()
    }

    #[track_caller]
    pub fn gpg_key(&self, name: &str) -> String {
        let uid = format!("{name} <{name}@example.invalid>");
        self.gpg(&["--quick-gen-key", &uid, "ed25519", "cert,sign", "never"]);
        let listing = self.gpg(&["--with-colons", "--list-keys", "--", &format!("<{name}@example.invalid>")]);
        let fpr = listing
            .lines()
            .find_map(|l| l.strip_prefix("fpr:"))
            .and_then(|rest| rest.split(':').nth(8))
            .unwrap_or_else(|| panic!("{SETUP}no fingerprint for {uid}:\n{listing}"))
            .to_owned();
        self.gpg(&["--quick-add-key", &fpr, "cv25519", "encr", "never"]);
        fpr
    }

    #[track_caller]
    pub fn add_recipient_at(&self, dir: &Path, fpr: &str) -> String {
        self.gpg_used.set(true);
        self.crypt(dir, &["add-gpg-user", "--no-commit", "--trusted", fpr]);
        self.git_in(dir, &["add", ".git-crypt"]).set_up();
        self.git_in(dir, &["-c", "core.hooksPath=/dev/null", "commit", "-q", "-m", "store: 2 files", ".git-crypt"])
            .set_up();
        format!("{RECIPIENTS}/{fpr}.gpg")
    }

    pub(crate) fn stop_gpg_agent(&self) {
        if self.gpg_used.get() {
            let _ = self.command(Path::new("gpgconf"), self.root()).args(["--kill", "all"]).output();
        }
    }

    #[track_caller]
    pub fn gpg_store_at(&self, dir: &Path) -> String {
        self.crypt_store_at(dir);
        let fpr = self.gpg_key("main");
        self.add_recipient_at(dir, &fpr);
        fpr
    }

    #[track_caller]
    pub fn gpg_locked_clone(&self) -> String {
        let origin = self.root().join("origin");
        let fpr = self.gpg_store_at(&origin);
        let (origin, store) = (origin.to_str().expect("UTF-8"), self.store());
        self.git_in(self.root(), &["clone", "-q", origin, store.to_str().expect("UTF-8")]).set_up();
        fpr
    }

    #[track_caller]
    pub fn foreign_recipient(&self, fpr: &str) -> Vec<u8> {
        let other = self.root().join("other");
        self.crypt_store_at(&other);
        let rel = self.add_recipient_at(&other, fpr);
        std::fs::read(other.join(rel)).unwrap_or_else(|e| panic!("{SETUP}the other store's recipient file: {e}"))
    }
}
