//! GnuPG keys in the sandbox's own GnuPG home (never the person's keyring), made without a passphrase so gpg decrypts
//! with them and no pinentry is ever asked, and a store's key encrypted to one of them, as `pinax init --gpg-key` and
//! `git-crypt add-gpg-user` leave it: a recipient file under `.git-crypt/keys/default/0/`. The GnuPG agent such a key
//! starts is stopped with the sandbox.

use std::path::Path;

use crate::{SETUP, Sandbox};

/// Where a store keeps its GPG recipients: one file per key its key is encrypted to, named by the key's fingerprint.
pub const RECIPIENTS: &str = ".git-crypt/keys/default/0";

impl Sandbox {
    /// `gpg <args>` in the sandbox's GnuPG home, which must exit 0: its stdout.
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

    /// A new GnuPG key `<name> <<name>@example.invalid>` without a passphrase: a primary key that certifies and signs,
    /// and a subkey that encrypts. Its fingerprint (the primary's).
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

    /// Encrypts the key of the unlocked store at `dir` to the GnuPG key `fpr` (`git-crypt add-gpg-user --trusted`,
    /// which commits it): its recipient file, by its path from the store's root.
    #[track_caller]
    pub fn add_recipient_at(&self, dir: &Path, fpr: &str) -> String {
        self.gpg_used.set(true);
        self.crypt(dir, &["add-gpg-user", "--trusted", fpr]);
        format!("{RECIPIENTS}/{fpr}.gpg")
    }

    /// Stops the GnuPG agent a key of the sandbox started, if any (`gpgconf --kill all`): nothing outlives the test.
    pub(crate) fn stop_gpg_agent(&self) {
        if self.gpg_used.get() {
            let _ = self.command(Path::new("gpgconf"), self.root()).args(["--kill", "all"]).output();
        }
    }

    /// Makes `dir` an unlocked store (`crypt_store_at`) whose key is also encrypted to a new GnuPG key, `main`
    /// (`add_recipient_at`): that key's fingerprint.
    #[track_caller]
    pub fn gpg_store_at(&self, dir: &Path) -> String {
        self.crypt_store_at(dir);
        let fpr = self.gpg_key("main");
        self.add_recipient_at(dir, &fpr);
        fpr
    }

    /// Makes the store's path a locked clone of a store whose key is encrypted to a GnuPG key of the sandbox
    /// (`gpg_store_at`, at `origin` under the sandbox's root): it has neither the key, nor the filter, nor the hooks,
    /// and its recipient file is plaintext. That key's fingerprint.
    #[track_caller]
    pub fn gpg_locked_clone(&self) -> String {
        let origin = self.root().join("origin");
        let fpr = self.gpg_store_at(&origin);
        let (origin, store) = (origin.to_str().expect("UTF-8"), self.store());
        self.git_in(self.root(), &["clone", "-q", origin, store.to_str().expect("UTF-8")]).set_up();
        fpr
    }

    /// The recipient file of another store (`other` under the sandbox's root, made unlocked) for the GnuPG key `fpr`:
    /// that store's key, encrypted to the same GnuPG key, which gpg decrypts but which decrypts no file of this store.
    #[track_caller]
    pub fn foreign_recipient(&self, fpr: &str) -> Vec<u8> {
        let other = self.root().join("other");
        self.crypt_store_at(&other);
        let rel = self.add_recipient_at(&other, fpr);
        std::fs::read(other.join(rel)).unwrap_or_else(|e| panic!("{SETUP}the other store's recipient file: {e}"))
    }
}
