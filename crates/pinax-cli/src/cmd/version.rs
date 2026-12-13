//! `pinax version`: the CLI's store format beside the store's stamp (brain.py's `cmd_version`), exit 0 only when
//! they are equal. It reads the stamp and writes nothing (`--stamp` is E10's).

use std::io::{self, Write};

use pinax_kernel::store::StoreFiles;
use pinax_lifecycle::version::VersionReport;

/// Prints `cli v23, store <shown>` on a line of its own; 0 when the store is at the CLI's version, 1 otherwise.
pub fn run(files: &dyn StoreFiles, out: &mut dyn Write) -> io::Result<u8> {
    let report = VersionReport::read(files);
    writeln!(out, "{report}")?;
    Ok(if report.current() { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;
    use pinax_lifecycle::version::STAMP;

    use super::*;

    fn version(store: &MemoryStore) -> (String, u8) {
        let mut out = Vec::new();
        let status = run(store, &mut out).expect("written");
        (String::from_utf8(out).expect("text"), status)
    }

    #[test]
    fn the_clis_version_exits_0_and_any_other_1() {
        assert_eq!(version(&MemoryStore::new().with(STAMP, "23\n")), ("cli v23, store v23\n".to_owned(), 0));
        assert_eq!(version(&MemoryStore::new().with(STAMP, "22\n")), ("cli v23, store v22\n".to_owned(), 1));
        assert_eq!(version(&MemoryStore::new()), ("cli v23, store unstamped\n".to_owned(), 1));
    }
}
