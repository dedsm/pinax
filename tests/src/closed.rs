use std::fs;

use crate::starting::Runs;
use crate::workload::project;
use crate::{Sandbox, SetUp};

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
