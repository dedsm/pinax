//! Starting stores: each kind the harness offers is built once a test run and copied into each test that asks for it,
//! each test still in a sandbox of its own. Nextest runs each test in a process of its own, so the builds are kept on
//! disk beside the test binary, one folder for each build of the binaries they depend on, built under a lock.

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::{Sandbox, SetUp, copy_tree};

/// What a kind of starting store runs while it is built, which decides what of a sandbox it may depend on.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Runs {
    /// git and git-crypt alone: the sandbox's clock and variables other than PATH's and git's change nothing.
    Git,
    /// pinax too: it may read the clock, any variable and the home.
    Pinax,
}

// What the copy of a build replaces: the build's own sandbox, by both of its names.
const PATHS: &str = "paths";

impl Sandbox {
    /// Makes this sandbox's starting store of `kind` (the store's path, and what beside it the kind holds) a copy of the
    /// one build of it in this test run, built by `build` in a sandbox of its own the first time it is asked for; or
    /// builds it here with `build` when this sandbox holds anything the build could depend on.
    #[track_caller]
    pub(crate) fn starting(&self, kind: &str, runs: Runs, build: fn(&Sandbox)) {
        if !self.takes_a_copy(runs) {
            build(self);
            return;
        }
        let built = self.built(kind, runs, build);
        self.copy_of(&built);
    }

    fn takes_a_copy(&self, runs: Runs) -> bool {
        let empty = |p: PathBuf| fs::read_dir(p).map(|mut d| d.next().is_none()).unwrap_or(false);
        let fresh = !self.store().exists() && !self.root().join("origin").exists();
        let env = match runs {
            Runs::Git => self.extra.iter().all(|(k, _)| k != "PATH" && !k.starts_with("GIT")),
            Runs::Pinax => self.extra.is_empty() && empty(self.home()),
        };
        fresh && env
    }

    #[track_caller]
    fn built(&self, kind: &str, runs: Runs, build: fn(&Sandbox)) -> PathBuf {
        let mut name = kind.replace(' ', "-");
        if runs == Runs::Pinax {
            name.push('@');
            name.push_str(&self.now.replace(':', "-"));
        }
        let dir = builds().join(&name);
        if dir.is_dir() {
            return dir;
        }
        fs::create_dir_all(builds()).set_up("the starting stores' folder");
        let lock = fs::File::create(builds().join(format!("{name}.lock"))).set_up("the starting store's lock");
        lock.lock().set_up("the starting store's lock, held");
        if dir.is_dir() {
            return dir;
        }
        let t = Sandbox::new().at(&self.now);
        build(&t);
        for repo in ["store", "origin"] {
            let at = t.real().join(repo);
            if at.join(".git").is_dir() {
                let status = t.git_in(&at, &["status", "--porcelain"]).set_up();
                assert!(
                    status.stdout.is_empty(),
                    "{}the {kind} store is not clean once built:\n{}",
                    crate::SETUP,
                    status.stdout
                );
            }
        }
        let part = dir.with_extension("part");
        let _ = fs::remove_dir_all(&part);
        for sub in ["store", "origin", "home"] {
            if t.real().join(sub).exists() {
                copy_tree(&t.real().join(sub), &part.join(sub));
            }
        }
        fs::write(part.join(PATHS), format!("{}\n{}\n", t.real().display(), t.root().display()))
            .set_up("the build's paths");
        fs::rename(&part, &dir).set_up("the starting store kept");
        dir
    }

    #[track_caller]
    fn copy_of(&self, built: &Path) {
        let paths = fs::read_to_string(built.join(PATHS)).set_up("the build's paths");
        let mut old = paths.lines();
        let (real, root) = (old.next().set_up("its real path"), old.next().set_up("its link"));
        let swaps = [
            (real.as_bytes(), self.real().display().to_string()),
            (root.as_bytes(), self.root().display().to_string()),
        ];
        for entry in fs::read_dir(built).set_up("the starting store") {
            let from = entry.set_up("the starting store").path();
            if !from.is_dir() {
                continue;
            }
            let to = self.real().join(from.file_name().set_up("a name"));
            copy_tree(&from, &to);
            for file in walkdir::WalkDir::new(&to).into_iter().filter_entry(|e| e.file_name() != "objects") {
                let file = file.set_up("a copied file");
                if !file.file_type().is_file() || file.file_name() == "index" {
                    continue;
                }
                let bytes = fs::read(file.path()).set_up("a copied file");
                let mut swapped = bytes.clone();
                for (from, to) in &swaps {
                    swapped = replace(&swapped, from, to.as_bytes());
                }
                if swapped != bytes {
                    fs::write(file.path(), swapped).set_up("a copied file, its paths made this sandbox's");
                }
            }
            if to.join(".git").join("index").is_file() {
                refresh_index(&to);
            }
        }
    }
}

// Where the builds of this test run's binaries are kept: beside the test binary, in a folder named for what they
// depend on (the test binary, the pinax under test, git and git-crypt), so a rebuild of any starts afresh.
fn builds() -> PathBuf {
    let exe = std::env::current_exe().set_up("the test binary");
    let identity = |p: &Path| {
        let m = fs::metadata(p).ok();
        format!("{}:{:?}:{:?}", p.display(), m.as_ref().map(|m| m.len()), m.and_then(|m| m.modified().ok()))
    };
    let key =
        [identity(&exe), identity(&crate::bin()), identity(&crate::on_path("git")), identity(&crate::git_crypt())]
            .join("\n");
    let digest = sha1_smol::Sha1::from(key).digest().to_string();
    exe.parent().set_up("the test binary's folder").join("pinax-spec-starting").join(&digest[..16])
}

fn replace(bytes: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(from) {
            out.extend_from_slice(to);
            i += from.len();
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    out
}

// The index of the copied checkout at `dir`, its entries' file system data made the copies' own, so git sees each file
// clean as the build left it without cleaning it through git-crypt again. Each working file is first dated two
// seconds back, so none is newer than the index written after it (git checks a racily clean file's content).
// Our own code: D-031, "index stat refresh".
#[track_caller]
fn refresh_index(dir: &Path) {
    let path = dir.join(".git").join("index");
    let mut index = fs::read(&path).set_up("the copied index");
    let word = |b: &[u8], at: usize| u32::from_be_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]);
    assert!(index.starts_with(b"DIRC"), "{}the copied index is no git index", crate::SETUP);
    let version = word(&index, 4);
    assert!(matches!(version, 2 | 3), "{}the copied index is version {version}, not 2 or 3", crate::SETUP);
    let entries = word(&index, 8);
    let mut at = 12;
    for _ in 0..entries {
        let flags = u16::from_be_bytes([index[at + 60], index[at + 61]]);
        let extended = if flags & 0x4000 != 0 { 2 } else { 0 };
        let name_at = at + 62 + extended;
        let name_len = index[name_at..].iter().position(|&b| b == 0).set_up("an index entry's path");
        let name = std::str::from_utf8(&index[name_at..name_at + name_len]).set_up("an index entry's path");
        let file = dir.join(name);
        let meta = fs::symlink_metadata(&file).set_up("a copied file");
        if meta.file_type().is_file() {
            let back = meta.modified().set_up("its time") - Duration::from_secs(2);
            let handle = fs::OpenOptions::new().write(true).open(&file).set_up("a copied file");
            handle.set_modified(back.max(SystemTime::UNIX_EPOCH)).set_up("a copied file, dated");
        }
        let meta = fs::symlink_metadata(&file).set_up("a copied file");
        let stat =
            [meta.ctime(), meta.ctime_nsec(), meta.mtime(), meta.mtime_nsec(), meta.dev() as i64, meta.ino() as i64];
        for (i, value) in stat.into_iter().enumerate() {
            index[at + 4 * i..at + 4 * i + 4].copy_from_slice(&(value as u32).to_be_bytes());
        }
        for (i, value) in [meta.uid(), meta.gid(), meta.size() as u32].into_iter().enumerate() {
            index[at + 28 + 4 * i..at + 32 + 4 * i].copy_from_slice(&value.to_be_bytes());
        }
        at += (62 + extended + name_len + 8) & !7;
    }
    let body = index.len() - 20;
    let digest = sha1_smol::Sha1::from(&index[..body]).digest().bytes();
    index[body..].copy_from_slice(&digest);
    fs::write(&path, index).set_up("the copied index, refreshed");
}
