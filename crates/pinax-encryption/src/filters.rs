//! The git-crypt filter a store runs (brain.py's `_set_filter`): its clean, smudge and diff keys naming git-crypt by
//! its absolute path (git-crypt writes the bare name, which a hook started elsewhere cannot find), and the filter
//! required, so a missing key fails `git add` instead of staging plaintext. The unlock and the re-point set it.

use std::path::Path;

use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::ports::RepoProbe;
use crate::state::{FILTER_KEYS, REQUIRED_KEY};

/// A path as a shell reads it (Python's `shlex.quote`), for git to run or a remedy to copy.
pub(crate) fn quoted(path: &Path) -> String {
    let text = path.to_string_lossy();
    shlex::try_quote(&text).map_or_else(|_| text.to_string(), |q| q.into_owned())
}

/// Points the filter and diff keys of the repository's own configuration at `program` (git-crypt's absolute path)
/// and requires the filter; the key git refused to set, and why.
pub fn set_filter(repo: &dyn RepoProbe, program: &Path) -> Result<(), Refusal> {
    let failed = |key: &str, why: String| Refusal::new(RefusalCode::StoreLocked, format!("could not set {key}: {why}"));
    let program = quoted(program);
    for (key, verb) in FILTER_KEYS {
        repo.set_config(key, &format!("{program} {verb}")).map_err(|why| failed(key, why))?;
    }
    repo.set_config(REQUIRED_KEY, "true").map_err(|why| failed(REQUIRED_KEY, why))
}
