//! Stores encrypted with git-crypt: an unlocked one (the key in its git directory, the filter configured and
//! required) and a clone of one without the key (locked). The key is git-crypt's own symmetric key: nothing here
//! needs GnuPG.

use std::path::{Path, PathBuf};

use crate::Sandbox;

/// git-crypt's header: the first ten bytes of every file it encrypted.
pub const CRYPT_HEADER: &[u8] = b"\0GITCRYPT\0";

/// The fixed `.gitattributes` of a store: every file encrypted but the three git and git-crypt read first.
pub const GITATTRIBUTES: &str = "# pinax: every file is encrypted with git-crypt except the three below. Written by \
                                 pinax; do not edit.\n* filter=git-crypt diff=git-crypt\n/.gitattributes !filter \
                                 !diff\n/.gitignore !filter !diff\n/.git-crypt/** !filter !diff\n";

/// A page every encrypted store holds.
pub const PAGE: &str = "projects/p.md";

/// The absolute path of the git-crypt on PATH. A walk of PATH's directories, as the shell's `command -v` does: the
/// one lookup the harness needs is not worth a crate (D-003).
#[track_caller]
pub fn git_crypt() -> PathBuf {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .map(|dir| dir.join("git-crypt"))
        .find(|p| p.is_file())
        .unwrap_or_else(|| panic!("no git-crypt on PATH"))
}

impl Sandbox {
    /// Makes `dir` an unlocked git-crypt store: a git repository, `git-crypt init` (its key in the git directory and
    /// the filter it configures), `filter.git-crypt.required`, the fixed `.gitattributes`, a stamp and a page, all
    /// committed, so HEAD holds them as ciphertext.
    #[track_caller]
    pub fn crypt_store_at(&self, dir: &Path) {
        self.git_init_at(dir);
        let run = self.command(Path::new("git-crypt"), dir).arg("init").output().expect("git-crypt runs");
        assert!(run.status.success(), "git-crypt init: {}", String::from_utf8_lossy(&run.stderr));
        // git-crypt writes the filter with the path it was started by, which is bare when PATH found it: the store
        // gets the absolute one, as `pinax init` sets it.
        let gc = git_crypt();
        let gc = gc.to_str().expect("UTF-8");
        for (key, verb) in [
            ("filter.git-crypt.clean", "clean"),
            ("filter.git-crypt.smudge", "smudge"),
            ("diff.git-crypt.textconv", "diff"),
        ] {
            self.git_in(dir, &["config", key, &format!("\"{gc}\" {verb}")]).ok();
        }
        self.git_in(dir, &["config", "filter.git-crypt.required", "true"]).ok();
        for (rel, text) in [(".gitattributes", GITATTRIBUTES), crate::STAMP, (PAGE, "# p\n")] {
            let p = dir.join(rel);
            std::fs::create_dir_all(p.parent().expect("a parent")).expect("directories");
            std::fs::write(&p, text).expect("a file written");
        }
        self.commit_all_at(dir, "store: 3 files");
    }

    /// Makes the store's path an unlocked git-crypt store (`crypt_store_at`).
    #[track_caller]
    pub fn crypt_store(&self) {
        self.crypt_store_at(&self.store());
    }

    /// Makes the store's path an unlocked store that opts in to fixed-clock commits (`git config
    /// pinax.fixedClockCommits true`), so the commit gate runs under the harness's fixed clock: the crypt store,
    /// made clean (`clean_store`, and its page given frontmatter), all committed.
    #[track_caller]
    pub fn opted_in_store(&self) {
        self.crypt_store();
        self.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
        self.clean_store();
        self.write(PAGE, &crate::fm("P", "project", "active", &[], ""));
        self.commit_all("store: 2 files");
    }

    /// Makes the store's path a locked store: a clone of an unlocked one (made beside it, at `origin` under the
    /// sandbox's root), which has neither the key nor the filter, so its working files are ciphertext.
    #[track_caller]
    pub fn locked_store(&self) {
        let origin = self.root().join("origin");
        self.crypt_store_at(&origin);
        let store = self.store();
        let (origin, store) = (origin.to_str().expect("UTF-8"), store.to_str().expect("UTF-8"));
        self.git_in(self.root(), &["clone", "-q", origin, store]).ok();
    }
}
