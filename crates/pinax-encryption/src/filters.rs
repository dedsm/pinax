//! The git-crypt filter a store runs (brain.py `_set_filter`).

use std::path::Path;

use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::ports::RepoProbe;
use crate::state::{FILTER_KEYS, REQUIRED_KEY};

// Python's `shlex.quote`.
pub(crate) fn quoted(path: &Path) -> String {
    let text = path.to_string_lossy();
    shlex::try_quote(&text).map_or_else(|_| text.to_string(), |q| q.into_owned())
}

/// Points the filter and diff keys at `program` (git-crypt's absolute path, as a hook started elsewhere cannot find
/// the bare name) and requires the filter; the key git refused to set, and why.
pub fn set_filter(repo: &dyn RepoProbe, program: &Path) -> Result<(), Refusal> {
    let failed = |key: &str, why: String| Refusal::new(RefusalCode::StoreLocked, format!("could not set {key}: {why}"));
    let program = quoted(program);
    for (key, verb) in FILTER_KEYS {
        repo.set_config(key, &format!("{program} {verb}")).map_err(|why| failed(key, why))?;
    }
    repo.set_config(REQUIRED_KEY, "true").map_err(|why| failed(REQUIRED_KEY, why))
}
