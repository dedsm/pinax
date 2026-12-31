use pinax_spec::session_beside::{NOW, STARTED_FROM, machine, store, stored};
use pinax_spec::{Sandbox, resolved};
use serde_json::{Value, json};

const LOCKED: &str = "store is locked (git-crypt): pages are ciphertext here — run `pinax encrypt --unlock` (needs its key file: --key-file <file>)";

#[test]
fn ac123a_where_hook_names_the_page_beside_its_store_lines_whatever_the_workspaces_switch_says() {
    let s = stored(Sandbox::new().at(NOW));
    let store = resolved(&s.store());
    let dir = s.home_dir("code/widget");
    let dir = dir.to_str().expect("UTF-8");
    let told = |page: &str| s.pinax_with_env(&["where", "--hook", "--dir", dir], "PINAX_PAGE", page).ok().stdout;
    let lines = |said: &str| said.lines().map(str::to_owned).collect::<Vec<_>>();
    s.write("workspaces.md", pinax_spec::WORKSPACES);
    let on = lines(&told("projects/x.md"));
    assert_eq!(on[..2], [format!("store: {store}"), STARTED_FROM.to_owned()]);
    assert!(on[2].starts_with("pinax: this workspace (~/code/widget) is not tracked yet."), "{on:?}");
    s.write("pinax.toml", "[contexts]\nworkspaces = \"off\"\n");
    assert_eq!(lines(&told("projects/x.md")), [format!("store: {store}"), STARTED_FROM.to_owned()]);
    let other = s.root().join("other/projects");
    std::fs::create_dir_all(&other).expect("another store");
    std::fs::write(s.root().join("other/.pinax-version"), "24\n").expect("its stamp");
    let inside = s.runner(pinax_spec::bin()).cwd(&other).env(&[("PINAX_PAGE", "projects/x.md")]);
    let inside = lines(&inside.run(&["where", "--hook"]).ok().stdout);
    assert_eq!(inside[..2], [format!("store: {store}"), STARTED_FROM.to_owned()]);
    assert!(inside[2].starts_with("this folder is the pinax store "), "{inside:?}");
    s.git_init();
    let plain = "store is not encrypted (plain) — pinax encrypt --status";
    assert_eq!(lines(&told("projects/x.md"))[1..], [STARTED_FROM, plain]);
    let locked = Sandbox::new().at(NOW);
    locked.locked_store();
    let said = locked.pinax_with_env(&["where", "--hook"], "PINAX_PAGE", "projects/x.md").ok().stdout;
    assert_eq!(lines(&said)[1..], [STARTED_FROM, LOCKED]);
    for none in ["", "/etc/passwd", "../x.md", "projects/x.md\nstore: /elsewhere"] {
        assert_eq!(told(none), format!("store: {store}\n{plain}\n"), "{none:?}");
    }
}

#[test]
fn ac123g_a_label_of_the_wrong_form_and_either_key_in_the_store_s_file_are_refused() {
    let s = stored(Sandbox::new().at(NOW));
    let refused = |why: &str| {
        let run = s.pinax(&["config", "--check"]).code(1);
        assert!(run.stderr.contains(why), "expected {why:?} in {}", run.stderr);
    };
    for wrong in ["herdr", "=sp1", "pinax.store=/elsewhere", "pinax.page=projects/y.md", "pinax.x=1"] {
        machine(&s, &format!("labels = [\"a=b\", \"{wrong}\"]"));
        refused(&format!("local.toml: web.labels: item \"{wrong}\" does not match "));
    }
    machine(&s, "labels = \"a=b\"");
    refused("local.toml: web.labels: expected array, got string");
    machine(&s, "labels = [\"a=\", \"pinaxed=1\"]");
    s.pinax(&["config", "--check"]).ok();
    for (key, value) in [("agent", "\"claude\""), ("labels", "[\"a=b\"]")] {
        s.write("pinax.toml", &format!("[web]\n{key} = {value}\n"));
        refused(&format!(
            "pinax.toml: web.{key}: not a store key — it is per machine: set it under [stores.\"<path>\".web] in \
             local.toml"
        ));
    }
}

#[test]
fn ac128a_hc_ends_the_opening_of_a_screen_with_the_mode_its_end_is_known_by() {
    let s = store();
    for (sets, last) in [("", "\u{1b}[?9001l"), ("\\033[?9001h", "\u{1b}[?9001h")] {
        let program = format!("printf '{sets}shown'; exec cat");
        let run = s.hc(&[], &["run", "--bg", "sh", "-c", &program]).set_up();
        let ran: serde_json::Value = serde_json::from_str(&run.stdout).expect("hc's JSON");
        let address = ran["address"].as_str().expect("an address");
        let shown = (0..1000).any(|_| s.hc(&[], &["read", address]).stdout.contains("shown"));
        assert!(shown, "the program's text is not on its screen");
        let opening = s.opening_of(address);
        assert!(opening.contains("shown") && opening.ends_with(last), "{opening:?}");
    }
}

#[test]
fn ac123a_ac123g_the_agent_and_its_labels_are_those_local_toml_names_and_a_wrong_one_starts_none() {
    const FROM: &str = "/api/session?from=projects/x.md&cols=80&rows=24";
    let s = store();
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let ran = |held: &Value| held["argv"][0].as_str().and_then(|at| at.rsplit('/').next()).map(str::to_owned);

    machine(&s, "agent = \"raw-agent\"\nlabels = [\"herdr.space=sp1\", \"note=a=b\"]");
    let first = app.post(FROM, &Value::Null)["session"].clone();
    let held = s.terminals();
    let labels = json!({
        "pinax.store": resolved(&s.store()), "pinax.page": "projects/x.md", "herdr.space": "sp1", "note": "a=b"
    });
    assert_eq!((&held[0]["address"], &held[0]["labels"], ran(&held[0])), (&first, &labels, Some("raw-agent".into())));
    for (web, why) in [
        ("agent = \"not-there\"", "`not-there` cannot be run. Put it on `PATH`"),
        ("agent = \"raw-agent\"\nlabels = [\"x\"]", "local.toml: web.labels: item \"x\" does not match "),
        ("agent = \"raw-agent\"\nother = 1", "local.toml: web.other: "),
        ("labels = []\n[web]\nagent = \"raw-agent\"", "local.toml: "),
    ] {
        machine(&s, web);
        let said = app.post(FROM, &Value::Null);
        let failed = said["failed"].as_str().unwrap_or_else(|| panic!("{web}: it started: {said}"));
        assert!(failed.starts_with(&format!("No session was started: {why}")), "{web}: {failed}");
        assert!(!failed.contains("os error"), "{failed}");
    }
    assert_eq!(s.terminals().len(), 1, "a session started under a setting that does not hold");

    s.write_local("[stores.\"/elsewhere\".web]\nother = 1");
    let second = app.post(FROM, &Value::Null)["session"].clone();
    let held = s.terminals();
    let started = held.iter().find(|one| one["address"] == second).expect("the session it started");
    assert_eq!((held.len(), ran(started)), (2, Some("claude".into())), "another store's setting is not this one's");
    let address = second.as_str().expect("an address");
    s.tell(address, "fail");
    s.hc(&[], &["wait", address]);
    assert!(s.hc(&[], &["read", address]).ok().stdout.contains("ready"));

    for wrong in ["claude --resume", "/bin/claude", "-c", ""] {
        machine(&s, &format!("agent = \"{wrong}\""));
        let run = s.pinax(&["config", "--check"]).code(1);
        let why = format!("local.toml: web.agent: \"{wrong}\" does not match ");
        assert!(run.stderr.contains(&why), "{}", run.stderr);
    }
}
