//! A new store (brain.py's `cmd_init`, 12808–12880): what it holds before its first commit, and what `pinax init`
//! says. The store is the scaffold (`manual`, the manual's tables in place), the fixed `.gitattributes` and
//! `.gitignore` (the Encryption context's bytes) and `pinax.toml`, the scaffold `config --defaults` prints. The steps
//! that make it (the repository, git-crypt, the filter, normalize, the stamp, the hooks) are run by the composition
//! root through the ports of the contexts that own them, and undone whole when one fails.

use std::path::Path;

use pinax_config::scaffold::{self, STORE_FILE};
use pinax_encryption::fixed::{GITATTRIBUTES, GITIGNORE};
use pinax_encryption::state::CryptState;
use pinax_kernel::manual_table::ManualTable;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;

use crate::manual::{self, MissingTable};
use crate::version::CLI_VERSION;

/// Every file of a new store, by its path: the scaffold with the manual's tables (this context's and those
/// `contributed`), the fixed files and `pinax.toml`.
pub fn files(contributed: &[&dyn ManualTable]) -> Result<Vec<(RelPath, Vec<u8>)>, MissingTable> {
    let mut files = manual::render(contributed)?;
    files.push((RelPath::from_static(".gitattributes"), GITATTRIBUTES.as_bytes().to_vec()));
    files.push((RelPath::from_static(".gitignore"), GITIGNORE.as_bytes().to_vec()));
    files.push((STORE_FILE, scaffold::text().into_bytes()));
    Ok(files)
}

/// The place is taken: something is there that is not an empty directory.
pub fn taken(dest: &Path) -> Refusal {
    Refusal::new(
        RefusalCode::BadValue,
        format!("{} exists and is not empty — init only creates a new store", dest.display()),
    )
}

/// Neither `--gpg-key` nor git's user.signingkey names a key, and `--no-gpg` was not given.
pub fn no_key() -> Refusal {
    Refusal::new(
        RefusalCode::MissingArgument,
        "no GPG key: pass --gpg-key, or --no-gpg for a symmetric key you export yourself (git-crypt export-key)",
    )
}

/// A step of the making that failed: `git init`, `git-crypt init` or `git-crypt add-gpg-user`, and what it said.
pub fn failed(step: &str, why: &str) -> Refusal {
    let code = match step {
        "git init" => RefusalCode::NotARepository,
        "git-crypt add-gpg-user" => RefusalCode::KeyUnavailable,
        _ => RefusalCode::StorePlain,
    };
    Refusal::new(code, format!("{step} failed: {}", why.trim()))
}

/// A file of the new store that could not be written.
pub fn unwritten(path: &RelPath, why: &str) -> Refusal {
    Refusal::new(RefusalCode::BadValue, format!("{path}: cannot be written ({why})"))
}

/// The hooks were installed but do not verify: each problem.
pub fn hooks_unverified(problems: &[String]) -> Refusal {
    Refusal::new(RefusalCode::GateFailed, format!("the hooks do not verify: {}", problems.join("; ")))
}

/// The new store is not unlocked once made.
pub fn not_unlocked(state: &CryptState) -> Refusal {
    Refusal::new(
        RefusalCode::StoreLocked,
        format!("the new store is {} ({}), not unlocked", state.name(), state.detail()),
    )
}

/// What init says on stderr before git-crypt encrypts the store's key to `key`.
pub fn encrypting_to(key: &str) -> String {
    format!("encrypting to {key}")
}

/// What init prints once the store at `dest` is made: where, and the first commit, which names the store
/// (`PINAX_DIR=<dest>`) unless it is `bare`, the store a bare `pinax` reaches.
pub fn initialised(dest: &Path, bare: Option<&Path>) -> String {
    let quoted = quote(dest);
    let pinax = if bare == Some(dest) { "pinax".to_owned() } else { format!("PINAX_DIR={quoted} pinax") };
    format!(
        "initialised {} (branch main, v{CLI_VERSION}, encrypted, hooks installed); nothing is committed yet. First \
         commit:\n  git -C {quoted} ls-files -z --cached --others --exclude-standard | {pinax} commit \
         --paths-from-stdin",
        dest.display()
    )
}

/// `path` as a shell reads it (Python's `shlex.quote`).
fn quote(path: &Path) -> String {
    let text = path.to_string_lossy();
    shlex::try_quote(&text).map_or_else(|_| text.to_string(), |q| q.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_commit_names_the_store_unless_a_bare_pinax_reaches_it() {
        let dest = Path::new("/s/my store");
        let line = initialised(dest, Some(dest));
        assert!(line.starts_with("initialised /s/my store (branch main, v23, encrypted, hooks installed);"));
        assert!(line.ends_with(
            "git -C '/s/my store' ls-files -z --cached --others --exclude-standard | pinax commit --paths-from-stdin"
        ));
        assert!(initialised(dest, Some(Path::new("/other"))).contains("| PINAX_DIR='/s/my store' pinax commit"));
        assert!(initialised(dest, None).contains("| PINAX_DIR='/s/my store' pinax commit"));
    }

    #[test]
    fn a_new_store_holds_the_fixed_files_and_the_scaffold_s_settings() {
        struct Empty(&'static str);
        impl ManualTable for Empty {
            fn name(&self) -> &'static str {
                self.0
            }
            fn table(&self) -> pinax_kernel::manual_table::Table {
                pinax_kernel::manual_table::Table::new(&["x"])
            }
        }
        let files = files(&[&Empty("config"), &Empty("verbs")]).expect("the files");
        let get = |p: &str| files.iter().find(|(path, _)| path.as_str() == p).map(|(_, b)| b.clone());
        assert_eq!(get(".gitattributes"), Some(GITATTRIBUTES.as_bytes().to_vec()));
        assert_eq!(get(".gitignore"), Some(GITIGNORE.as_bytes().to_vec()));
        assert_eq!(get("pinax.toml"), Some(scaffold::text().into_bytes()));
    }
}
