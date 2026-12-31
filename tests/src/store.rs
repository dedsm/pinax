use std::path::PathBuf;

use crate::starting::Runs;
use crate::{
    BRAIN_GITATTRIBUTES, BRAIN_GITIGNORE, BRAIN_PERSONAL, GITATTRIBUTES, GITIGNORE, Run, Sandbox, SetUp, copy_tree, fm,
};

pub const SYNCED: &str = ".pinax-synced";

pub const MANUAL_BEHIND: &str = "the store's manual is not this Pinax's — run pinax sync";

pub const PINAX_BEHIND: &str = "the store was synced by a newer Pinax — bring this machine up to date";

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub const SOURCE: Option<&str> = option_env!("PINAX_SOURCE_DATE");

pub const NEWER: [(&str, &str); 3] =
    [("99.0.0", "2020-01-01T00:00:00Z"), ("0.1000.0", "2020-01-01T00:00:00Z"), (VERSION, "2999-01-01T00:00:00Z")];

pub const ADOPTED_PAGES: [(&str, &str); 3] = [("a", "2026-01-05"), ("b", "2026-01-05"), ("c", "2026-01-08")];

impl Sandbox {
    pub fn store(&self) -> PathBuf {
        self.root().join("store")
    }

    pub fn default_store(&self) -> PathBuf {
        self.home().join("pinax")
    }
}

impl Sandbox {
    pub fn initialised_store(&self) -> Run {
        self.initialised_store_with(&["--no-gpg"])
    }

    pub fn initialised_store_with(&self, args: &[&str]) -> Run {
        self.pinax(&[&["init"], args].concat())
    }

    #[track_caller]
    pub fn committed_store(&self) {
        self.starting("committed", Runs::Pinax, Sandbox::build_committed_store);
    }

    #[track_caller]
    fn build_committed_store(&self) {
        self.initialised_store().set_up();
        self.git(&["config", "pinax.fixedClockCommits", "true"]).set_up();
        self.warm("off");
        self.says_of_reports(Some(false));
        self.git(&["add", "-A"]).set_up();
        self.commit_past_hooks("store: the new store's files");
    }

    #[track_caller]
    fn says_of_reports(&self, wanted: Option<bool>) {
        let scaffold = self.pinax(&["config", "--defaults"]).set_up().stdout;
        let said = wanted.map(|wanted| format!("\n[reports]\nwanted = {wanted}\n")).unwrap_or_default();
        self.write("pinax.toml", &(scaffold + &said));
    }

    #[track_caller]
    pub fn wants_reports(&self, wanted: Option<bool>) {
        self.says_of_reports(wanted);
        self.git(&["add", "pinax.toml"]).set_up();
        if !self.git(&["diff", "--cached", "--name-only"]).set_up().stdout.is_empty() {
            self.commit_past_hooks("store: 1 file");
        }
    }

    #[track_caller]
    pub fn manual(&self) {
        let made = Sandbox::new().built("committed", Runs::Pinax, Sandbox::build_committed_store).join("store");
        for file in ["AGENTS.md", "CLAUDE.md", SYNCED] {
            self.write(file, &std::fs::read_to_string(made.join(file)).set_up("the manual"));
        }
        copy_tree(&made.join(".agents"), &self.store().join(".agents"));
    }

    pub fn synced_by(&self, version: &str, source: &str) {
        self.write(SYNCED, &format!("version = \"{version}\"\nsource = {source}\n"));
    }

    #[track_caller]
    pub fn adopted_store(&self) {
        self.starting("adopted", Runs::Pinax, Sandbox::build_adopted_store);
    }

    #[track_caller]
    fn build_adopted_store(&self) {
        self.committed_store();
        let line = |slug: &str, text: &str| {
            let rel = format!("projects/{slug}.md");
            self.write(&rel, &format!("{}\n{text}\n", self.read(&rel)));
        };
        for (slug, _) in ADOPTED_PAGES {
            let page = fm(&slug.to_uppercase(), "project", "active", &[], "").replace("2026-12-01", "2026-01-05");
            self.write(&format!("projects/{slug}.md"), &page);
        }
        self.write(".gitattributes", BRAIN_GITATTRIBUTES);
        self.write(".gitignore", BRAIN_GITIGNORE);
        self.write("PERSONAL.md", BRAIN_PERSONAL);
        self.pinax(&["reindex"]).set_up();
        self.git(&["update-ref", "-d", "HEAD"]).set_up();
        self.commit_on("2026-01-05", "store: 43 files");
        line("c", "work on c");
        self.commit_on("2026-01-08", "projects: 1 file");
        for (i, message) in [
            "brain sync: mechanical refresh (v? → v20)",
            "brain sync: stamp v20",
            "brain sync: mechanical refresh (v21 → v22)",
            "brain sync: stamp v22",
            "brain rotate-log: 3 entries",
        ]
        .iter()
        .enumerate()
        {
            line("a", &format!("line {i} a command wrote"));
            self.write(".gitignore", GITIGNORE);
            self.commit_on("2026-01-09", message);
        }
        line("b", "a line a sync wrote");
        self.commit_on("2026-01-10", "projects: 1 file\n\nBrain-Mechanical: true");
        self.write(".gitattributes", GITATTRIBUTES);
        self.commit_on("2026-01-12", "pinax sync: adopt brain v22 (v22 → v23)\n\nPinax-Mechanical: true");
    }
}
