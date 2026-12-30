use std::ffi::OsString;
use std::fs::{self, File};
use std::io;
use std::path::Path;

use pinax_exec::run::Command;
use pinax_exec::tool::Tool;
use pinax_lifecycle::ports::Electron;
use sha2::{Digest, Sha256};
use zip::ZipArchive;

const ARCHIVE: &str = "electron.zip";

const BY_HTTPS_ALONE: [&str; 7] =
    ["--fail", "--silent", "--show-error", "--location", "--proto", "=https", "--tlsv1.2"];

const UNLESS_IT_STALLS: [&str; 6] = ["--connect-timeout", "30", "--speed-limit", "1000", "--speed-time", "60"];

pub struct Release {
    curl: Tool,
    path: Option<OsString>,
}

impl Release {
    pub fn new(curl: Tool, path: Option<OsString>) -> Release {
        Release { curl, path }
    }

    fn download(&self, url: &str, to: &Path) -> Result<(), String> {
        if let Some(missing) = self.curl.missing(self.path.as_deref()) {
            return Err(missing.to_string());
        }
        let curl = Command::new(self.curl.program()).args(BY_HTTPS_ALONE).args(UNLESS_IT_STALLS);
        let ran = curl.args(["--output".as_ref(), to.as_os_str(), url.as_ref()]).run();
        ran.detail().map_or(Ok(()), |why| Err(format!("Electron could not be fetched ({why})")))
    }
}

fn sum(file: &Path) -> io::Result<String> {
    let mut hasher = Sha256::new();
    io::copy(&mut File::open(file)?, &mut hasher)?;
    Ok(format!("{:x}", hasher.finalize()))
}

fn unpacked(archive: &Path, into: &Path) -> Result<(), String> {
    let file = File::open(archive).map_err(|why| why.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|why| why.to_string())?;
    archive.extract(into).map_err(|why| why.to_string())
}

impl Electron for Release {
    fn fetch(&self, url: &str, sha256: &str, into: &Path) -> Result<(), String> {
        let at = |why: io::Error| format!("{}: {why}", into.display());
        if into.exists() {
            fs::remove_dir_all(into).map_err(at)?;
        }
        fs::create_dir_all(into).map_err(at)?;
        let archive = into.join(ARCHIVE);
        self.download(url, &archive)?;
        let held = sum(&archive).map_err(at)?;
        if held != sha256 {
            return Err(format!(
                "what {url} gave is not the Electron this Pinax was built with: its SHA-256 is {held}, not {sha256}. \
                 Nothing of it was kept"
            ));
        }
        unpacked(&archive, into).map_err(|why| format!("Electron could not be unpacked ({why})"))?;
        fs::remove_file(&archive).map_err(at)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;
    use std::os::unix::fs::PermissionsExt as _;

    use zip::write::{SimpleFileOptions, ZipWriter};

    use super::*;

    const CURL: &str = "#!/bin/sh\nat=${0%/*}\necho \"$*\" > \"$at/asked\"\nwhile [ \"$1\" != --output ]; do shift; done\ncat \"$at/hands\" > \"$2\"\n";

    struct Makers {
        at: tempfile::TempDir,
    }

    impl Makers {
        fn hand(bytes: &[u8]) -> Makers {
            let at = tempfile::tempdir().expect("a folder");
            fs::write(at.path().join("hands"), bytes).expect("what is handed over");
            fs::write(at.path().join("curl"), CURL).expect("a program");
            fs::set_permissions(at.path().join("curl"), fs::Permissions::from_mode(0o755)).expect("one that runs");
            Makers { at }
        }

        fn release(&self) -> Release {
            let curl = self.at.path().join("curl");
            Release::new(Tool::find("curl", "PINAX_CURL", Some(curl.as_os_str()), None), None)
        }
    }

    fn archive() -> Vec<u8> {
        let mut zip = ZipWriter::new(io::Cursor::new(Vec::new()));
        zip.start_file("Electron.app/run", SimpleFileOptions::default().unix_permissions(0o755)).expect("a file");
        zip.write_all(b"#!/bin/sh\n").expect("what it holds");
        zip.add_symlink("Electron.app/current", "run", SimpleFileOptions::default()).expect("a link");
        zip.finish().expect("an archive").into_inner()
    }

    #[test]
    fn what_has_the_sum_is_unpacked_with_its_modes_and_its_links_and_the_archive_is_not_kept() {
        let bytes = archive();
        let makers = Makers::hand(&bytes);
        let into = makers.at.path().join("new/part");
        fs::create_dir_all(into.join("of-a-run-cut-short")).expect("a leftover");
        let sum = format!("{:x}", Sha256::digest(&bytes));
        makers.release().fetch("https://example.invalid/electron.zip", &sum, &into).expect("fetched");
        let mode = fs::metadata(into.join("Electron.app/run")).expect("a program").permissions().mode();
        assert_eq!(mode & 0o777, 0o755);
        assert_eq!(fs::read_link(into.join("Electron.app/current")).expect("a link"), Path::new("run"));
        assert_eq!(fs::read_dir(&into).expect("a folder").count(), 1);
        let asked = fs::read_to_string(makers.at.path().join("asked")).expect("what was asked");
        assert!(
            asked.contains("--proto =https ") && asked.trim_end().ends_with("https://example.invalid/electron.zip")
        );
    }

    #[test]
    fn what_has_another_sum_is_never_unpacked() {
        let makers = Makers::hand(&archive());
        let into = makers.at.path().join("part");
        let why = makers.release().fetch("https://example.invalid/electron.zip", &"0".repeat(64), &into);
        assert!(why.expect_err("refused").contains("SHA-256"));
        assert!(!into.join("Electron.app").exists());
    }

    #[test]
    fn a_curl_that_is_on_no_path_is_named() {
        let release = Release::new(Tool::find("curl", "PINAX_CURL", None, None), Some("/nowhere".into()));
        let folder = tempfile::tempdir().expect("a folder");
        let why = release.fetch("https://example.invalid", "", &folder.path().join("part")).expect_err("no curl");
        assert!(why.contains("curl"), "{why}");
    }
}
