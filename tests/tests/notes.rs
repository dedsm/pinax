use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::PermissionsExt;

use pinax_spec::noted::{every_note, numbers};
use pinax_spec::release::Release;
use pinax_spec::site::{proposals, yaml_read};
use pinax_spec::store::VERSION;
use pinax_spec::{Run, Sandbox, checkout};
use serde_json::{Value, json};

const SETTINGS: [&str; 2] = [".github/towncrier.toml", ".claude/skills/pinax/loop/config.json"];

const SOUND: [(&str, &str); 13] = [
    ("ST1.new.md", "Pinax counts sheep.\nTry it: `pinax day`.\n"),
    ("ST2.new.md", "Pinax counts goats.\nGet it: set `limits.focus.max = 3`, or press `Ctrl+K`.\n"),
    (
        "ST3.changed.md",
        "Pinax counts cows.\nGet it with Nix: rebuild, then `pinax sync --dry-run`.\n\
         Get it without Nix: `pinax setup --yes && pinax hooks --install`.\n",
    ),
    ("ST4.changed.md", "Pinax counts pigs."),
    (
        "ST8.changed.md",
        "Pinax counts hares.\nTry it: `pinax --store ~/notes day`, then `pinax tag <page> +hare -cow` and `--checked`.\n",
    ),
    ("ST9.new.md", "Pinax counts ducks.\nTry it: `pinax day; pinax health`, or `pinax day > day.txt`.\n"),
    ("ST10.new.md", "Pinax counts geese.\nTry it: `--help`, or `--version`.\n"),
    ("ST24.new.md", "Pinax counts swans.\nTry it: `echo \"$(pinax day; pinax health --class store)\"`.\n"),
    ("ST31.new.md", "Pinax counts crows.\nTry it: `pinax tag \"$(pinax find <words>)\" +hare`.\n"),
    ("ST35.new.md", "Pinax counts rooks.\nTry it: `pinax day 2> errors.txt`, or `pinax day > day.txt 2>&1`.\n"),
    ("ST5.fixed.md", "Pinax counts no wolf."),
    ("ST6.removed.md", "`pinax juggle` is gone."),
    ("ST7.internal.md", "Its own code counts."),
];

fn changelog_before_any_release() -> String {
    let changelog = fs::read_to_string(checkout().join("CHANGELOG.md")).expect("the changelog of the checkout");
    let releases = changelog.find("\n## ").expect("a release in the changelog");
    changelog[..releases].to_owned()
}

fn tree(notes: &[(&str, &str)]) -> Sandbox {
    let s = Sandbox::new();
    s.git_init();
    for file in SETTINGS {
        s.write(file, &fs::read_to_string(checkout().join(file)).expect("a file of the checkout"));
    }
    s.write("CHANGELOG.md", &changelog_before_any_release());
    s.commit_all("the tree");
    s.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]).set_up();
    for (name, text) in notes {
        s.write(&format!("changelog.d/{name}"), text);
    }
    if !notes.is_empty() {
        s.commit_all("the notes");
    }
    s
}

fn checked(notes: &[(&str, &str)]) -> Run {
    let s = tree(notes);
    let root = s.store();
    s.tool_in(&checkout().join("scripts/check.d/notes"), &root, &[root.to_str().expect("a UTF-8 path")])
}

#[test]
fn ac228e_ac247c_a_new_thing_with_no_word_on_how_or_with_one_that_pinax_does_not_have_is_refused_by_its_file() {
    let wrong = [
        ("ST11.new.md", "Pinax counts sheep.\n", "how to get or try it"),
        ("ST12.new.md", "Pinax counts sheep.\nTry it: `pinax juggle`.\n", "pinax juggle"),
        ("ST13.new.md", "Pinax counts sheep.\nTry it: `pinax day --juggle`.\n", "--juggle"),
        ("ST14.new.md", "Pinax counts sheep.\nGet it: set `limits.juggle.max = 3`.\n", "limits.juggle.max"),
        ("ST15.changed.md", "Pinax counts sheep.\nTry it: `pinax task juggle`.\n", "pinax task juggle"),
        ("ST16.new.md", "Pinax counts sheep.\nTry it: a day with `--juggled`.\n", "--juggled"),
        (
            "ST17.new.md",
            "Pinax counts sheep.\nGet it with Nix: rebuild.\nGet it without Nix: `pinax jug`.\n",
            "pinax jug",
        ),
        ("ST18.new.2.md", "Pinax counts sheep.\nIt counts them well.\n", "how to get or try it"),
        ("ST20.new.md", "Pinax counts sheep.\nTry it: `pinax day --install`.\n", "pinax day --install"),
        (
            "ST21.new.md",
            "Pinax counts sheep.\nGet it with Nix: `pinax cow`.\nGet it without Nix: again.\n",
            "pinax cow",
        ),
        ("ST22.new.md", "Pinax counts sheep.\nTry it: `pinax day --store ~/notes`.\n", "pinax day --store"),
        ("ST23.new.md", "Pinax counts sheep.\nTry it: `pinax day juggle`.\n", "pinax day juggle"),
        ("ST25.new.md", "Pinax counts sheep.\nTry it: `echo $(pinax juggle)`.\n", "pinax juggle"),
        ("ST26.new.md", "Pinax counts sheep.\nTry it: `echo \"now: $(pinax day --juggle)\"`.\n", "pinax day --juggle"),
        ("ST27.new.md", "Pinax counts sheep.\nTry it: `echo $(echo $(pinax day juggle))`.\n", "pinax day juggle"),
        ("ST28.new.md", "Pinax counts sheep.\nTry it: `pinax day; pinax juggle`.\n", "pinax juggle"),
        ("ST29.new.md", "Pinax counts sheep.\nTry it: `pinax day > day.txt --juggle`.\n", "pinax day --juggle"),
        ("ST32.new.md", "Pinax counts sheep.\nTry it: `pinax tag \"$(pinax juggle)\" +hare`.\n", "pinax juggle"),
        ("ST33.new.md", "Pinax counts sheep.\nTry it: `echo $(pinax day) $(pinax juggle)`.\n", "pinax juggle"),
        ("ST34.new.md", "Pinax counts sheep.\nTry it: `pinax find $(echo) --juggle`.\n", "--juggle"),
        ("ST36.new.md", "Pinax counts sheep.\nTry it: `pinax day > \"$(pinax juggle).txt\"`.\n", "pinax juggle"),
        ("ST37.new.md", "Pinax counts sheep.\nTry it: `diff <(pinax juggle) day.txt`.\n", "pinax juggle"),
        ("ST38.new.md", "Pinax counts sheep.\nTry it: `pinax done <PAGE> --juggle`.\n", "--juggle"),
        ("ST39.new.md", "Pinax counts sheep.\nTry it: `pinax done <page 2> --juggle`.\n", "--juggle"),
        ("ST40.new.md", "Pinax counts sheep.\nTry it: `(pinax juggle)`.\n", "pinax juggle"),
        ("0.1.0/ST19.new.md", "Pinax counts sheep.\nTry it: `pinax juggle`.\n", "pinax juggle"),
    ];
    let notes: Vec<(&str, &str)> = wrong.iter().map(|(name, text, _)| (*name, *text)).chain(SOUND).collect();
    let run = checked(&notes);
    let said = format!("{}{}", run.stdout, run.stderr);
    assert_ne!(run.code, 0, "{said}");
    for (name, _, why) in wrong {
        let told = said.lines().find(|line| line.contains(&format!("changelog.d/{name}: ")));
        assert!(told.is_some_and(|line| line.contains(why)), "{name} is refused for {why:?}: {said}");
    }
    for (name, _) in SOUND {
        assert!(!said.contains(&format!("changelog.d/{name}: ")), "{name} is sound: {said}");
    }
    let run = checked(&SOUND);
    assert_eq!(run.code, 0, "the sound ones alone pass: {}{}", run.stdout, run.stderr);
}

#[test]
fn ac228e_the_notes_of_this_checkout_say_how_to_get_what_is_new() {
    let of_the_checkout = every_note();
    for note in of_the_checkout.iter().filter(|note| note.is_of(&["new"])) {
        assert!(!note.ways.is_empty(), "{}: {}", note.name, note.line);
    }
}

const NEVER_PUBLISHED: [(&str, &[&str]); 2] = [
    (
        "0.6.0",
        &[
            "ST216.fixed.md",
            "ST220.changed.md",
            "ST220.new.md",
            "ST221.new.md",
            "ST222.changed.md",
            "ST222.fixed.md",
            "ST223.changed.md",
            "ST224.new.1.md",
            "ST224.new.2.md",
            "ST225.new.md",
            "ST227.new.md",
            "ST228.new.md",
            "ST234.fixed.1.md",
            "ST234.fixed.2.md",
            "ST234.fixed.3.md",
            "ST234.fixed.4.md",
            "ST239.changed.1.md",
            "ST239.changed.2.md",
        ],
    ),
    (
        "0.6.1",
        &[
            "ST216.fixed.md",
            "ST220.changed.md",
            "ST220.new.md",
            "ST221.new.md",
            "ST222.changed.md",
            "ST222.fixed.md",
            "ST223.changed.md",
            "ST224.new.1.md",
            "ST224.new.2.md",
            "ST225.new.md",
            "ST227.new.md",
            "ST228.new.md",
            "ST234.fixed.1.md",
            "ST234.fixed.2.md",
            "ST234.fixed.3.md",
            "ST234.fixed.4.md",
            "ST237.fixed.md",
            "ST239.changed.1.md",
            "ST239.changed.2.md",
        ],
    ),
];

#[test]
fn ac252a_ac252b_ac259h_what_a_version_never_published_held_is_a_later_one_s_under_the_same_names() {
    let changelog = fs::read_to_string(checkout().join("CHANGELOG.md")).expect("the changelog of the checkout");
    let every = every_note();
    for (version, held) in NEVER_PUBLISHED {
        assert!(!changelog.contains(&format!("\n## {version}")), "the changelog has no part for {version}");
        assert!(!checkout().join("changelog.d").join(version).exists(), "no folder is left of {version}");
        for name in held {
            let note = every.iter().find(|note| note.name == *name);
            let note = note.unwrap_or_else(|| panic!("{name}, which {version} held, is there under its name"));
            let release = note.release.as_deref();
            assert!(release.is_none_or(|later| numbers(later) > numbers(version)), "{name} is in {release:?}");
            let times = changelog.matches(&note.line).count();
            assert!(
                times <= usize::from(release.is_some()),
                "{name} is {times} times in the changelog, of {release:?}"
            );
        }
    }
}

const NIX: &str = "#!/bin/sh\nwhile [ \"$1\" != -c ]; do shift; done\nshift\nexec \"$@\"\n";

const GITHUB: &str = "#!/bin/sh\nexec cat > \"$RUNNER_TEMP/sent.json\"\n";

const BRANCH: &str = "release-please--branches--main";

fn sent_by_the_workflow(s: &Sandbox) -> Value {
    let (programs, temp) = (s.root().join("programs"), s.root().join("temp"));
    for folder in [&programs, &temp] {
        fs::create_dir_all(folder).expect("a folder");
    }
    for (name, text) in [("nix", NIX), ("gh", GITHUB)] {
        let program = programs.join(name);
        fs::write(&program, text).expect("a program");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("executable");
    }
    let path = format!("{}:{}", programs.display(), std::env::var("PATH").expect("PATH"));
    let said_of_it = temp.join("env").display().to_string();
    let pull_request = format!("{{\"headBranchName\": \"{BRANCH}\"}}");
    let env = [
        ("PATH", path.as_str()),
        ("RUNNER_TEMP", temp.to_str().expect("UTF-8")),
        ("GITHUB_ENV", &said_of_it),
        ("GITHUB_REPOSITORY", "somebody/pinax"),
        ("VERSION", VERSION),
        ("PULL_REQUEST", &pull_request),
    ];
    let workflow = yaml_read(".github/workflows/release-pull-request.yml");
    let steps = workflow["jobs"]["pull-request"]["steps"].as_array().expect("the steps").clone();
    let gathers = steps.iter().position(|step| step["name"] == "the notes gathered into CHANGELOG.md");
    for step in &steps[gathers.expect("the step that gathers the notes")..] {
        let runs = step["run"].as_str().expect("what it runs");
        s.runner("bash").cwd(&s.store()).env(&env).run(&["-e", "-c", runs]).ok();
    }
    serde_json::from_str(&fs::read_to_string(temp.join("sent.json")).expect("what GitHub is sent")).expect("JSON")
}

#[test]
fn ac228e_ac230a_a_release_keeps_the_notes_under_their_names_and_its_text_says_how_to_get_what_is_new() {
    let s = tree(&[&SOUND[..], &[("0.1.0/ST30.new.md", "Pinax counted hens.\nTry it: `pinax day`.\n")]].concat());
    s.write(".github/release-please-manifest.json", &format!("{{\".\": \"{VERSION}\"}}\n"));
    std::os::unix::fs::symlink(checkout().join("scripts"), s.store().join("scripts")).expect("the scripts");
    s.commit_all("the version");
    let sent = sent_by_the_workflow(&s);
    let commit = &sent["variables"]["input"];
    assert_eq!(commit["branch"], json!({"repositoryNameWithOwner": "somebody/pinax", "branchName": BRANCH}));
    assert_eq!(commit["expectedHeadOid"], s.git(&["rev-parse", "HEAD"]).ok().stdout.trim());
    let changes = &commit["fileChanges"];

    let mut files = BTreeMap::new();
    for file in changes["additions"].as_array().unwrap_or_else(|| panic!("what is written: {changes}")) {
        s.write("sent.b64", file["contents"].as_str().expect("its bytes in base64"));
        let text = s.tool_in("base64".as_ref(), &s.store(), &["-d", "sent.b64"]).ok().stdout;
        files.insert(file["path"].as_str().expect("a path").to_owned(), text);
    }
    let changelog = files.remove("CHANGELOG.md").expect("the changelog is written");
    let seen = SOUND.iter().filter(|(name, _)| !name.contains("internal"));
    let kept: BTreeMap<String, String> =
        seen.map(|(name, text)| (format!("changelog.d/{VERSION}/{name}"), (*text).to_owned())).collect();
    assert_eq!(files, kept, "each note under its name, as it was written, but what is internal");
    let gone = changes["deletions"].as_array().expect("what is taken away").iter();
    let gone: BTreeSet<&str> = gone.map(|file| file["path"].as_str().expect("a path")).collect();
    let waited: Vec<String> = SOUND.iter().map(|(name, _)| format!("changelog.d/{name}")).collect();
    assert_eq!(gone, waited.iter().map(String::as_str).collect(), "none waits for the next release");

    let part = changelog.split("\n## ").find(|part| part.starts_with(&format!("{VERSION} (")));
    let part = part.unwrap_or_else(|| panic!("a part for the release: {changelog}"));
    let release = Release::planned(&s);
    release.has_changelog(&format!("# Changelog\n\n## {part}"));
    let plan = release.dist(&["plan", "--output-format=json"]).stdout;
    let plan: Value = serde_json::from_str(&plan).expect("a plan");
    let body = plan["announcement_github_body"].as_str().expect("the release's text");
    for (which, said) in [("the changelog", part), ("the release's text", body)] {
        for line in kept.values().flat_map(|text| text.lines()) {
            assert!(said.contains(line), "{which} says {line:?}: {said}");
        }
        assert!(!said.contains("Its own code counts") && !said.contains("hens"), "{which}: {said}");
    }
}

const WEB: &str = r#"{
  "name": "pinax-web",
  "scripts": {
    "build": "vite build"
  },
  "dependencies": {
    "react": "19.3.1",
    "tinykeys": "^4.0.1"
  }
}
"#;

const LOCK: &str = r#"{
  "packages": {
    "node_modules/react": {
      "version": "19.3.1",
      "resolved": "https://registry.npmjs.org/react/-/react-19.3.1.tgz",
      "integrity": "sha512-a"
    }
  }
}
"#;

const CRATE: &str = r#"[package]
name = "pinax-one"
version.workspace = true

[dependencies]
serde.workspace = true
uuid = { version = "1.30.0", features = ["v5"] }
"#;

const TREE: [(&str, &str); 8] = [
    ("web/package.json", WEB),
    ("web/package-lock.json", LOCK),
    ("web/src/app.tsx", "export const version = '1.0.0'\n"),
    ("crates/one/Cargo.toml", CRATE),
    ("Cargo.lock", "[[package]]\nname = \"uuid\"\nversion = \"1.30.0\"\n"),
    ("flake.lock", r#"{"nodes": {"nixpkgs": {"locked": {"rev": "a"}}}}"#),
    ("app/setup/electron.json", r#"{"version": "45.8.2"}"#),
    ("nix/one.nix", "{ version = \"1.0.0\"; }\n"),
];

type Edit = (&'static str, &'static str, &'static str);

const NEWER: [Edit; 7] = [
    ("web/package.json", "19.3.1", "20.0.0-rc.1"),
    ("web/package.json", "^4.0.1", "^4.1.0"),
    ("web/package-lock.json", "19.3.1", "20.0.0-rc.1"),
    ("web/package-lock.json", "sha512-a", "sha512-b"),
    ("crates/one/Cargo.toml", "1.30.0", "1.31.2"),
    ("Cargo.lock", "1.30.0", "1.31.2"),
    ("flake.lock", "\"rev\": \"a\"", "\"rev\": \"b\""),
];

const ANYTHING_ELSE: [Edit; 15] = [
    ("web/package.json", "\n    \"tinykeys\"", "\n    \"another\": \"1.0.0\",\n    \"tinykeys\""),
    ("web/package.json", "    \"react\": \"19.3.1\",\n", ""),
    ("web/package.json", "\"react\"", "\"preact\""),
    ("web/package.json", "\"19.3.1\"", "\"npm:preact@10.0.0\""),
    ("web/package.json", "\"19.3.1\"", "\"github:somebody/react\""),
    ("web/package.json", "\"^4.1.0\"", "\"file:../2.0.0\""),
    ("web/package.json", "vite build", "vite build --minify"),
    ("web/package-lock.json", "https://registry.npmjs.org/", "https://example.org/"),
    ("web/package-lock.json", "https://registry.npmjs.org/", "git+ssh://git@github.com/"),
    ("web/src/app.tsx", "1.0.0", "1.1.0"),
    ("crates/one/Cargo.toml", "[\"v5\"]", "[\"v5\", \"v7\"]"),
    ("crates/one/Cargo.toml", "version = \"1.31.2\"", "git = \"https://example.org/uuid\""),
    ("crates/one/Cargo.toml", "serde.workspace = true\n", ""),
    ("app/setup/electron.json", "45.8.2", "45.9.0"),
    ("nix/one.nix", "1.0.0", "1.1.0"),
];

fn title() -> String {
    let asked = proposals()["updates"].as_array().expect("what updates are asked for").clone();
    let message = &asked[0]["commit-message"];
    assert!(asked.iter().all(|one| one["commit-message"] == *message), "each is titled alike: {asked:?}");
    let scope = if message["include"] == "scope" { "(deps)" } else { "" };
    let prefix = message["prefix"].as_str().expect("how a title begins");
    format!("{prefix}{scope}: bump the npm group across 2 directories with 12 updates")
}

fn proposed(edits: &[Edit]) -> Sandbox {
    let s = tree(&[]);
    s.write(
        ".github/committed.toml",
        &fs::read_to_string(checkout().join(".github/committed.toml")).expect("settings"),
    );
    std::os::unix::fs::symlink(checkout().join("scripts"), s.store().join("scripts")).expect("the scripts");
    for (file, text) in TREE {
        s.write(file, text);
    }
    s.commit_all("what is on main");
    s.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]).set_up();
    for (file, was, is) in edits {
        let held = fs::read_to_string(s.store().join(file)).expect("a file of the tree");
        assert!(held.contains(was), "setting up the test: {file} holds {was}");
        s.write(file, &held.replace(was, is));
    }
    s.commit_all(&format!(
        "{}\n\nBumps the npm group with 12 updates in the /web directory: [react](https://github.com/facebook/react) and others.\n\n\
         ---\nupdated-dependencies:\n- dependency-name: react\n  dependency-version: 20.0.0\n...\n\n\
         Signed-off-by: dependabot[bot] <support@github.com>",
        title()
    ));
    s
}

fn asked_for_a_note(s: &Sandbox) -> Run {
    let root = s.store();
    s.tool_in(&checkout().join("scripts/check.d/notes"), &root, &[root.to_str().expect("a UTF-8 path")])
}

#[test]
fn ac278b_what_changes_only_which_versions_are_used_passes_the_checks_of_its_title_its_commit_and_its_notes() {
    let s = proposed(&NEWER);
    asked_for_a_note(&s).ok();
    s.tool_in(&s.store().join("scripts/check.d/commits"), &s.store(), &[]).ok();
    let steps = yaml_read(".github/workflows/title.yml")["jobs"]["title"]["steps"].clone();
    let reads =
        steps.as_array().expect("its steps").last().expect("a step")["run"].as_str().expect("what it runs").to_owned();
    let is_titled = |title: &str| {
        let programs = s.root().join("programs");
        fs::create_dir_all(&programs).expect("a folder");
        fs::write(programs.join("nix"), NIX).expect("a program");
        fs::set_permissions(programs.join("nix"), fs::Permissions::from_mode(0o755)).expect("executable");
        let path = format!("{}:{}", programs.display(), std::env::var("PATH").expect("PATH"));
        s.runner("bash").cwd(&s.store()).env(&[("PATH", &path), ("TITLE", title)]).run(&["-e", "-c", &reads])
    };
    is_titled(&title()).ok();
    assert_ne!(is_titled("Bump the npm group").code, 0, "one with no type is refused, as any other");
}

#[test]
fn ac278b_one_that_changes_anything_else_of_what_a_release_holds_is_asked_for_its_note() {
    let s = proposed(&NEWER);
    for (file, was, is) in ANYTHING_ELSE {
        let held = fs::read_to_string(s.store().join(file)).expect("a file of the tree");
        let was = was.replace("19.3.1", "20.0.0-rc.1");
        assert!(held.contains(&was), "setting up the test: {file} holds {was}");
        s.write(file, &held.replace(&was, is));
        s.commit_all("build(deps): and more");
        let run = asked_for_a_note(&s);
        let said = format!("{}{}", run.stdout, run.stderr);
        assert_ne!(run.code, 0, "{file}, {was:?} now {is:?}: {said}");
        assert!(said.contains(file) && said.contains("changelog.d/<story>.<kind>.md"), "{file}: {said}");
        s.git(&["reset", "-q", "--hard", "HEAD~"]).set_up();
    }
    asked_for_a_note(&s).ok();
}
