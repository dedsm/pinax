use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use bstr::ByteSlice as _;
use serde_json::{Value, json};

use crate::hc::script;
use crate::release::Release;
use crate::starting::Runs;
use crate::store::VERSION;
use crate::{Asking, Curl, Sandbox, Serving, SetUp};

pub static NEXT: LazyLock<String> =
    LazyLock::new(|| VERSION.chars().map(|one| if one.is_ascii_digit() { '9' } else { one }).collect());

pub const UPDATE: &str = "/api/computer/update";

pub const RESTART: &str = "/api/computer/restart";

pub const RETRY: &str = "/api/computer/retry";

const RELEASED: &str = "released";

const RECEIPT: &str = ".config/pinax-cli/pinax-cli-receipt.json";

const REPLACES_AND_FAILS: &str = r#"#!/bin/sh
at=${PINAX_CLI_INSTALL_DIR:-$HOME/.local/bin}
echo 'half of it' > "$at/pinax.new"
mv "$at/pinax.new" "$at/pinax"
echo '{}' > "$HOME/.config/pinax-cli/pinax-cli-receipt.json"
echo 'ERROR: no room left' >&2
exit 1
"#;

const REPLACES_AND_WAITS: &str = r#"#!/bin/sh
at=${PINAX_CLI_INSTALL_DIR:-$HOME/.local/bin}
echo 'half of it' > "$at/pinax.new"
mv "$at/pinax.new" "$at/pinax"
echo '{}' > "$HOME/.config/pinax-cli/pinax-cli-receipt.json"
echo 'half way' > "$HOME/half-way"
read -r _ < "$HOME/never"
"#;

const SUM: &str = "sha256sum";

fn kept_in(home: &Path) -> PathBuf {
    home.join(RELEASED).join(format!("v{}", *NEXT))
}

fn builds_the_next(s: &Sandbox) {
    let release = Release::built_as(s, &NEXT);
    let kept = kept_in(&s.home());
    fs::create_dir_all(&kept).set_up("the release's folder");
    for file in [release.archive(), release.installer()] {
        fs::copy(&file, kept.join(file.file_name().set_up("a name"))).set_up("a file of the release");
    }
}

impl Sandbox {
    #[track_caller]
    pub fn with_the_next_released(self) -> Sandbox {
        let built = self.built("the next release", Runs::Pinax, builds_the_next);
        let s = self.with_pinax_installed().with_timers().with_curl_on_the_path();
        let served = s.curl().serves_its_releases_from();
        let from = kept_in(&built.join("home"));
        let to = served.join(from.file_name().set_up("a version"));
        fs::create_dir_all(&to).set_up("what is released");
        for file in fs::read_dir(from).set_up("the release's files") {
            let file = file.set_up("a file").path();
            fs::copy(&file, to.join(file.file_name().set_up("a name"))).set_up("a file of the release");
        }
        s.newest_is(&NEXT);
        s
    }

    #[track_caller]
    pub fn with_no_program_that_takes_a_sum(self) -> Sandbox {
        let folder = self.real().join("all-but-one");
        fs::create_dir_all(&folder).set_up("a folder of programs");
        let mut command = self.command(Path::new("sh"), self.root());
        let path = command.args(["-c", "printf %s \"$PATH\""]).output().set_up("the PATH").stdout;
        for from in std::env::split_paths(&String::from_utf8(path).set_up("UTF-8")) {
            for program in fs::read_dir(from).into_iter().flatten().flatten() {
                let at = folder.join(program.file_name());
                if program.file_name() != SUM && at.symlink_metadata().is_err() {
                    std::os::unix::fs::symlink(program.path(), at).set_up("a program");
                }
            }
        }
        self.with_env("PATH", folder.to_str().set_up("UTF-8"))
    }

    #[track_caller]
    pub fn version_of(&self, program: &Path) -> String {
        let said = self.runner(program).run(&["--version"]).set_up().stdout.trim().to_owned();
        said.rsplit(' ').next().set_up("a version").to_owned()
    }

    #[track_caller]
    pub fn installed_version(&self) -> String {
        self.version_of(&self.installed())
    }

    #[track_caller]
    pub fn receipt(&self) -> Vec<u8> {
        fs::read(self.home().join(RECEIPT)).set_up("what the install script noted down")
    }

    #[track_caller]
    pub fn has_pinax_installed_in(&self, folder: &str) -> PathBuf {
        let (was, folder) = (self.installed(), self.home().join(folder));
        fs::create_dir_all(&folder).set_up("a folder the person chose");
        let is = folder.join(was.file_name().set_up("a name"));
        fs::rename(&was, &is).set_up("Pinax in that folder");
        let from = was.parent().set_up("a folder").to_str().set_up("UTF-8");
        let receipt = self.receipt().replace(from, folder.to_str().set_up("UTF-8"));
        assert_ne!(receipt, self.receipt(), "the folder is noted down");
        fs::write(self.home().join(RECEIPT), receipt).set_up("what the install script notes down there");
        is
    }

    #[track_caller]
    pub fn at_a_terminal_that_stays(&self, program: &Path) -> Terminal<'_> {
        let runs = "trap : INT; \"$0\" web; echo \"ended $?\"";
        let args = ["run", "--bg", "sh", "-c", runs, program.to_str().set_up("UTF-8")];
        let ran: Value = serde_json::from_str(&self.hc(&[], &args).set_up().stdout).set_up("hc's JSON");
        Terminal { sandbox: self, named: ran["address"].as_str().set_up("an address").to_owned() }
    }
}

pub struct Terminal<'s> {
    sandbox: &'s Sandbox,
    named: String,
}

impl Terminal<'_> {
    #[track_caller]
    pub fn shows(&self, wanted: &str) -> String {
        let read = || self.sandbox.hc(&[], &["read", &self.named]).stdout;
        let shown = (0..5000).map(|_| read()).find(|shown| shown.contains(wanted));
        shown.unwrap_or_else(|| panic!("expected {wanted:?} at the terminal, which shows:\n{}", read()))
    }

    #[track_caller]
    pub fn is_interrupted(&self) {
        self.sandbox.hc(&[], &["keys", &self.named, "ctrl+c"]).set_up();
    }
}

impl Sandbox {
    #[track_caller]
    pub fn has_an_installer_that_waits_once_it_replaced_pinax(&self) -> PathBuf {
        self.shell("mkfifo \"$HOME/half-way\" \"$HOME/never\"", &[]).set_up();
        script(&self.curl().file("-installer.sh"), REPLACES_AND_WAITS);
        self.home().join("half-way")
    }
}

impl Curl {
    #[track_caller]
    fn file(&self, ending: &str) -> PathBuf {
        let files =
            fs::read_dir(self.serves_its_releases_from().join(format!("v{}", *NEXT))).set_up("what is released");
        let mut files = files.map(|file| file.set_up("a file").path());
        files.find(|file| file.to_string_lossy().ends_with(ending)).set_up(ending)
    }

    #[track_caller]
    pub fn hands_a_spoilt_release(&self) {
        let archive = self.file(".tar.gz");
        let mut held = fs::read(&archive).set_up("the release");
        held.push(b'\n');
        fs::write(archive, held).set_up("a release with a byte more");
    }

    #[track_caller]
    pub fn hands_an_installer_cut_short(&self) {
        let installer = self.file("-installer.sh");
        let held = fs::read_to_string(&installer).set_up("the install script");
        let (begins, _) = held.split_once("usage() {").set_up("where the install script begins its work");
        fs::write(installer, begins).set_up("an install script cut short");
    }

    #[track_caller]
    pub fn hands_an_installer_that_fails_once_it_replaced_pinax(&self) {
        script(&self.file("-installer.sh"), REPLACES_AND_FAILS);
    }

    #[track_caller]
    pub fn has_no_archive(&self) {
        fs::remove_file(self.file(".tar.gz")).set_up("a release with no archive");
    }
}

impl Asking {
    #[track_caller]
    pub fn updates(&mut self) -> Value {
        self.looks_again();
        self.post(UPDATE, &Value::Null)
    }

    #[track_caller]
    pub fn starts_again(&mut self) -> String {
        assert_eq!(self.updates(), json!({"in_place": true}));
        self.post(RESTART, &Value::Null)["address"].as_str().set_up("the address of the next run").to_owned()
    }
}

impl Serving<'_> {
    #[track_caller]
    pub fn goes_on_as_the_next(&mut self) -> String {
        let said = self.says_a_line();
        assert!(said.contains(NEXT.as_str()), "the run that goes on says which Pinax it is: {said}");
        said
    }
}
