//! Where the stores are: the sandbox's own (`PINAX_DIR`) and the default one.

use std::path::PathBuf;

use crate::starting::Runs;
use crate::{Run, Sandbox};

impl Sandbox {
    /// Where the store is (`PINAX_DIR`); it does not exist until a test or `pinax init` makes it.
    pub fn store(&self) -> PathBuf {
        self.root().join("store")
    }

    /// The default store, `~/pinax` under the sandbox's home: what a run reaches with neither `--store` nor
    /// `PINAX_DIR` (see `Sandbox::without`). It does not exist unless a test makes it.
    pub fn default_store(&self) -> PathBuf {
        self.home().join("pinax")
    }
}

impl Sandbox {
    /// `pinax init --no-gpg`: the store's path made a new store, as a person starts one (its manual, its repository on
    /// `main` with git-crypt's key and the filter, its stamp and its hooks, nothing committed). The run, which the
    /// test judges: an init that fails is the code's failure, never the setup's.
    pub fn initialised_store(&self) -> Run {
        self.initialised_store_with(&["--no-gpg"])
    }

    /// `pinax init <args>`, into the store's path: an init with the key `args` choose (`--gpg-key K`, `--no-gpg`, or
    /// none for git's user.signingkey).
    pub fn initialised_store_with(&self, args: &[&str]) -> Run {
        self.pinax(&[&["init"], args].concat())
    }

    /// Makes the store's path a new store (`initialised_store`) with every file it holds committed, past the hooks (the
    /// gate's first commit costs seconds no test of what follows needs): the store opted in to fixed-clock commits and
    /// the activity warm off, so it ends current (v23) and clean, its hooks the real ones.
    #[track_caller]
    pub fn committed_store(&self) {
        self.starting("committed", Runs::Pinax, Sandbox::build_committed_store);
    }

    #[track_caller]
    fn build_committed_store(&self) {
        self.initialised_store().set_up();
        self.git(&["config", "pinax.fixedClockCommits", "true"]).set_up();
        self.warm("off");
        self.git(&["add", "-A"]).set_up();
        self.commit_past_hooks("store: the new store's files");
    }
}
