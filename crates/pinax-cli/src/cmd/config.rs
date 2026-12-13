//! `pinax config --check`: the store's pinax.toml validated against the registry (brain.py's `cmd_config` with
//! `--check`). The table of effective values, `--json` and `--defaults` are E05's, with local.toml.

use std::io::{self, Write};

use pinax_config::validate::{self, Check};
use pinax_kernel::store::StoreFiles;

/// Prints `config ok` when the store's pinax.toml is valid or absent; otherwise every error to `err`, one
/// `error: …` line each, then their count, or the one reason the file could not be read. The check's exit status.
pub fn check(files: &dyn StoreFiles, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let check = validate::check(files);
    match &check {
        Check::Valid => writeln!(out, "config ok")?,
        Check::Invalid(errors) => {
            for e in errors {
                writeln!(err, "error: {e}")?;
            }
            writeln!(err, "pinax config: {} error(s)", errors.len())?;
        }
        Check::Unavailable(why) => writeln!(err, "error: {why}")?,
    }
    Ok(check.exit_status())
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;

    fn run(store: &MemoryStore) -> (String, String, u8) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = check(store, &mut out, &mut err).expect("written");
        let text = |b: Vec<u8>| String::from_utf8(b).expect("text");
        (text(out), text(err), status)
    }

    #[test]
    fn a_valid_file_is_ok_and_an_invalid_one_is_counted() {
        assert_eq!(run(&MemoryStore::new()), ("config ok\n".to_owned(), String::new(), 0));
        let store = MemoryStore::new().with(validate::STORE_FILE, "[quiet]\nfocus = -1\nzzz = 1\n");
        let (out, err, status) = run(&store);
        assert_eq!((out.as_str(), status), ("", 1));
        assert_eq!(
            err,
            "error: pinax.toml: quiet.zzz: unknown key\n\
             error: pinax.toml: quiet.focus: must be between 0 and 365, got -1\n\
             pinax config: 2 error(s)\n"
        );
    }
}
