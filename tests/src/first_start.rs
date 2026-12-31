use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use walkdir::WalkDir;

use crate::site::{BASE, SITE, pages};
use crate::waiting::{field, script};
use crate::{Client, Sandbox, SetUp};

pub const NOW: &str = "2026-12-09T09:00:00Z";

pub const TODAY: &str = "Wednesday 9 December";

pub const WELCOME: &str = "Welcome to Pinax";

pub const NONE_YET: &str = "There is none here yet.";

pub const MAKE_ONE: &str = "Make a new brain";

pub const WHAT_NAME: &str = "What name goes on your changes?";

pub const WHERE: &str = "Where should your brain be kept?";

pub const THERE_ALREADY: &str = "There is a folder here already, with files in it. Pinax leaves it as it is.";

pub const WHAT_OPENS: &str = "What should open your brain?";

pub const CHOOSE: &str = "Choose the password of your brain";

pub const SAVE_A_COPY: &str = "Save a copy of your key";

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
