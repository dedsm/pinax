use std::fs;
use std::path::Path;

use crate::{SETUP, Sandbox, SetUp};

pub const RECIPIENTS: &str = ".git-crypt/keys/default/0";

#[derive(Clone, Copy, PartialEq)]
pub enum Stands {
    Usable,
    Expired,
    Revoked,
}

#[derive(Clone, Copy)]
pub enum First {
    Signs,
    Encrypts,
}

#[derive(Clone, Copy)]
pub enum Does {
    Encrypts,
    Signs,
}

#[derive(Clone, Copy)]
pub struct Part {
    pub does: Does,
    pub made: &'static str,
    pub stands: Stands,
    pub is_here: bool,
}

fn field(line: &str, at: usize) -> Option<&str> {
    line.split(':').nth(at)
}

impl Sandbox {
    #[track_caller]
    pub fn gpg_key_of(&self, name: &str, first: First, parts: &[Part]) -> String {
        let uid = format!("{name} <{name}@example.invalid>");
        let (of, does) = match first {
            First::Signs => ("ed25519", "cert,sign"),
            First::Encrypts => ("rsa2048", "cert,sign,encr"),
        };
        self.gpg(&["--faked-system-time", "20200101T000000!", "--quick-gen-key", &uid, of, does, "never"]);
        let listing = self.gpg(&["--with-colons", "--list-keys", "--", &format!("<{name}@example.invalid>")]);
        let fpr = listing.lines().find(|line| line.starts_with("fpr:")).and_then(|line| field(line, 9));
        let fpr = fpr.set_up("the key's fingerprint").to_owned();
        parts.iter().for_each(|part| self.is_given_a_part(&fpr, *part));
        fpr
    }

    #[track_caller]
    pub fn is_given_a_part(&self, fpr: &str, Part { does, made, stands, is_here }: Part) {
        let until = if stands == Stands::Expired { "1d" } else { "never" };
        let on = format!("{made}T000000!");
        let (of, does) = match does {
            Does::Encrypts => ("cv25519", "encr"),
            Does::Signs => ("ed25519", "sign"),
        };
        self.gpg(&["--faked-system-time", &on, "--quick-add-key", fpr, of, does, until]);
        let listed = |of: &str| -> Vec<String> {
            let listing = self.gpg(&["--with-colons", "--with-keygrip", "--list-secret-keys", "--", fpr]);
            listing.lines().filter(|line| line.starts_with(of)).map(str::to_owned).collect()
        };
        if stands == Stands::Revoked {
            let answers = self.root().join("revokes");
            fs::write(&answers, format!("key {}\nrevkey\ny\n0\n\ny\nsave\n", listed("ssb:").len())).set_up("answers");
            self.gpg(&["--command-file", &answers.to_string_lossy(), "--edit-key", fpr]);
        }
        if !is_here {
            let grips = listed("grp:");
            let grip = grips.last().and_then(|line| field(line, 9)).set_up("the part's keygrip");
            fs::remove_file(self.root().join(format!("gnupg/private-keys-v1.d/{grip}.key"))).set_up("its secret");
        }
        let letter = listed("ssb").last().and_then(|line| Some((field(line, 1)?.to_owned(), field(line, 14)? != "#")));
        let wanted = match stands {
            Stands::Usable => "u",
            Stands::Expired => "e",
            Stands::Revoked => "r",
        };
        assert_eq!(letter, Some((wanted.to_owned(), is_here)), "{SETUP}the part made on {made}");
    }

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
