use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Read as _;
use std::path::{Path, PathBuf};

use zip::ZipArchive;

use crate::hc::script;
use crate::{Sandbox, SetUp};

const ARCHIVE: &str = "PINAX_ELECTRON_ARCHIVE";

pub const APP: &str = if cfg!(target_os = "macos") { "Applications/Pinax.app" } else { ".local/share/pinax-app" };

pub const ENTRY: Option<&str> =
    if cfg!(target_os = "macos") { None } else { Some(".local/share/applications/pinax.desktop") };

pub const WINDOW: &str =
    if cfg!(target_os = "macos") { "Library/Application Support/pinax-app" } else { ".config/pinax-app" };

pub const PROGRAM: &str = if cfg!(target_os = "macos") { "Contents/MacOS/Electron" } else { "electron" };

pub const RESOURCES: &str = if cfg!(target_os = "macos") { "Contents/Resources" } else { "resources" };

const RECORD: &str = "installed.json";

const IN_THE_ARCHIVE: &str = if cfg!(target_os = "macos") { "Electron.app/" } else { "" };

const CURL: &str = r#"#!/bin/sh
at=${0%/*}/../curl
echo "$*" >> "$at/asked"
[ ! -p "$at/heard" ] || echo asked > "$at/heard"
if [ -e "$at/once" ] && [ "$(wc -l < "$at/asked")" -gt 1 ]; then : > "$at/offline"; fi
if [ -e "$at/offline" ]; then echo 'curl: (6) Could not resolve host: github.com' >&2; exit 6; fi
follows= fails= from= to=
while [ $# -gt 0 ]; do
    case $1 in
        -o | --output) to=$2; shift ;;
        -L | --location) follows=yes ;;
        -f | --fail) fails=yes ;;
        *://*) from=$1 ;;
    esac
    shift
done
case $from in
    https://api.github.com/*)
        if [ ! -e "$at/newest" ]; then echo 'curl: (22) The requested URL returned error: 404' >&2; exit 22; fi
        if [ "$to" ]; then cat "$at/newest" > "$to"; else cat "$at/newest"; fi
        exit ;;
    https://github.com/dedsm/pinax/releases/download/*)
        if [ ! -e "$at/releases/${from#*/download/}" ]; then
            echo 'curl: (22) The requested URL returned error: 404' >&2
            exit 22
        fi
        if [ "$to" ]; then cat "$at/releases/${from#*/download/}" > "$to"; else cat "$at/releases/${from#*/download/}"; fi
        exit ;;
esac
serves=$(cat "$at/serves")
case $from in
    $serves) ;;
    *)
        if [ "$fails" ]; then echo 'curl: (22) The requested URL returned error: 404' >&2; exit 22; fi
        echo 'Not Found' > "$to"
        exit ;;
esac
if [ "$follows" ]; then cat "$at/hands" > "$to"; else : > "$to"; fi
"#;

pub struct Curl {
    at: PathBuf,
}

fn system() -> String {
    let system = if cfg!(target_os = "macos") { "darwin" } else { "linux" };
    format!("{system}-{}", if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" })
}

#[track_caller]
fn archive() -> ZipArchive<File> {
    let what = format!("{ARCHIVE}, the makers' own (run through scripts/dev)");
    ZipArchive::new(File::open(std::env::var_os(ARCHIVE).set_up(&what)).set_up(&what)).set_up(&what)
}

#[track_caller]
fn version() -> String {
    let mut version = String::new();
    archive().by_name("version").set_up("Electron's version").read_to_string(&mut version).set_up("Electron's version");
    version.trim().to_owned()
}

impl Sandbox {
    #[track_caller]
    pub fn with_curl(self) -> Sandbox {
        let at = self.curl().at;
        fs::create_dir_all(&at).set_up("what curl's stand-in keeps");
        let is_there = std::env::var_os(ARCHIVE);
        let version = is_there.as_ref().map_or("*".to_owned(), |_| version());
        let release = format!("https://github.com/electron/electron/releases/download/v{version}");
        fs::write(at.join("serves"), format!("{release}/electron-v{version}-{}.zip", system())).set_up("an address");
        let archive = is_there.unwrap_or_else(|| format!("{ARCHIVE}-is-not-set").into());
        std::os::unix::fs::symlink(archive, at.join("hands")).set_up("what curl's stand-in hands over");
        let curl = self.programs().join("curl-instead");
        script(&curl, CURL);
        self.with_env("PINAX_CURL", curl.to_str().set_up("UTF-8"))
    }

    #[track_caller]
    pub fn with_curl_on_the_path(self) -> Sandbox {
        let s = self.with_curl();
        let folder = s.programs().join("on-the-path");
        fs::create_dir_all(&folder).set_up("a folder of programs");
        let curl = s.programs().join("curl-instead");
        script(&folder.join("curl"), &format!("#!/bin/sh\nexec '{}' \"$@\"\n", curl.display()));
        let path = std::env::var_os("PATH").unwrap_or_default();
        let path = std::env::join_paths([folder].into_iter().chain(std::env::split_paths(&path))).set_up("a PATH");
        s.with_env("PATH", path.to_str().set_up("UTF-8")).with_env("PINAX_CURL", "")
    }

    pub fn curl(&self) -> Curl {
        Curl { at: self.real().join("curl") }
    }

    #[track_caller]
    pub fn has_the_app_of_another_electron(&self) {
        let record = self.home().join(APP).join(RESOURCES).join(RECORD);
        let held = fs::read_to_string(&record).set_up("which Electron is there");
        let older = held.replace(&version(), "1.0.0");
        assert_ne!(older, held, "{} says which Electron is there", record.display());
        fs::write(record, older).set_up("an older Electron's");
        fs::write(self.home().join(APP).join("only-the-older-has-it"), "").set_up("a file of an older Electron");
    }
}

impl Curl {
    pub fn asked(&self) -> Vec<String> {
        let asked = fs::read_to_string(self.at.join("asked")).unwrap_or_default();
        asked.lines().map(str::to_owned).collect()
    }

    pub(crate) fn serves_its_releases_from(&self) -> PathBuf {
        self.at.join("releases")
    }

    #[track_caller]
    pub fn is_offline(&self) {
        fs::write(self.at.join("offline"), "").set_up("a computer with no network");
    }

    #[track_caller]
    pub fn hands_the_archive_once(&self) {
        fs::write(self.at.join("once"), "").set_up("a network that goes after the first");
    }

    #[track_caller]
    pub fn is_online_again(&self) {
        fs::remove_file(self.at.join("offline")).set_up("the network again");
    }

    #[track_caller]
    pub fn has_no_electron(&self) {
        fs::rename(self.at.join("serves"), self.at.join("served")).set_up("makers with no such release");
        fs::write(self.at.join("serves"), "nothing").set_up("makers with no such release");
    }

    #[track_caller]
    pub fn has_electron_again(&self) {
        fs::rename(self.at.join("served"), self.at.join("serves")).set_up("the makers' release again");
    }

    #[track_caller]
    fn hands(&self) -> PathBuf {
        let at = self.at.join("hands");
        fs::remove_file(&at).set_up("another file in the archive's place");
        at
    }

    #[track_caller]
    pub fn hands_what_is_no_archive(&self) {
        fs::write(self.hands(), "not an archive").set_up("another file in the archive's place");
    }

    #[track_caller]
    pub fn hands_the_archive_with_a_byte_more(&self) {
        let mut spoilt = fs::read(std::env::var_os(ARCHIVE).set_up(ARCHIVE)).set_up(ARCHIVE);
        spoilt.push(b'\n');
        fs::write(self.hands(), spoilt).set_up("another file in the archive's place");
    }

    #[track_caller]
    pub fn hands_the_archive(&self) {
        std::os::unix::fs::symlink(std::env::var_os(ARCHIVE).set_up(ARCHIVE), self.hands()).set_up("the archive again");
    }

    #[track_caller]
    pub fn megabytes(&self) -> u64 {
        let length = fs::metadata(std::env::var_os(ARCHIVE).set_up(ARCHIVE)).set_up(ARCHIVE).len();
        (length + 500_000) / 1_000_000
    }

    #[track_caller]
    pub fn electron_s_files(&self) -> BTreeMap<PathBuf, (u32, u64)> {
        let mut archive = archive();
        let mut files = BTreeMap::new();
        for one in 0..archive.len() {
            let file = archive.by_index(one).set_up("a file of the archive");
            let name = file.name().set_up("its name").into_owned();
            if let Some(name) = name.strip_prefix(IN_THE_ARCHIVE).filter(|_| !file.is_dir()) {
                files.insert(Path::new(name).to_path_buf(), (file.unix_mode().set_up("its mode"), file.size()));
            }
        }
        files
    }
}
