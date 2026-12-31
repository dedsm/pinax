use std::fs;
use std::io::{BufRead as _, BufReader};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use serde_json::{Value, json};

use crate::{Asking, Curl, Sandbox, SetUp};

pub const NEWER: &str = "99.0.0";

pub const ADDRESS: &str = "https://api.github.com/repos/dedsm/pinax/releases/latest";

pub const NEW: [&str; 2] =
    ["The day says how long a meeting takes, by `pinax day`.", "Open it large shows a session over the page."];

pub const REST: &str = "Two mended faults.";

pub const NOTES: &str = "## Release Notes

### New

- The day says how long a meeting takes, by `pinax day`.
  Get it with Nix: set `programs.pinax.app.enable = true` and rebuild.
  Get it without Nix: run `pinax setup` in a terminal.
- **Open it large** shows a session
  over the page.
  Try it: press **Open it large**: https://dedsm.github.io/pinax/guides/

### Fixed

- A link to nowhere is told.
- A box that shut too early stays.

## Install pinax-cli 99.0.0

### Install prebuilt binaries via shell script

- This is of no release's notes.
";

pub const RECORD: &str = ".local/state/pinax/newest.json";

const WAIT: Duration = Duration::from_secs(30);

pub struct Heard(Receiver<()>);

pub fn page_of(version: &str) -> String {
    format!("https://github.com/dedsm/pinax/releases/tag/v{version}")
}

impl Sandbox {
    #[track_caller]
    pub fn newest_is(&self, version: &str) {
        self.newest_says(version, NOTES);
    }

    #[track_caller]
    pub fn newest_says(&self, version: &str, notes: &str) {
        let release = json!({
            "tag_name": format!("v{version}"),
            "name": format!("{version} - 2026-12-09"),
            "html_url": page_of(version),
            "draft": false,
            "prerelease": false,
            "body": notes,
        });
        self.github_answers(&release.to_string());
    }

    #[track_caller]
    pub fn github_answers(&self, text: &str) {
        fs::write(self.real().join("curl/newest"), text).set_up("what GitHub answers");
    }
}

impl Sandbox {
    pub fn last_asked_for(&self) -> Option<String> {
        let held = fs::read_to_string(self.home().join(RECORD)).ok()?;
        serde_json::from_str::<Value>(&held).ok()?["asked"].as_str().map(str::to_owned)
    }

    #[track_caller]
    pub fn hears_curl(&self) -> Heard {
        let heard = self.real().join("curl/heard");
        self.shell(&format!("mkfifo '{}'", heard.display()), &[]).set_up();
        let held = fs::File::options().read(true).write(true).open(&heard).set_up("where curl says it was asked");
        let (says, hears) = channel();
        std::thread::spawn(move || {
            let mut lines = BufReader::new(held).lines();
            while lines.next().is_some_and(|line| line.is_ok()) && says.send(()).is_ok() {}
        });
        Heard(hears)
    }
}

impl Heard {
    #[track_caller]
    pub fn was_asked(&self) {
        assert!(self.0.recv_timeout(WAIT).is_ok(), "nothing was asked in {WAIT:?}");
    }
}

impl Curl {
    pub fn asked_but_for_the_newest(&self) -> Vec<String> {
        self.asked().into_iter().filter(|asked| !asked.contains("api.github.com")).collect()
    }

    pub fn asked_for_the_newest(&self) -> usize {
        self.asked().iter().filter(|asked| asked.contains("api.github.com")).count()
    }
}

impl Asking {
    #[track_caller]
    pub fn looks_again(&mut self) -> Value {
        self.post("/api/computer/newest", &Value::Null)
    }

    #[track_caller]
    pub fn hears_of_the_newest(&mut self) -> Value {
        loop {
            let newest = self.get("/api/computer")["computer"]["newest"].clone();
            assert!(newest.is_object(), "the page says nothing of the newest Pinax");
            if newest["looked"].is_string() {
                return newest;
            }
            self.is_told();
        }
    }
}
