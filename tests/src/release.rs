use std::collections::BTreeMap;
use std::fs;
use std::os::unix::ffi::OsStringExt as _;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};

use bstr::ByteSlice as _;
use serde_json::{Value, json};

use crate::hc::script;
use crate::store::VERSION;
use crate::{Run, Runner, Sandbox, SetUp, bin, checkout, fixture};

const SETTINGS: &str = "dist-workspace.toml";

const COPIED: [&str; 6] = [SETTINGS, "Cargo.toml", "Cargo.lock", "README.md", "LICENSE", "CHANGELOG.md"];

const LINKED: [&str; 5] = [".github", "crates", "tests", "tools", "xtask"];

pub const SHELLS: [(&str, &str); 2] = [(".bashrc", "alias ll='ls -l'"), (".bash_profile", "export EDITOR=vi\n")];

const NEVER_ASKED: &str = "release/an-authority-of-nobody.pem";

const COMPILED: &str =
    "#!/bin/sh\nif [ \"$1\" = build ]; then exec cat \"$COMPILED\"; fi\nexec \"$REAL_CARGO\" \"$@\"\n";

pub struct Release<'s> {
    sandbox: &'s Sandbox,
    tree: PathBuf,
}

fn text(path: &Path) -> &str {
    path.to_str().set_up("a path in UTF-8")
}

pub const MACHINES: [&str; 3] = ["aarch64-apple-darwin", "aarch64-unknown-linux-gnu", "x86_64-unknown-linux-gnu"];

fn this_machine() -> String {
    let system = if cfg!(target_os = "macos") { "apple-darwin" } else { "unknown-linux-gnu" };
    format!("{}-{system}", std::env::consts::ARCH)
}

#[track_caller]
fn says_it_is(pinax: &Path, version: &str) {
    assert_eq!(version.len(), VERSION.len(), "{version} takes the place of {VERSION} in a program");
    let held = fs::read(pinax).set_up("the program");
    fs::write(pinax, held.replace(VERSION, version)).set_up("the program of another version");
    if cfg!(target_os = "macos") {
        let signed = std::process::Command::new("codesign").args(["--force", "--sign", "-"]).arg(pinax).output();
        Run::from(signed.set_up("codesign")).set_up();
    }
}

impl<'s> Release<'s> {
    #[track_caller]
    pub fn planned(sandbox: &'s Sandbox) -> Release<'s> {
        Release::planned_as(sandbox, VERSION)
    }

    #[track_caller]
    fn planned_as(sandbox: &'s Sandbox, version: &str) -> Release<'s> {
        assert!(checkout().join(SETTINGS).is_file(), "expected what a release holds in {SETTINGS}");
        let tree = sandbox.real().join("release");
        fs::create_dir_all(tree.join("target/distrib")).set_up("the release's folder");
        for file in COPIED {
            fs::copy(checkout().join(file), tree.join(file)).set_up(file);
        }
        for folder in LINKED {
            symlink(checkout().join(folder), tree.join(folder)).set_up(folder);
        }
        let manifest = tree.join("Cargo.toml");
        let written = fs::read_to_string(&manifest).set_up("the workspace's manifest");
        let named = written.replacen(&format!("version = \"{VERSION}\""), &format!("version = \"{version}\""), 1);
        fs::write(manifest, named).set_up("the workspace's manifest");
        Release { sandbox, tree }
    }

    #[track_caller]
    pub fn built(sandbox: &'s Sandbox) -> Release<'s> {
        Release::built_as(sandbox, VERSION)
    }

    #[track_caller]
    pub(crate) fn built_as(sandbox: &'s Sandbox, version: &str) -> Release<'s> {
        let release = Release::planned_as(sandbox, version);
        release.stand_in_for_the_compiler(version);
        let target = format!("--target={}", this_machine());
        let built = release.dist(&["build", "--artifacts=local", &target, "--output-format=json"]);
        for machine in MACHINES {
            let built = built.stdout.replace(&this_machine(), machine);
            fs::write(release.folder().join(format!("{machine}-dist-manifest.json")), built).set_up("what was built");
        }
        release.dist(&["build", "--artifacts=global", "--output-format=json"]);
        release
    }

    #[track_caller]
    pub fn has_changelog(&self, text: &str) {
        fs::write(self.tree.join("CHANGELOG.md"), text).set_up("the release's changelog");
    }

    fn programs(&self) -> PathBuf {
        self.sandbox.real().join("release-programs")
    }

    #[track_caller]
    fn stand_in_for_the_compiler(&self, version: &str) {
        let programs = self.programs();
        fs::create_dir_all(programs.join("built")).set_up("a folder");
        let pinax = programs.join("built/pinax");
        let binary = bin();
        self.sandbox.tool_in(Path::new("strip"), &self.tree, &["-o", text(&pinax), text(&binary)]).set_up();
        if version != VERSION {
            says_it_is(&pinax, version);
        }
        let asked = ["metadata", "--no-deps", "--format-version=1"];
        let metadata = self.sandbox.tool_in(Path::new("cargo"), &self.tree, &asked).set_up();
        let metadata: Value = serde_json::from_str(&metadata.stdout).set_up("cargo's metadata");
        let mut packages = metadata["packages"].as_array().into_iter().flatten();
        let package = packages.find(|package| package["name"] == "pinax-cli").set_up("the package of pinax");
        let target = package["targets"].as_array().into_iter().flatten().find(|target| target["name"] == "pinax");
        let compiled = json!({
            "reason": "compiler-artifact",
            "package_id": package["id"],
            "manifest_path": package["manifest_path"],
            "target": target.set_up("the target of pinax"),
            "profile": {
                "opt_level": "3", "debuginfo": 0, "debug_assertions": false, "overflow_checks": false, "test": false,
            },
            "features": [],
            "filenames": [text(&pinax)],
            "executable": text(&pinax),
            "fresh": false,
        });
        fs::write(programs.join("compiled.json"), format!("{compiled}\n")).set_up("what the compiler says");
        fs::create_dir_all(programs.join("bin")).set_up("a folder");
        script(&programs.join("bin/cargo"), COMPILED);
    }

    #[track_caller]
    pub fn dist(&self, args: &[&str]) -> Run {
        let programs = self.programs();
        let path = std::env::var_os("PATH").unwrap_or_default();
        let path = std::iter::once(programs.join("bin")).chain(std::env::split_paths(&path));
        let path = std::env::join_paths(path).set_up("a PATH");
        let caller_home = std::env::var("HOME").set_up("the caller's home");
        let cargo_home = std::env::var("CARGO_HOME").unwrap_or_else(|_| format!("{caller_home}/.cargo"));
        let (compiled, cargo) = (programs.join("compiled.json"), crate::on_path("cargo"));
        let authority = fixture(NEVER_ASKED);
        let env = [
            ("SSL_CERT_FILE", text(&authority)),
            ("PATH", path.to_str().set_up("a PATH in UTF-8")),
            ("CARGO_HOME", &cargo_home),
            ("CARGO_NET_OFFLINE", "true"),
            ("COMPILED", text(&compiled)),
            ("REAL_CARGO", text(&cargo)),
        ];
        self.sandbox.runner("dist").cwd(&self.tree).env(&env).run(args).ok()
    }

    pub fn folder(&self) -> PathBuf {
        self.tree.join("target/distrib")
    }

    #[track_caller]
    fn one(&self, ending: &str) -> PathBuf {
        let files = fs::read_dir(self.folder()).set_up("the release's files");
        let mut found = files.map(|file| file.set_up("a file").path()).filter(|file| text(file).ends_with(ending));
        found.next().unwrap_or_else(|| panic!("expected a file of the release that ends with {ending}"))
    }

    #[track_caller]
    pub fn archive(&self) -> PathBuf {
        self.one(".tar.gz")
    }

    #[track_caller]
    pub fn installer(&self) -> PathBuf {
        self.one("-installer.sh")
    }

    #[track_caller]
    pub fn install(&self) -> Run {
        let from = format!("file://{}", text(&self.folder()));
        self.sandbox.runner("sh").env(&[("INSTALLER_DOWNLOAD_URL", &from)]).run(&[text(&self.installer())])
    }
}

impl Sandbox {
    #[track_caller]
    pub fn with_pinax_installed(self) -> Sandbox {
        self.built_once("installed", |s| {
            for (file, held) in SHELLS {
                fs::write(s.home().join(file), held).set_up("a shell's settings");
            }
            Release::built(s).install().set_up();
        });
        self
    }

    pub fn installed(&self) -> PathBuf {
        self.home().join(".local/bin/pinax")
    }

    pub fn installed_pinax(&self) -> Runner<'_> {
        self.runner(self.installed())
    }

    #[track_caller]
    pub fn files_of_home(&self) -> BTreeMap<String, (u32, Vec<u8>)> {
        let home = self.home();
        let named = |file: Result<walkdir::DirEntry, walkdir::Error>| {
            let file = there(file.map_err(std::io::Error::from), "a file")?;
            let name = file.path().strip_prefix(&home).set_up("a path of the home").to_string_lossy().into_owned();
            let mode = there(file.path().symlink_metadata(), "a file's mode")?.permissions().mode();
            let held = match file.file_type() {
                kind if kind.is_dir() => Vec::new(),
                kind if kind.is_symlink() => {
                    there(fs::read_link(file.path()), "a link read")?.into_os_string().into_vec()
                }
                _ => there(fs::read(file.path()), "a file read")?,
            };
            Some((name, (mode, held)))
        };
        walkdir::WalkDir::new(&home).follow_root_links(true).into_iter().filter_map(named).collect()
    }
}

#[track_caller]
fn there<T>(read: std::io::Result<T>, what: &str) -> Option<T> {
    match read {
        Err(gone) if gone.kind() == std::io::ErrorKind::NotFound => None,
        read => Some(read.set_up(what)),
    }
}
