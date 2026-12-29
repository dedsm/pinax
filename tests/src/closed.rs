use std::fs;

use crate::starting::Runs;
use crate::workload::project;
use crate::{Heard, Sandbox, SetUp};

pub const SECRET: &str = "Move the archive to Lisbon";

pub const PAGE: &str = "projects/archive-move.md";

fn sandbox() -> Sandbox {
    Sandbox::new().at("2026-12-09T09:00:00Z")
}

pub fn page(fields: &[(&str, &str)]) -> String {
    project(SECRET, &[&[("due", "2026-12-05")], fields].concat())
}

fn build_an_origin(s: &Sandbox) {
    let origin = s.root().join("origin");
    s.crypt_store_at(&origin);
    fs::write(origin.join(PAGE), page(&[])).set_up("a page written");
    s.commit_all_at(&origin, "projects: 1 file");
}

fn build_locked(s: &Sandbox) {
    build_an_origin(s);
    cloned(s);
}

fn build_unlocked(s: &Sandbox) {
    build_locked(s);
    s.pinax(&["encrypt", "--unlock", "--key-file", &key(s)]).set_up();
}

fn key(s: &Sandbox) -> String {
    s.origin_key().to_str().set_up("UTF-8").to_owned()
}

#[track_caller]
pub fn cloned(s: &Sandbox) {
    let (from, to) = (s.root().join("origin"), s.store());
    let (from, to) = (from.to_str().set_up("UTF-8"), to.to_str().set_up("UTF-8"));
    s.git_in(s.root(), &["clone", "-q", from, to]).set_up();
    s.install_hooks();
}

pub fn an_origin_with_a_page() -> (Sandbox, String) {
    let s = sandbox();
    s.starting("origin with a page", Runs::Git, build_an_origin);
    let key = key(&s);
    (s, key)
}

pub fn locked_with_a_page() -> (Sandbox, String) {
    let s = sandbox();
    s.built_once("locked with a page", build_locked);
    let key = key(&s);
    (s, key)
}

pub fn unlocked_with_a_page() -> Sandbox {
    let s = sandbox();
    s.built_once("unlocked with a page", build_unlocked);
    s
}

pub const NOW: &str = "2026-12-09T09:00:00Z";

pub const LOCKED: &str = "Your store is locked";

pub const UNLOCK: &str = "Run pinax encrypt --unlock in a terminal.";

pub const BY_ITSELF: &str = "This page opens by itself once it is unlocked.";

pub fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.write(PAGE, &page(&[]));
    s
}

#[track_caller]
pub fn keeps_to_its_origin(answer: &Heard) {
    let policy = answer.header("content-security-policy");
    let policy = policy.unwrap_or_else(|| panic!("no policy on {} {}", answer.method, answer.url));
    let directives: Vec<Vec<&str>> =
        policy.split(';').map(|d| d.split_whitespace().collect()).filter(|d: &Vec<&str>| !d.is_empty()).collect();
    for name in ["default-src", "base-uri", "form-action", "frame-ancestors"] {
        assert!(directives.iter().any(|d| d[0] == name), "no {name} in {policy}");
    }
    for directive in &directives {
        for source in &directive[1..] {
            let embedded = *source == "data:" && ["img-src", "font-src"].contains(&directive[0]);
            assert!(["'none'", "'self'"].contains(source) || embedded, "{source} in {policy}");
        }
    }
}

pub fn installs(s: &Sandbox, key: &str) {
    let installed = s.installed_key(&s.store());
    std::fs::create_dir_all(installed.parent().expect("a parent")).expect("the key's directory");
    std::fs::copy(key, &installed).expect("the key installed");
}

pub fn decrypts(s: &Sandbox, files: &[&str]) {
    for rel in files {
        let plain = std::fs::read_to_string(s.root().join("origin").join(rel)).expect("the origin's text");
        s.write(rel, &plain);
    }
}

pub fn changes(s: &Sandbox, next: &str) {
    s.write(PAGE, &page(&[("next", next)]));
}
