use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::changing::{FOCUSED, UNDO, answers, committed, tab_to};
use crate::inbox::{FLEET, LOG, ROUTE, SAIL};
use crate::waiting::{Part, focus_where, script};
use crate::workload::page;
use crate::{Asking, Client, Sandbox, Serving, TASKS_BRANCH, series_page};
use serde_json::{Value, json};

pub const NOW: &str = "2026-01-05T09:00:00Z";

pub const TODAY: &str = "Monday 5 January";

pub const MAST: &str = "projects/mast.md";

pub const JIB: &str = "projects/jib.md";

pub const OAR: &str = "projects/oar.md";

pub const KEEL: &str = "projects/keel.md";

pub const RAISE: &str = "projects/raise.md";

pub const SHELF: &str = "goals/shelf.md";

pub const SEA: &str = "areas/sea.md";

pub const TIDES: &str = "resources/tides.md";

pub const LOCK: &str = ".git/index.lock";

const BODY: &str = "\n## Current state\n\nDrawn by hand.\n";

pub const CHANGE: &str = "/api/change";

pub const TASK: &str = "/api/task";

pub const UNDOES: &str = "/api/undo";

pub const SAVING: &str = "Saving…";

pub const STEP: &str = "Ask the harbour";

pub const STEP_DONE: &str = "Step done";

pub const COMES_NEXT: &str = "What comes next?";

pub const FINISH: &str = "That was all of it: finish";

pub fn unsaved(kind: &str, title: &str, status: &str, fields: &[(&str, &str)]) -> String {
    page(title, kind, status, "2025-12-01", fields) + BODY
}

pub fn work(title: &str, fields: &[(&str, &str)]) -> String {
    unsaved("project", title, "active", fields)
}

pub fn stepping(title: &str, fields: &[(&str, &str)]) -> String {
    with_a_step(&work(title, fields))
}

pub fn with_a_step(text: &str) -> String {
    text.replacen("\nowner:", &format!("\nnext: {STEP}\nowner:"), 1)
}

pub fn in_focus(text: &str) -> String {
    text.replacen("\nowner:", "\nattention: focus\nowner:", 1)
}

pub fn that_links(text: String, to: &[&str]) -> String {
    text + &to.iter().map(|to| format!("\nThen [[{to}]].\n")).collect::<String>()
}

pub fn store_of(pages: &[(&str, String)]) -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    kept(&s, pages);
    s
}

pub fn kept(s: &Sandbox, pages: &[(&str, String)]) {
    s.git(&["rm", "-q", "--ignore-unmatch", "--", "projects/p.md"]).ok();
    s.write(LOG, "# Log\n\nAppend-only activity log. Newest first.\n\n- Store created by `pinax init`.\n");
    for (path, text) in pages {
        s.write(path, text);
    }
    s.commit_all_past_the_gate("store: the pages");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "the pages are saved");
}

pub const DUE: (&str, &str) = ("due", "2026-01-15");

fn build_the_work(s: &Sandbox) {
    s.hooked_store();
    let telling = |text: String, lines: &str| text.replace("\n## Current", &format!("\n{lines}\n\n## Current"));
    let kept_with = |kind: &str, title: &str| with_a_step(&unsaved(kind, title, "active", &[DUE]));
    let judged = |tag: &str| stepping("Judged", &[DUE, ("tags", tag)]);
    let route = telling(stepping("Route planner", &[DUE]), "**Next:** Ask the harbour\n\n**Next:** Ask the port");
    kept(
        s,
        &[
            (ROUTE, route),
            (MAST, telling(unsaved("project", "The mast", "planned", &[]), "**Next:**")),
            (JIB, in_focus(&unsaved("project", "The jib", "blocked", &[]))),
            (OAR, stepping("The oar", &[("updated", "2026-01-05")])),
            (KEEL, unsaved("project", "The keel", "done", &[("finished", "2025-12-03")])),
            ("projects/idea.md", unsaved("project", "The idea", "idea", &[])),
            (FLEET, kept_with("initiative", "The fleet")),
            (SAIL, kept_with("goal", "Sail far")),
            (SHELF, unsaved("goal", "Sail near", "archived", &[])),
            (RAISE, stepping("Raise for Pat", &[DUE, ("parent", "[[n-abc123]]")])),
            (SEA, kept_with("area", "The sea")),
            (TIDES, kept_with("resource", "The tides")),
            ("raw/notes.md", stepping("Route planner", &[DUE])),
            (JUDGED[0], judged("[perf-review]")),
            (JUDGED[1], judged("[evidence]")),
            ("resources/pat.md", unsaved("resource", "Pat", "active", &[("tags", "[person]")])),
            ("resources/n-abc123.md", series_page("Pat and me", &["pat"], "")),
        ],
    );
}

pub fn the_work() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.built_once("change-work", build_the_work);
    s
}

pub fn head(s: &Sandbox) -> String {
    s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned()
}

pub fn puts_back(s: &Sandbox, start: &str) {
    s.git(&["reset", "-q", "--hard", start]).ok();
    s.git(&["clean", "-qfd"]).ok();
}

pub fn puts(s: &Sandbox, path: &str, was: &str, now: &str) {
    let text = s.read(path);
    assert!(text.contains(was), "{was:?} in {text}");
    s.write(path, &text.replace(was, now));
}

pub fn saved(s: &Sandbox, path: &str) -> String {
    committed(s, &format!("HEAD:{path}"))
}

pub fn entries(log: &str) -> Vec<&str> {
    log.lines().filter(|line| line.starts_with("- 20")).collect()
}

pub fn asked(path: &str, change: &Value) -> Value {
    json!({"path": path, "change": change})
}

pub fn standing(was: &str, to: &str) -> Value {
    json!({"standing": {"was": was, "to": to}})
}

pub fn focus(to: bool) -> Value {
    json!({"focus": {"was": !to, "to": to}})
}

pub fn due(was: Option<&str>, to: Option<&str>) -> Value {
    json!({"due": {"was": was, "to": to}})
}

pub fn stepped(was: Option<&str>, to: Option<&str>) -> Value {
    json!({"step": {"was": was, "to": to}})
}

pub fn finish(step: Option<&str>) -> Value {
    json!({"finish": {"was": "active", "step": step}})
}

pub fn aside() -> Value {
    json!({"aside": {"was": "active"}})
}

pub fn reopen(was: &str, to: &str) -> Value {
    json!({"reopen": {"was": was, "to": to}})
}

#[track_caller]
pub fn is_undone(app: &mut Asking, undo: &str, what: &str) -> String {
    let answer = app.post(UNDOES, &json!({ "undo": undo }));
    let said = answer["made"]["said"].as_str().unwrap_or_else(|| panic!("{what}: it was not undone: {answer}"));
    assert!(said.starts_with("Undone"), "{what}: {said}");
    said.to_owned()
}

#[track_caller]
pub fn is_stopped(app: &mut Asking, at: &str, asked: &Value, says: &[&str], what: &str) {
    let answer = app.post(at, asked);
    let said = answer["stopped"]["said"].as_str().unwrap_or_else(|| panic!("{what}: {asked} was made: {answer}"));
    for says in says {
        assert!(said.contains(says), "{what}: {asked}: expected {says:?} in {said:?}");
    }
    assert_eq!(answer["stopped"]["undo"], Value::Null, "{what}: {asked}: nothing to undo");
}

pub const HARBOUR: &str = "**Next:** Ask the harbour";

pub fn a_step() -> Value {
    stepped(Some(STEP), Some("Send the chart"))
}

pub fn moved() -> Value {
    due(Some(DUE.1), Some("2026-01-29"))
}

pub const JUDGED: [&str; 2] = ["projects/judged.md", "projects/evidence.md"];

pub fn is_a_program(at: &std::path::Path, does: &str) {
    fs::write(at, format!("#!/bin/sh\n{does}\n")).expect("a program");
    fs::set_permissions(at, fs::Permissions::from_mode(0o755)).expect("executable");
}

pub fn encrypts_nothing(s: &Sandbox) {
    let fake = s.root().join("fake-git-crypt");
    is_a_program(&fake, "exec cat");
    s.git(&["config", "filter.git-crypt.clean", &format!("\"{}\" clean", fake.display())]).ok();
}

pub const PAT: &str = "resources/pat-doe.md";

const PROMISES: &str = "[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 5\n\
                        [day]\npick_max = 2\nfocus_reserve = 0\n";

pub const MINE: [&str; 2] = ["they-wait", "pat-doe"];

pub const ROTA: &str = "Send the rota";

fn build_the_promises(s: &Sandbox) {
    s.hooked_store();
    let pat = unsaved("resource", "Pat Doe", "active", &[("tags", "[person]")]);
    kept(s, &[("pinax.toml", PROMISES.to_owned()), (PAT, pat)]);
}

pub fn promising(pages: &[(&str, String)]) -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.built_once("change-promises", build_the_promises);
    if !pages.is_empty() {
        for (path, text) in pages {
            s.write(path, text);
        }
        s.commit_all_past_the_gate("store: more pages");
    }
    s
}

pub fn finishes(s: &Sandbox, uuid: &str) {
    s.pinax(&["task", "done", uuid]).ok();
}

pub fn task_history(s: &Sandbox) -> String {
    s.git(&["log", "--format=%H %s", TASKS_BRANCH, "--"]).ok().stdout
}

#[track_caller]
pub fn is_clean(client: &mut Client, what: &str, (scheme, width): (&str, u32)) {
    assert_eq!(client.violations(), json!([]), "{what}, in {scheme} at {width}");
    let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
    client.has(script(overflow).called(format!("{what}, in {scheme} at {width}")), 0);
}

#[track_caller]
pub fn starts(client: &mut Client, web: &Serving<'_>, (scheme, width): (&str, u32)) {
    client.open_as(web.address(), scheme, (width, 900));
    client.shows(TODAY);
}

#[track_caller]
pub fn to(client: &mut Client, path: &str, title: &str) {
    client.until(&format!(
        "(() => {{
            const at = [...document.querySelectorAll('a')].find((at) => at.checkVisibility() && at.pathname === {path:?});
            at?.click();
            return !!at;
        }})()"
    ));
    client.until(&format!("location.pathname === {path:?}"));
    client.offers("heading", title);
}

#[track_caller]
pub fn to_page(client: &mut Client, path: &str, title: &str) {
    to(client, &format!("/{path}"), title);
}

#[track_caller]
pub fn pick(client: &mut Client, item: &str) {
    client.until(&format!(
        "[...document.querySelectorAll('[role=menu] [role^=menuitem]')].filter((at) => at.textContent.trim() === {item:?})
            .map((at) => at.click()).length === 1"
    ));
}

#[track_caller]
pub fn status(client: &mut Client, from: &str, to: &str) {
    client.choose("button", from);
    pick(client, to);
}

#[track_caller]
pub fn a_date_is_asked_for(client: &mut Client) {
    client.until("document.querySelector('[role=dialog] input[type=date]') !== null");
}

#[track_caller]
pub fn undone(client: &mut Client) {
    client.choose("button", UNDO);
    answers(client, "Undone");
}

pub const PLACE: &str = "((words) => [...document.querySelectorAll('body *')]
    .findLast((at) => at.textContent?.includes(words) && at.checkVisibility()).getBoundingClientRect())";

pub const FOOT: &str = "((words) => {
    const at = [...document.querySelectorAll('body *')].findLast((at) => at.textContent.includes(words) && at.checkVisibility());
    const { top, bottom } = at.getBoundingClientRect();
    return bottom <= innerHeight && top > innerHeight * 0.75;
})";

#[track_caller]
pub fn moved_two_weeks(client: &mut Client) {
    client.choose("button", "Due 15 January");
    a_date_is_asked_for(client);
    client.click("Two weeks later");
}

pub const SHOWS_ALL: &str = "document.querySelectorAll('main section').forEach((at) => {
    if (!at.textContent.startsWith('Late'))
        [...at.querySelectorAll('button')].filter((one) => one.textContent.startsWith('Show')).forEach((one) => one.click());
})";

pub const STEP_FIELD: &str = "document.activeElement?.matches('[role=dialog] input:not([type=date])')";

#[track_caller]
pub fn step_dialog(client: &mut Client, opens: &str) {
    client.choose("button", opens);
    client.until(STEP_FIELD);
}

pub fn on_what_says(text: &str) -> Part {
    focus_where(&format!("{FOCUSED} === {text:?}"))
}

#[track_caller]
pub fn goes_to_and_enters(client: &mut Client, text: &str) {
    tab_to(client, &format!("{FOCUSED} === {text:?}"));
    client.press_on(&on_what_says(text), "Enter");
}

#[track_caller]
pub fn settle(client: &mut Client, how: &str, text: &str) {
    client.choose("button", &format!("{how}: {text}"));
}

#[track_caller]
pub fn settled(client: &mut Client, how: &str, text: &str) {
    settle(client, how, text);
    answers(client, &format!("{how}: {text}"));
}

#[track_caller]
pub fn left(client: &mut Client, text: &str) {
    client.until(&format!("!document.querySelector('main').textContent.includes({text:?})"));
}

pub const QUOTED: &str = "Send \"the chart\": 2 copies #1";

pub const NOTES: &str = "Write the notes";

pub const NAMES: &str = "Two names";

pub fn takes_out_the_task(s: &Sandbox, file: &str) {
    let folder = s.tasks_folder();
    s.git_in(&folder, &["rm", "-q", file]).ok();
    s.git_in(&folder, &["-c", "core.hooksPath=/dev/null", "commit", "-qm", "tasks: 1 file"]).ok();
}

pub const NOT_SAVED: &str = "Your tasks could not be saved.";

pub fn signs_with_nothing(s: &Sandbox, signs: bool) {
    s.git(&["config", "commit.gpgsign", if signs { "true" } else { "false" }]).ok();
    s.git(&["config", "gpg.program", "/nonexistent/gpg"]).ok();
}

pub const SOON: &str = "a session is about to save this page";
