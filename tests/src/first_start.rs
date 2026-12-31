use std::fs;
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};
use walkdir::WalkDir;

use crate::reading::in_order;
use crate::site::{BASE, SITE, pages};
use crate::waiting::{field, script};
use crate::{Client, SETUP, Sandbox, SetUp, on_path};

pub const NOW: &str = "2026-12-09T09:00:00Z";

pub const TODAY: &str = "Wednesday 9 December";

pub const WELCOME: &str = "Welcome to Pinax";

pub const NONE_YET: &str = "There is none here yet.";

pub const MAKE_ONE: &str = "Make a new brain";

pub const OPEN_ONE: &str = "Open a brain you have";

pub const WHAT_ADDRESS: &str = "What is the address of your brain?";

pub const BRING_IT: &str = "Bring it here";

pub const WHAT_PASSWORD: &str = "What is the password of your brain?";

pub const IS_OPEN: &str = "Your brain is open";

pub const WHAT_NAME: &str = "What name goes on your changes?";

pub const WHERE: &str = "Where should your brain be kept?";

pub const THERE_ALREADY: &str = "There is a folder here already, with files in it. Pinax leaves it as it is.";

pub const WHAT_OPENS: &str = "What should open your brain?";

pub const CHOOSE: &str = "Choose the password of your brain";

pub const SAVE_A_COPY: &str = "Save a copy of your key";

pub const CLAUDE: &str = ".claude/skills/pinax";

pub const ANTIGRAVITY: &str = ".gemini/config/plugins/pinax";

pub const CONNECTS: &str = "Connect it to this computer";

pub const READY: &str = "Your brain is ready";

pub const HERE_ALONE: &str = "Your pages are on this computer alone.";

pub const TAKEN_WHILE_OPEN: &str =
    "If this computer is taken while your brain is open, only an encrypted disk protects your pages.";

pub const WORDS_AT: &str = "/api/start/words";

const WORDS_SHOWN: &str = "[...document.querySelectorAll('[aria-label=\"Six words\"] li')].map((at) => at.textContent)";

const STICKS: &str = "/media";

impl Sandbox {
    #[track_caller]
    pub fn with_nothing_yet() -> Sandbox {
        let s = Sandbox::new().at(NOW);
        let template = s.root().join("template");
        fs::create_dir(&template).set_up("a folder for what each new repository begins with");
        fs::write(template.join("config"), "[pinax]\n\tfixedClockCommits = true\n").set_up("its settings");
        s.git_in(s.root(), &["config", "--global", "init.templateDir", &template.to_string_lossy()]).set_up();
        s.warm("off");
        s
    }

    #[track_caller]
    pub fn holds_nowhere(&self, secret: &str) {
        let holds = |bytes: &[u8]| bytes.windows(secret.len()).any(|part| part == secret.as_bytes());
        for entry in WalkDir::new(self.real()) {
            let entry = entry.set_up("the sandbox's files");
            if entry.file_type().is_file() {
                let held = fs::read(entry.path()).set_up("a file of the sandbox");
                assert!(!holds(&held), "{} holds it", entry.path().display());
            }
        }
        let history = self.git(&["log", "-p", "--all", "--format=%B%an%ae"]).set_up().stdout;
        assert!(!holds(history.as_bytes()), "the store's history holds it");
    }
}

const LETS_IN: &str = r#"#!/bin/sh
cd "$(dirname "$0")" || exit 1
if [ -e shut ]; then
    echo 'robin@example.org: Permission denied (publickey).' >&2
    exit 255
fi
echo "$GIT_TERMINAL_PROMPT $*" >told
if [ -p held ]; then
    exec 3>asked
    echo asked >&3
    cat held
    exec 3>&-
fi
for asked; do :; done
cd .. && exec sh -c "$asked"
"#;

pub struct Online {
    folder: PathBuf,
}

pub struct Fetching(BufReader<fs::File>);

impl Fetching {
    #[track_caller]
    pub fn has_ended(mut self) {
        self.0.read_to_end(&mut Vec::new()).set_up("the pipe the fetch holds open while it runs");
    }
}

impl Online {
    pub const ADDRESS: &str = "robin@example.org:origin";

    #[track_caller]
    pub fn of(s: &Sandbox) -> Online {
        let folder = s.root().join("online");
        fs::create_dir(&folder).set_up("what stands in for the place online");
        let ssh = folder.join("ssh");
        fs::write(&ssh, LETS_IN).set_up("what stands in for ssh");
        fs::set_permissions(&ssh, fs::Permissions::from_mode(0o755)).set_up("a program");
        Online { folder }
    }

    pub fn reached_by(&self) -> (&'static str, String) {
        let path = std::env::var_os("PATH").set_up("PATH");
        let folders = [self.folder.clone()].into_iter().chain(std::env::split_paths(&path));
        ("PATH", std::env::join_paths(folders).set_up("PATH joins").to_string_lossy().into_owned())
    }

    #[track_caller]
    pub fn lets_nobody_in(&self) {
        fs::write(self.folder.join("shut"), "").set_up("a place that lets nobody in");
    }

    #[track_caller]
    pub fn lets_in(&self) {
        fs::remove_file(self.folder.join("shut")).set_up("a place that lets who asks in");
    }

    #[track_caller]
    pub fn is_slow(&self) {
        let pipes = ["asked", "held"].map(|name| self.folder.join(name));
        let made = Command::new(on_path("mkfifo")).args(pipes).status().set_up("mkfifo runs");
        assert!(made.success(), "{SETUP}the pipes that hold the answer");
    }

    #[track_caller]
    pub fn is_asked(&self) -> Fetching {
        let mut asked = BufReader::new(fs::File::open(self.folder.join("asked")).set_up("the place online is asked"));
        asked.read_line(&mut String::new()).set_up("what it is asked");
        Fetching(asked)
    }

    #[track_caller]
    pub fn is_asked_with_no_question_to_a_person(&self) {
        let told = fs::read_to_string(self.folder.join("told")).set_up("how the place online was asked");
        assert!(told.starts_with("0 "), "git asks nobody a name or a password: {told}");
        assert!(told.contains("-oBatchMode=yes"), "ssh asks nobody a question: {told}");
    }

    #[track_caller]
    pub fn answers_at_last(&self) {
        drop(self.is_asked());
        fs::write(self.folder.join("held"), "").set_up("the answer let go");
    }
}

#[track_caller]
pub fn asks_for_an_address(client: &mut Client, place: &str) {
    client.offers("heading", WELCOME);
    client.choose("button", OPEN_ONE);
    client.offers("heading", WHAT_ADDRESS);
    client.has_value(&field("Keep it in"), place);
}

pub struct Stick {
    folder: tempfile::TempDir,
}

impl Stick {
    #[track_caller]
    pub fn put_in() -> Stick {
        let folder = tempfile::tempdir_in(STICKS).set_up("a folder for a stick (scripts/dev's sandbox has one)");
        fs::create_dir(folder.path().join("BLUE STICK")).set_up("a stick");
        Stick { folder }
    }

    pub fn at(&self) -> PathBuf {
        self.folder.path().join("BLUE STICK")
    }
}

#[track_caller]
pub fn six_words(client: &mut Client) -> String {
    let shown = client.waits_for(script(WORDS_SHOWN).called("the words"), "six words", |shown: &Value| {
        shown.as_array().is_some_and(|words| words.len() == 6 && words.iter().all(|word| word != ""))
    });
    let words: Vec<&str> = shown.as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    words.join(" ")
}

#[track_caller]
pub fn goes_on_to(client: &mut Client, title: &str) {
    client.choose("button", "Go on");
    client.offers("heading", title);
}

#[track_caller]
pub fn is_told_where_it_is_and_what_protects_it(client: &mut Client, place: &str) {
    client.offers("heading", READY);
    client.shows(place);
    client.shows(HERE_ALONE);
    leads_to(client, "Use Pinax on a second machine", "guides/use-a-second-machine");
    client.shows(TAKEN_WHILE_OPEN);
}

pub fn manifest(s: &Sandbox, folder: &str) -> PathBuf {
    s.home().join(folder).join(if folder == CLAUDE { ".claude-plugin/plugin.json" } else { "plugin.json" })
}

#[track_caller]
pub fn is_marked_by(file: &Path, who: &str) {
    let written = fs::read_to_string(file).set_up("what setup wrote");
    let marked = written.replace("pinax setup", who);
    assert_ne!(marked, written, "the mark of who wrote it is in {}", file.display());
    fs::write(file, marked).set_up("the mark of another");
}

#[track_caller]
pub fn ends_with(client: &mut Client, screen: &str, connected: &str, says: &str) {
    client.offers("heading", screen);
    if screen == READY {
        in_order(client, &["What opens it", "Connected", connected, says, HERE_ALONE, TAKEN_WHILE_OPEN]);
    } else {
        in_order(client, &[screen, "Connected", connected, says, TAKEN_WHILE_OPEN]);
    }
}

pub const LATER: &str = "To do it later, press the gear at the top right of any page";

#[track_caller]
pub fn connects_nothing(client: &mut Client, then: &str) {
    client.offers("heading", CONNECTS);
    client.choose("button", "Not now");
    ends_with(client, then, "Nothing yet", LATER);
}

#[track_caller]
pub fn reaches_what_opens_it(client: &mut Client, store: &Path) {
    client.offers("heading", WELCOME);
    client.choose("button", MAKE_ONE);
    client.offers("heading", WHERE);
    client.has_value(&field("Folder"), &store.to_string_lossy());
    goes_on_to(client, WHAT_OPENS);
}

#[track_caller]
pub fn leads_to(client: &mut Client, link: &str, guide: &str) {
    let leads = format!(
        "[...document.querySelectorAll('main a')].filter((at) => at.textContent.trim() === {}).map((at) => at.href)",
        json!(link)
    );
    client.has(leads.as_str(), json!([format!("{SITE}{BASE}{guide}/")]));
    assert!(pages().iter().any(|page| page.split('.').next() == Some(guide)), "the site has no {guide}");
}

#[track_caller]
pub fn is_kept_from_every_answer(client: &mut Client, secret: &str) {
    is_answered(client, secret, 0);
}

#[track_caller]
pub fn is_kept_from_every_other_answer(client: &mut Client, words: &str) {
    is_answered(client, words, 1);
}

#[track_caller]
fn is_answered(client: &mut Client, secret: &str, times: usize) {
    let first = secret.split(' ').next().set_up("a word");
    let in_an_address = secret.replace(' ', "%20");
    let mut was_answered = 0;
    for heard in client.traffic() {
        for form in [secret, &in_an_address, &secret.replace(' ', "+")] {
            assert!(!heard.url.contains(form), "an address holds {first}…: {}", heard.url);
        }
        if heard.body.contains(secret) {
            assert!(heard.url.ends_with(WORDS_AT), "{} answers with {first}…", heard.url);
            was_answered += 1;
        }
    }
    assert_eq!(was_answered, times, "how often {first}… was answered");
    client.has(
        script("JSON.stringify([{ ...localStorage }, location.href])").map({
            let secret = secret.to_owned();
            move |kept| kept.to_string().contains(&secret)
        }),
        false,
    );
}

const WANTS_A_NAME: &str = "HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Basic realm=\"store\"\r\nContent-Length: \
                            0\r\nConnection: close\r\n\r\n";

#[track_caller]
pub fn a_place_that_wants_a_name() -> String {
    let listens = TcpListener::bind(("127.0.0.1", 0)).set_up("a place online");
    let address = listens.local_addr().set_up("its address");
    std::thread::spawn(move || {
        for asked in listens.incoming().map_while(Result::ok) {
            let lines = BufReader::new(&asked).lines().map_while(Result::ok);
            let _ = lines.take_while(|line| !line.is_empty()).count();
            let _ = (&asked).write_all(WANTS_A_NAME.as_bytes());
        }
    });
    format!("http://{address}/store.git")
}
