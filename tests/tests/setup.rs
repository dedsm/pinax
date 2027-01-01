use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use pinax_spec::workload::{clean_store, project};
use pinax_spec::{APP, Curl, ENTRY, PROGRAM, RESOURCES, Sandbox, WINDOW, WORKSPACES, bin, checkout, reminders_files};
use serde_json::{Value, json};
use walkdir::os::unix::PermissionsExt as _;

const NOW: &str = "2026-12-07T10:05:00Z";

const CLAUDE: &str = ".claude/skills/pinax";

const ANTIGRAVITY: &str = ".gemini/config/plugins/pinax";

const QUESTION: &str = "[y/N]";

const NOT_WRITTEN: &str = "nothing was written";

const NOT_TAKEN: &str = "nothing was taken away";

type Files = BTreeMap<String, (u32, Vec<u8>)>;

fn sandbox() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_timers();
    s.home_dir(".gemini");
    s
}

fn text(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|why| panic!("{}: {why}", path.display()))
}

fn parsed(path: &Path) -> Value {
    serde_json::from_str(&text(path)).unwrap_or_else(|why| panic!("{}: {why}", path.display()))
}

fn at(s: &Sandbox, folder: &str) -> PathBuf {
    s.home().join(folder)
}

fn shown(s: &Sandbox, folder: &str) -> String {
    at(s, folder).to_str().expect("UTF-8").to_owned()
}

fn under<'f>(files: &'f Files, folder: &str) -> Vec<&'f str> {
    let folder = format!("{folder}/");
    files.keys().filter_map(|path| path.strip_prefix(&folder)).collect()
}

fn files_but(s: &Sandbox, folders: &[&str]) -> Vec<(String, Vec<u8>)> {
    let files = s.files_of_home().into_iter().filter(|(path, _)| !s.home().join(path).is_dir());
    files
        .filter(|(path, _)| !reminders_files(s).contains(&s.home().join(path)))
        .filter(|(path, _)| !folders.iter().any(|folder| path.starts_with(folder)))
        .map(|(path, (_, held))| (path, held))
        .collect()
}

#[track_caller]
fn is_connected(s: &Sandbox, folder: &str) {
    let skill = if folder == CLAUDE { at(s, folder) } else { at(s, folder).join("skills/pinax") };
    assert_eq!(text(&skill.join("SKILL.md")), text(&checkout().join("skills/pinax/SKILL.md")), "{folder}");
    let shipped = checkout().join("crates/pinax-lifecycle/templates");
    let files = |root: &Path| {
        let files = walkdir::WalkDir::new(root).into_iter().map(|file| file.expect("a file"));
        let files = files.filter(|file| file.file_type().is_file());
        let named = |file: walkdir::DirEntry| {
            let name = file.path().strip_prefix(root).expect("inside").to_path_buf();
            (name, fs::read(file.path()).expect("it reads"))
        };
        files.map(named).collect::<BTreeMap<_, _>>()
    };
    assert_eq!(files(&skill.join("templates")), files(&shipped), "{folder}: the templates beside the skill");
}

fn manifest(s: &Sandbox, folder: &str) -> PathBuf {
    at(s, folder).join(if folder == CLAUDE { ".claude-plugin/plugin.json" } else { "plugin.json" })
}

fn hook_command(s: &Sandbox, folder: &str) -> String {
    let (file, pointer) = match folder {
        CLAUDE => ("hooks/hooks.json", "/hooks/SessionStart/0/hooks/0/command"),
        _ => ("hooks.json", "/pinax-health/SessionStart/0/command"),
    };
    let hooks = parsed(&at(s, folder).join(file));
    hooks.pointer(pointer).and_then(Value::as_str).unwrap_or_else(|| panic!("no command in {hooks}")).to_owned()
}

#[test]
fn ac195a_each_folder_is_said_and_asked_for_and_nothing_but_yes_writes_or_takes_away() {
    let s = sandbox().with_hc();
    let folders = [shown(&s, CLAUDE), shown(&s, ANTIGRAVITY)];
    let asks = |said: &str, refused: &str| {
        let place = |words: &str| said.find(words).unwrap_or_else(|| panic!("no {words:?} in {said}"));
        assert!(folders.iter().all(|folder| place(folder) < place(QUESTION)), "each folder, then the question: {said}");
        assert!(place(QUESTION) < place(refused), "then what came of it: {said}");
    };
    let are_there = || folders.iter().map(|folder| Path::new(folder).exists()).collect::<Vec<_>>();
    let run = s.pinax_at_a_terminal(&["setup"], &["yess", "yess", "yess"]).ok();
    asks(&run.stdout, NOT_WRITTEN);
    assert_eq!(are_there(), [false, false]);
    let run = s.pinax_at_a_terminal(&["setup"], &["yes", "yes", "no"]).ok();
    assert!(!run.stdout.contains(NOT_WRITTEN), "{}", run.stdout);
    assert_eq!(are_there(), [true, true]);

    let run = s.pinax_at_a_terminal(&["setup", "--remove"], &["", ""]).ok();
    asks(&run.stdout, NOT_TAKEN);
    assert_eq!(are_there(), [true, true]);
    s.pinax_at_a_terminal(&["setup", "--remove"], &["Y", "Y"]).ok();
    assert_eq!(are_there(), [false, false]);

    for (args, there) in [(&["setup", "--yes"][..], true), (&["setup", "--remove", "--yes"], false)] {
        let run = s.pinax_at_a_terminal(args, &["no"]).ok();
        assert!(!run.stdout.contains(QUESTION) && !run.stderr.contains(QUESTION), "{args:?} asks: {}", run.stdout);
        assert_eq!(are_there(), [there, there], "{args:?}");
    }
}

#[test]
fn ac195a_with_no_terminal_to_ask_on_nothing_changes_and_yes_is_named() {
    let s = sandbox();
    let before = s.files_of_home();
    let run = s.pinax_with_input(&["setup"], "yes\n").code(2);
    assert!(run.stderr.contains("--yes"), "{}", run.stderr);
    assert!(run.stdout.contains(&shown(&s, CLAUDE)), "what it would write is said: {}", run.stdout);
    assert_eq!(s.files_of_home(), before);

    s.pinax(&["setup", "--yes"]).ok();
    let written = s.files_of_home();
    let run = s.pinax_with_input(&["setup", "--remove"], "yes\n").code(2);
    assert!(run.stderr.contains("--yes"), "{}", run.stderr);
    assert_eq!(s.files_of_home(), written);
}

#[test]
fn ac195a_a_part_that_cannot_be_written_is_named_and_the_rest_is_done() {
    let s = sandbox();
    fs::create_dir_all(s.home().join(".claude")).expect("Claude Code's folder");
    fs::write(s.home().join(".claude/skills"), "not a folder").expect("a file in the way");
    let run = s.pinax(&["setup", "--yes"]).code(1);
    assert!(run.stderr.contains(&shown(&s, CLAUDE)), "{}", run.stderr);
    is_connected(&s, ANTIGRAVITY);
    assert_eq!(text(&s.home().join(".claude/skills")), "not a folder");
}

#[test]
fn ac195b_each_agent_has_one_folder_with_the_skill_and_its_hook_and_no_other_file_changes() {
    let s = sandbox();
    let settings = "{ \"model\": \"mine\" }";
    s.home_dir(".claude/skills/another");
    for file in [".claude/settings.json", ".gemini/settings.json", ".claude/skills/another/SKILL.md"] {
        fs::write(s.home().join(file), settings).expect("a file of the person's");
    }
    let before = files_but(&s, &[]);
    let run = s.pinax(&["setup", "--yes"]).ok();
    assert_eq!(files_but(&s, &[CLAUDE, ANTIGRAVITY]), before);
    let files = s.files_of_home();
    let but_the_skill = |folder: &str, skill: &str| {
        let files = under(&files, folder).into_iter().map(|path| path.strip_prefix(skill).map_or(path, |_| ""));
        files
            .filter(|path| at(&s, folder).join(path).is_file() && *path != "SKILL.md")
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(but_the_skill(CLAUDE, "templates"), [".claude-plugin/plugin.json", "hooks/hooks.json"]);
    assert_eq!(but_the_skill(ANTIGRAVITY, "skills/pinax"), ["hooks.json", "plugin.json"]);
    for folder in [CLAUDE, ANTIGRAVITY] {
        assert!(run.stdout.contains(&shown(&s, folder)), "{}", run.stdout);
        is_connected(&s, folder);
        let held = parsed(&manifest(&s, folder));
        assert_eq!(held["name"], "pinax");
        let its_own = manifest(&s, folder);
        let mut wrote = under(&files, folder);
        wrote.retain(|path| at(&s, folder).join(path).is_file() && at(&s, folder).join(path) != its_own);
        let mut listed: Vec<&str> =
            held["files"].as_array().expect("a list").iter().filter_map(Value::as_str).collect();
        listed.sort_unstable();
        assert_eq!(listed, wrote, "{folder}: the manifest lists each other file");
    }
    let hooks = parsed(&at(&s, CLAUDE).join("hooks/hooks.json"));
    assert_eq!(hooks["hooks"]["SessionStart"][0]["matcher"], "startup|resume|clear", "not as a session is compacted");
    let hooks = parsed(&at(&s, ANTIGRAVITY).join("hooks.json"));
    assert_eq!(hooks["pinax-health"]["enabled"], true);
    assert_eq!(hooks["pinax-health"]["SessionStart"][0]["timeout"], 15);
}

#[test]
fn ac195b_antigravity_has_its_folder_only_where_it_is_on_the_machine() {
    let s = Sandbox::new().at(NOW).with_timers();
    let run = s.pinax(&["setup", "--yes"]).ok();
    is_connected(&s, CLAUDE);
    assert!(!s.home().join(".gemini").exists());
    assert!(!run.stdout.contains(".gemini"), "{}", run.stdout);
}

#[test]
fn ac195c_the_hook_setup_writes_says_what_session_start_says_with_neither_jq_nor_pinax_on_the_path() {
    let s = clean_store(NOW).with_timers().with_no_program_but(&["git", "git-crypt", "gpg"]);
    s.home_dir(".gemini");
    s.write("workspaces.md", WORKSPACES);
    s.pinax(&["setup", "--yes"]).ok();
    let input = json!({ "cwd": s.home(), "session_id": "5e731cf2" }).to_string();
    for (folder, agent) in [(CLAUDE, "claude-code"), (ANTIGRAVITY, "antigravity")] {
        let command = hook_command(&s, folder);
        assert!(command.starts_with(bin().to_str().expect("UTF-8")), "by its full path: {command}");
        let said = s.runner("/bin/sh").input(input.as_bytes()).run(&["-c", &command]).ok();
        let want = s.pinax_with_input(&["session-start", agent], &input).ok();
        assert_eq!((said.stdout.as_str(), said.stderr), (want.stdout.as_str(), want.stderr), "{agent}");
        assert!(said.stdout.contains("this workspace"), "{agent}: {}", said.stdout);
    }
}

#[test]
fn ac195e_run_again_it_changes_nothing_and_what_an_older_pinax_wrote_is_made_new() {
    let s = sandbox();
    let first = s.pinax(&["setup", "--yes"]).ok();
    let written = s.files_of_home();
    let again = s.pinax(&["setup"]).ok();
    assert!(again.stdout.contains("nothing to change"), "with nothing to ask: {}", again.stdout);
    assert_ne!(first.stdout, again.stdout);
    assert_eq!(s.files_of_home(), written);

    let hooks = at(&s, CLAUDE).join("hooks/hooks.json");
    let older = text(&hooks).replace(bin().to_str().expect("UTF-8"), "/an/older/pinax");
    fs::write(&hooks, older).expect("an older hook");
    let version = parsed(&manifest(&s, CLAUDE))["version"].as_str().expect("a version").to_owned();
    let older = text(&manifest(&s, CLAUDE)).replace(&version, "0.0.1").replace("skill", "older skill");
    fs::write(manifest(&s, CLAUDE), older).expect("an older manifest");
    fs::write(at(&s, CLAUDE).join("SKILL.md"), "an older skill").expect("an older skill");
    fs::remove_file(at(&s, CLAUDE).join("templates/AGENTS.md")).expect("a file it had not");
    let said = s.pinax(&["setup", "--yes"]).ok().stdout;
    assert_eq!(s.files_of_home(), written);
    let of = |folder: &str| {
        let folder = shown(&s, folder);
        said.lines().filter(|line| line.contains(&folder)).collect::<Vec<_>>().join("\n")
    };
    assert!(of(CLAUDE).contains("brought up to date"), "{said}");
    assert!(!of(ANTIGRAVITY).contains("brought up to date"), "{said}");
    assert!(of(ANTIGRAVITY).contains("nothing to change"), "{said}");
}

#[test]
fn ac195e_remove_takes_away_what_setup_wrote_and_nothing_else() {
    let s = sandbox();
    s.home_dir(".claude/skills/another");
    let before = files_but(&s, &[]);
    s.pinax(&["setup", "--yes"]).ok();
    let run = s.pinax(&["setup", "--remove", "--yes"]).ok();
    for folder in [CLAUDE, ANTIGRAVITY] {
        assert!(run.stdout.contains(&shown(&s, folder)), "{}", run.stdout);
        assert!(!at(&s, folder).exists(), "{folder}");
    }
    assert_eq!(files_but(&s, &[]), before);
    assert!(s.home().join(".claude/skills/another").is_dir());

    let run = s.pinax(&["setup", "--remove"]).ok();
    assert!(run.stdout.contains("nothing of pinax setup's is there"), "{}", run.stdout);

    s.pinax(&["setup", "--yes"]).ok();
    let own = [at(&s, CLAUDE).join("notes.md"), at(&s, ANTIGRAVITY).join("skills/pinax/templates/mine.md")];
    for file in &own {
        fs::write(file, "the person's own").expect("a file of the person's");
    }
    let run = s.pinax(&["setup", "--remove", "--yes"]).ok();
    let left: Vec<String> = files_but(&s, &[]).into_iter().map(|(path, _)| path).collect();
    let own = [format!("{CLAUDE}/notes.md"), format!("{ANTIGRAVITY}/skills/pinax/templates/mine.md")];
    assert_eq!(left, own, "what the person put there stays");
    assert!(run.stdout.contains("setup did not write"), "and that is said: {}", run.stdout);
}

fn as_an_older_pinax_with_a_file_more(s: &Sandbox, folder: &str) -> PathBuf {
    let skill = if folder == CLAUDE { "" } else { "skills/pinax/" };
    let file = format!("{skill}templates/dropped/rule.md");
    let mut held = parsed(&manifest(s, folder));
    held["files"].as_array_mut().expect("the files it wrote").push(json!(file));
    fs::write(manifest(s, folder), held.to_string()).expect("an older manifest");
    let file = at(s, folder).join(file);
    fs::create_dir_all(file.parent().expect("its folder")).expect("its folder");
    fs::write(&file, "a rule this Pinax has not").expect("a file of an older Pinax");
    file
}

#[test]
fn ac195e_a_file_an_older_pinax_wrote_and_this_one_has_not_goes_with_an_update_and_with_remove() {
    let s = sandbox();
    let before = files_but(&s, &[]);
    s.pinax(&["setup", "--yes"]).ok();
    let written = s.files_of_home();
    for folder in [CLAUDE, ANTIGRAVITY] {
        as_an_older_pinax_with_a_file_more(&s, folder);
    }
    s.pinax(&["setup", "--yes"]).ok();
    assert_eq!(s.files_of_home(), written, "the update takes it away, and the folder it leaves empty");

    let kept = as_an_older_pinax_with_a_file_more(&s, CLAUDE).with_file_name("mine.md");
    fs::write(&kept, "the person's own").expect("a file of the person's");
    s.pinax(&["setup", "--yes"]).ok();
    assert_eq!(text(&kept), "the person's own", "a file beside it stays");
    fs::remove_dir_all(kept.parent().expect("its folder")).expect("the person's own taken away");

    for folder in [CLAUDE, ANTIGRAVITY] {
        as_an_older_pinax_with_a_file_more(&s, folder);
    }
    let run = s.pinax(&["setup", "--remove", "--yes"]).ok();
    assert_eq!(files_but(&s, &[]), before);
    assert!(!run.stdout.contains("did not write"), "{}", run.stdout);
}

type Made = fn(&Sandbox, &str);

fn by_hand(s: &Sandbox, folder: &str) {
    fs::write(s.home_dir(folder).join("SKILL.md"), "a skill put there by hand").expect("a skill");
}

fn by_home_manager(s: &Sandbox, folder: &str) {
    s.pinax(&["setup", "--yes"]).ok();
    let manifest = manifest(s, folder);
    let marked = text(&manifest).replace("\"pinax setup\"", "\"Home Manager\"");
    assert_ne!(marked, text(&manifest), "the mark of who wrote it is in the manifest");
    fs::write(manifest, marked).expect("Home Manager's manifest");
    fs::remove_dir_all(at(s, the_other(folder))).expect("the other folder taken away");
}

fn by_a_link(s: &Sandbox, folder: &str) {
    fs::create_dir_all(at(s, folder).parent().expect("its parent")).expect("its parent");
    std::os::unix::fs::symlink("/nowhere/at/all", at(s, folder)).expect("a link to nothing");
}

fn the_other(folder: &str) -> &'static str {
    if folder == CLAUDE { ANTIGRAVITY } else { CLAUDE }
}

#[test]
fn ac195f_a_folder_setup_did_not_write_is_left_and_named_with_why_and_the_rest_is_done() {
    let cases: [(Made, &str); 3] =
        [(by_hand, "did not write"), (by_home_manager, "Home Manager"), (by_a_link, "did not write")];
    for (folder, (made, why)) in [CLAUDE, ANTIGRAVITY].into_iter().flat_map(|folder| cases.map(|case| (folder, case))) {
        let s = sandbox();
        made(&s, folder);
        let (rest, held) = (the_other(folder), files_but(&s, &[]));
        let run = s.pinax(&["setup", "--yes"]).code(1);
        let named = |said: &str| said.lines().any(|line| line.contains(&shown(&s, folder)) && line.contains(why));
        assert!(named(&run.stderr), "{folder} {why}: {}", run.stderr);
        assert_eq!(files_but(&s, &[rest]), held, "{folder} {why}");
        is_connected(&s, rest);

        let run = s.pinax(&["setup", "--remove", "--yes"]).code(1);
        assert!(named(&run.stderr), "{folder} {why}: {}", run.stderr);
        assert_eq!(files_but(&s, &[]), held, "{folder} {why}");
        assert!(!at(&s, rest).exists(), "{folder} {why}: the rest is still done");
        assert!(at(&s, folder).symlink_metadata().is_ok(), "{folder} {why}");

        let run = s.pinax(&["setup", "--remove"]).code(1);
        assert!(named(&run.stderr), "{folder} {why}, alone: {}", run.stderr);
    }
}

#[test]
fn ac195f_a_no_beside_a_folder_left_as_it_is_still_exits_1() {
    let s = sandbox().with_hc();
    by_hand(&s, CLAUDE);
    let run = s.pinax_at_a_terminal(&["setup"], &["no", "no", "no"]).code(1);
    assert!(run.stdout.contains(NOT_WRITTEN), "{}", run.stdout);
    assert_eq!(text(&at(&s, CLAUDE).join("SKILL.md")), "a skill put there by hand");
    assert!(!at(&s, ANTIGRAVITY).exists());
}

#[test]
fn ac195f_a_folder_with_nothing_in_it_is_free() {
    let s = sandbox();
    let empty = s.home_dir(CLAUDE);
    fs::set_permissions(&empty, fs::Permissions::from_mode(0o755)).expect("a folder's mode");
    s.pinax(&["setup", "--yes"]).ok();
    is_connected(&s, CLAUDE);
}

const EVERY: &str = "15 minutes";

fn named(said: &str, s: &Sandbox) -> bool {
    reminders_files(s).iter().all(|file| said.contains(file.to_str().expect("UTF-8")))
}

fn are_written(s: &Sandbox) -> Vec<bool> {
    let mut there: Vec<bool> = reminders_files(s).iter().map(|file| file.exists()).collect();
    there.dedup();
    there
}

#[test]
fn ac196b_the_reminders_are_asked_for_apart_each_with_a_yes_of_its_own() {
    let s = sandbox().with_hc();
    let run = s.pinax_at_a_terminal(&["setup"], &["no", "yes", "no"]).ok();
    let folder = shown(&s, CLAUDE);
    let place = |words: &str| run.stdout.find(words).unwrap_or_else(|| panic!("no {words:?} in {}", run.stdout));
    let questions: Vec<usize> = run.stdout.match_indices(QUESTION).map(|(at, _)| at).collect();
    assert_eq!(questions.len(), 3, "the app is the third: {}", run.stdout);
    assert!(place(&folder) < questions[0], "the folders, then their question: {}", run.stdout);
    let asked = &run.stdout[questions[0]..questions[1]];
    assert!(named(asked, &s) && asked.contains(EVERY), "what it would write and start, then its question: {asked}");
    assert!(!at(&s, CLAUDE).exists() && !at(&s, ANTIGRAVITY).exists(), "a no to the agents is theirs alone");
    assert_eq!(are_written(&s), [true]);
    assert!(s.timers().running().is_some());

    s.pinax(&["setup", "--yes"]).ok();
    let run = s.pinax_at_a_terminal(&["setup", "--remove"], &["no", "yes"]).ok();
    assert_eq!(run.stdout.matches(QUESTION).count(), 2, "{}", run.stdout);
    is_connected(&s, CLAUDE);
    assert_eq!((are_written(&s), s.timers().running()), (vec![false], None), "the reminders alone go");
    s.pinax(&["setup", "--yes"]).ok();
    s.pinax_at_a_terminal(&["setup", "--remove"], &["yes", "no"]).ok();
    assert!(!at(&s, CLAUDE).exists() && s.timers().running().is_some(), "or the agents' folders alone");
    s.pinax(&["setup", "--remove", "--yes"]).ok();

    let run = s.pinax_at_a_terminal(&["setup"], &["yes", "no", "no"]).ok();
    is_connected(&s, CLAUDE);
    assert_eq!((are_written(&s), s.timers().running()), (vec![false], None), "{}", run.stdout);
}

#[test]
fn ac196b_yes_takes_both_and_with_no_terminal_both_are_said_and_neither_is_done() {
    let s = sandbox();
    let before = s.files_of_home();
    let run = s.pinax_with_input(&["setup"], "yes\nyes\n").code(2);
    assert!(run.stdout.contains(&shown(&s, CLAUDE)) && named(&run.stdout, &s), "{}", run.stdout);
    assert!(run.stdout.contains(EVERY) && run.stderr.contains("--yes"), "{}{}", run.stdout, run.stderr);
    assert_eq!((s.files_of_home(), s.timers().running()), (before, None));

    let run = s.pinax(&["setup", "--yes"]).ok();
    is_connected(&s, CLAUDE);
    assert!(named(&run.stdout, &s), "{}", run.stdout);
    assert!(s.timers().running().is_some());

    let run = s.pinax_with_input(&["setup", "--remove"], "yes\nyes\n").code(2);
    assert!(named(&run.stdout, &s) && run.stderr.contains("--yes"), "{}{}", run.stdout, run.stderr);
    assert!(s.timers().running().is_some());
    is_connected(&s, CLAUDE);
}

#[cfg(target_os = "linux")]
#[test]
fn ac196c_a_timer_of_the_person_s_systemd_shows_a_reminder_every_15_minutes_and_on_waking() {
    let (s, desktop) = sandbox().with_a_desktop();
    s.pinax(&["setup", "--yes"]).ok();
    let [timer, service] = [0, 1].map(|one| text(&reminders_files(&s)[one]));
    let lines = |unit: &str| unit.lines().map(str::to_owned).collect::<Vec<_>>();
    for line in ["[Timer]", "OnCalendar=*:0/15", "Persistent=true", "[Install]", "WantedBy=timers.target"] {
        assert!(lines(&timer).iter().any(|one| one == line), "{line}: {timer}");
    }
    assert!(lines(&service).iter().any(|one| one == "Type=oneshot"), "{service}");
    assert_eq!(s.timers().running(), Some(format!("{timer}{service}")), "what is written is what runs");

    let starts = service.lines().find_map(|line| line.strip_prefix("ExecStart=")).expect("what it starts");
    let words = shlex::split(starts).expect("its words");
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    assert_eq!(words, [bin().to_str().expect("UTF-8"), "notify", "--show"], "Pinax by its full path");
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05")]));
    s.runner(words[0]).run(&words[1..]).ok();
    assert_eq!(desktop.shown().len(), 1);
}

#[test]
fn ac196c_run_again_it_changes_nothing_and_says_so_and_what_is_amiss_is_mended() {
    let s = sandbox();
    s.pinax(&["setup", "--yes"]).ok();
    let (written, runs) = (s.files_of_home(), s.timers().running());
    assert!(runs.is_some());
    let of_the_reminders = |said: &str| {
        let said = said.lines().filter(|line| named(line, &s)).map(str::to_owned).collect::<Vec<_>>();
        said.join("\n")
    };
    let again = s.pinax(&["setup"]).ok();
    assert!(of_the_reminders(&again.stdout).contains("nothing to change"), "{}", again.stdout);
    assert_eq!((s.files_of_home(), s.timers().running()), (written.clone(), runs.clone()));

    s.timers().is_stopped_by_hand();
    s.pinax(&["setup", "--yes"]).ok();
    assert_eq!((s.files_of_home(), s.timers().running()), (written.clone(), runs.clone()), "started again");

    let files = reminders_files(&s);
    let older = |file: &PathBuf| {
        let held = text(file).replace(bin().to_str().expect("UTF-8"), "/an/older/pinax").replace("15", "20");
        assert_ne!(held, text(file), "{}", file.display());
        fs::write(file, held).expect("what an older Pinax wrote");
    };
    let gone = |file: &PathBuf| fs::remove_file(file).expect("a file taken away");
    type Amiss<'a> = &'a dyn Fn(&PathBuf);
    for (file, amiss) in files.iter().flat_map(|file| [(file, &older as Amiss<'_>), (file, &gone)]) {
        amiss(file);
        let says = if files.iter().any(|file| file.exists()) { "brought up to date" } else { "— written" };
        let run = s.pinax(&["setup", "--yes"]).ok();
        let name = file.display();
        assert!(of_the_reminders(&run.stdout).contains(says), "{name}: {}", run.stdout);
        assert_eq!(s.files_of_home(), written, "{name}");
        assert_eq!(s.timers().running(), runs, "{name}: what runs is what is written now");
    }
}

#[test]
fn ac196c_remove_says_so_stops_the_timer_and_takes_it_away() {
    let s = sandbox().with_hc();
    s.pinax(&["setup", "--yes"]).ok();
    assert!(s.timers().running().is_some());
    let run = s.pinax_at_a_terminal(&["setup", "--remove"], &["yes", "yes"]).ok();
    let question = run.stdout.rfind(QUESTION).expect("it asks");
    assert!(named(&run.stdout[..question], &s), "{}", run.stdout);
    assert_eq!((are_written(&s), s.timers().running()), (vec![false], None));
    let run = s.pinax(&["setup", "--remove"]).ok();
    assert!(run.stdout.contains("nothing of pinax setup's is there"), "{}", run.stdout);
}

type Planted = fn(&Sandbox, &Path);

fn unit_of_the_person_s(_: &Sandbox, file: &Path) {
    fs::write(file, "of the person's own").expect("a unit of the person's");
}

fn unit_linked_to_nothing(_: &Sandbox, file: &Path) {
    std::os::unix::fs::symlink("/nowhere/at/all", file).expect("a link to nothing");
}

fn unit_of_home_manager(s: &Sandbox, file: &Path) {
    s.pinax(&["setup", "--yes"]).ok();
    let written = text(file);
    let marked = written.replace("pinax setup", "Home Manager");
    assert_ne!(marked, written, "the mark of who wrote it is in the unit");
    s.pinax(&["setup", "--remove", "--yes"]).ok();
    let kept = s.root().join("of-home-manager");
    fs::write(&kept, marked).expect("Home Manager's unit");
    std::os::unix::fs::symlink(kept, file).expect("Home Manager's link to it");
}

#[test]
fn ac196c_a_unit_of_that_name_setup_did_not_write_is_left_running_and_named() {
    let cases: [(Planted, &str); 3] = [
        (unit_of_the_person_s, "did not write"),
        (unit_linked_to_nothing, "did not write"),
        (unit_of_home_manager, "Home Manager wrote it"),
    ];
    let count = reminders_files(&sandbox()).len();
    for (one, (plant, why)) in (0..count).flat_map(|one| cases.map(|case| (one, case))) {
        let s = sandbox();
        let file = reminders_files(&s)[one].clone();
        fs::create_dir_all(file.parent().expect("its folder")).expect("its folder");
        plant(&s, &file);
        s.timers().runs("a timer of another's");
        let stands = || {
            let held =
                |file: &PathBuf| (file.symlink_metadata().is_ok(), fs::read_link(file).ok(), fs::read(file).ok());
            (reminders_files(&s).iter().map(held).collect::<Vec<_>>(), s.timers().running())
        };
        let before = stands();
        for args in [&["setup", "--yes"][..], &["setup", "--remove", "--yes"]] {
            let run = s.pinax(args).code(1);
            let name = file.to_str().expect("UTF-8");
            let mut lines = run.stderr.lines().filter(|line| line.contains(name) && line.contains("left as it is"));
            assert!(lines.any(|line| line.contains(why)), "{args:?} {why}: {}", run.stderr);
            assert_eq!(stands(), before, "{args:?} {why}: neither changed nor stopped");
            assert_eq!(at(&s, CLAUDE).exists(), args.len() == 2, "{args:?}: the rest is done");
        }
    }
}

#[test]
fn ac196c_a_unit_of_setup_s_beside_one_of_another_s_is_not_said_to_be_nothing() {
    let count = reminders_files(&sandbox()).len();
    for one in 0..count {
        let s = sandbox();
        s.pinax(&["setup", "--yes"]).ok();
        unit_of_the_person_s(&s, &reminders_files(&s)[one]);
        s.pinax(&["setup", "--remove", "--yes"]).code(1);
        let run = s.pinax(&["setup", "--remove", "--yes"]).code(1);
        assert_eq!(are_written(&s), [true], "neither is taken away");
        assert_eq!(run.stdout.contains("nothing of pinax setup's is there"), count == 1, "{}", run.stdout);
    }
}

#[test]
fn ac196c_where_timers_do_not_answer_nothing_is_written_for_the_reminders_and_that_is_said() {
    let silent = sandbox();
    silent.timers().is_silent();
    let missing = Sandbox::new().at(NOW);
    for (s, why) in [(&silent, "ailed to connect"), (&missing, "not found")] {
        let run = s.pinax(&["setup", "--yes"]).code(1);
        assert!(named(&run.stderr, s) && run.stderr.contains("does not answer"), "{}", run.stderr);
        assert!(cfg!(target_os = "macos") || run.stderr.contains(why), "{why}: {}", run.stderr);
        assert_eq!(are_written(s), [false]);
        is_connected(s, CLAUDE);
        s.pinax(&["setup", "--remove", "--yes"]).ok();
    }

    let s = sandbox();
    s.pinax(&["setup", "--yes"]).ok();
    assert!(s.timers().running().is_some());
    s.timers().is_silent();
    let run = s.pinax(&["setup", "--remove", "--yes"]).code(1);
    assert!(named(&run.stderr, &s), "{}", run.stderr);
    assert_eq!(are_written(&s), [true], "a timer that may still run keeps its files");
    let run = s.pinax(&["setup", "--remove", "--yes"]).code(1);
    assert!(named(&run.stderr, &s) && !run.stdout.contains("nothing of pinax setup's"), "{}", run.stdout);
    s.timers().is_well();
    s.pinax(&["setup", "--remove", "--yes"]).ok();
    assert_eq!((are_written(&s), s.timers().running()), (vec![false], None));
}

#[test]
fn ac196b_the_reminders_are_said_to_be_of_the_store_in_its_usual_place() {
    let s = sandbox();
    let elsewhere = s.root().join("elsewhere");
    let elsewhere = elsewhere.to_str().expect("UTF-8");
    for args in [&["--store", elsewhere, "setup"][..], &["--store", elsewhere, "setup", "--yes"]] {
        let said = s.pinax(args).stdout;
        assert!(said.contains("the store in ~/pinax"), "{args:?}: {said}");
    }
}

#[test]
fn ac196c_a_timer_that_does_not_start_is_said_and_started_by_the_next_run() {
    let s = sandbox();
    s.timers().refuses();
    let run = s.pinax(&["setup", "--yes"]).code(1);
    assert!(named(&run.stderr, &s) && run.stderr.contains("did not start"), "{}", run.stderr);
    s.timers().is_well();
    s.pinax(&["setup", "--yes"]).ok();
    assert!(s.timers().running().is_some());
}

const TOOLS: [&str; 3] = ["git", "git-crypt", "gpg"];

fn a_terminal_with(s: &Sandbox, folders: &[(&str, &[&str])]) -> (String, Vec<String>) {
    let of_the_system = s.folder_of_programs(&format!("beside {}", folders[0].0), &["cat", "rm"]);
    let folders: Vec<String> = folders.iter().map(|(name, programs)| s.folder_of_programs(name, programs)).collect();
    let found = TOOLS.iter().filter_map(|tool| {
        let mut held = folders.iter().map(|folder| format!("{folder}/{tool}"));
        held.find(|program| Path::new(program).exists())
    });
    let found = found.collect();
    ([&folders[..], &[of_the_system]].concat().join(":"), found)
}

struct Shown {
    message: String,
    tools: Vec<String>,
    path: String,
}

fn what_the_timer_shows(s: &Sandbox) -> Shown {
    let sender = s.root().join("sender");
    let [message, tools, path] = ["message", "tools", "path"].map(|name| s.root().join(name));
    let does = format!(
        "#!/bin/sh\nprintf %s \"$1\" > '{}'\nfor one in {}; do command -v $one; done > '{}'\nprintf %s \"$PATH\" > '{}'\n",
        message.display(),
        TOOLS.join(" "),
        tools.display(),
        path.display()
    );
    fs::write(&sender, does).expect("a sender");
    fs::set_permissions(&sender, fs::Permissions::from_mode(0o755)).expect("a sender's mode");
    s.the_timer_runs_with(&["--", sender.to_str().expect("UTF-8")]).ok();
    Shown { message: text(&message), tools: text(&tools).lines().map(str::to_owned).collect(), path: text(&path) }
}

fn with_one_overdue() -> Sandbox {
    let s = clean_store(NOW).with_timers();
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05")]));
    s
}

#[test]
fn ac239a_the_timer_finds_each_tool_where_the_terminal_that_ran_setup_does() {
    let cases: [&[(&str, &[&str])]; 3] = [
        &[("a git of 100%", &["git"]), ("a git-crypt", &["git-crypt"]), ("a gpg", &["gpg"])],
        &[("first", &["gpg"]), ("second", &["git", "gpg"]), ("third", &["git-crypt", "git"])],
        &[("no gpg", &["git"]), ("nor here", &["git-crypt"])],
    ];
    for folders in cases {
        let s = with_one_overdue();
        let (path, finds) = a_terminal_with(&s, folders);
        s.pinax_env(&[("PATH", &path)], &["setup", "--yes"]).ok();
        let shown = what_the_timer_shows(&s);
        assert_eq!((shown.message.as_str(), shown.tools), ("1 overdue", finds), "{folders:?}");
        for folder in ["/usr/bin", "/bin", "/usr/sbin", "/sbin"] {
            assert!(shown.path.split(':').any(|one| one == folder), "{folder}, the system's: {}", shown.path);
        }
    }
}

#[test]
fn ac239a_the_timer_finds_the_git_a_variable_of_the_terminal_names() {
    let s = with_one_overdue();
    let (path, _) = a_terminal_with(&s, &[("on path", &["git-crypt", "git"])]);
    let named = format!("{}/git", s.folder_of_programs("named", &["git"]));
    s.pinax_env(&[("PATH", &path), ("PINAX_GIT", &named)], &["setup", "--yes"]).ok();
    let shown = what_the_timer_shows(&s);
    assert_eq!((shown.message.as_str(), shown.tools.first()), ("1 overdue", Some(&named)));
}

#[test]
fn ac239a_a_timer_that_looks_where_the_tools_are_no_more_is_brought_up_to_date_and_no_other_is() {
    let s = with_one_overdue();
    let (before, _) = a_terminal_with(&s, &[("before", &TOOLS)]);
    s.pinax_env(&[("PATH", &before)], &["setup", "--yes"]).ok();
    let written = s.files_of_home();
    let another_terminal = format!("{}:{before}:/nowhere/at/all", s.folder_of_programs("of-another", &["sh"]));
    let run = s.pinax_env(&[("PATH", &another_terminal)], &["setup", "--yes"]).ok();
    let said = |said: &str| said.lines().filter(|line| named(line, &s)).map(str::to_owned).collect::<String>();
    assert!(said(&run.stdout).contains("nothing to change"), "{}", run.stdout);
    assert_eq!(s.files_of_home(), written, "a terminal that finds the same tools");

    let (after, finds) = a_terminal_with(&s, &[("after", &TOOLS)]);
    let run = s.pinax_env(&[("PATH", &after)], &["setup"]).code(2);
    let would = "not as this Pinax writes it, would be brought up to date";
    assert!(said(&run.stdout).contains(would), "this same Pinax wrote it: {}", run.stdout);
    let run = s.pinax_env(&[("PATH", &after)], &["setup", "--yes"]).ok();
    assert!(said(&run.stdout).contains("brought up to date"), "{}", run.stdout);
    let shown = what_the_timer_shows(&s);
    assert_eq!((shown.message.as_str(), shown.tools), ("1 overdue", finds));
}

const ADDS_THE_APP: &str = "Add the Pinax app to your menu? It downloads about ";

const TAKES_THE_APP: &str = "Take the app away?";

const TO_THE_APP_ALONE: [&str; 3] = ["no", "no", "yes"];

fn of_the_app(s: &Sandbox) -> Vec<String> {
    let is_the_app_s = |path: &String| path.to_lowercase().contains("pinax-app") || path.contains("pinax.desktop");
    let is_the_app_s = |path: &String| is_the_app_s(path) || path.contains("Pinax.app");
    s.files_of_home().into_keys().filter(is_the_app_s).collect()
}

fn lines_of_the_app(said: &str) -> Vec<&str> {
    said.lines().filter(|line| line.trim_start_matches("pinax: ").starts_with("app: ")).collect()
}

fn as_it_stands(s: &Sandbox) -> BTreeMap<PathBuf, (u32, u64, Vec<u8>)> {
    let small = |path: &Path, length| if length < 1 << 20 { fs::read(path).expect("it reads") } else { Vec::new() };
    let of = |file: walkdir::DirEntry| {
        let held = file.metadata().expect("a file");
        let bytes = if held.is_file() { small(file.path(), held.len()) } else { Vec::new() };
        let length = if held.is_file() { held.len() } else { 0 };
        (file.path().to_path_buf(), (held.permissions().mode(), length, bytes))
    };
    let roots = [APP].into_iter().chain(ENTRY).map(|root| at(s, root));
    roots.flat_map(|root| walkdir::WalkDir::new(root).into_iter().map(|file| of(file.expect("it is there")))).collect()
}

fn beside_the_home(s: &Sandbox) -> Vec<String> {
    let files = fs::read_dir(s.real()).expect("where a program keeps what it needs for a while");
    let mut names: Vec<_> =
        files.map(|file| file.expect("a file").file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

#[test]
fn ac225a_the_app_is_the_third_question_with_its_size_and_after_a_no_it_is_asked_again() {
    let s = sandbox().with_hc().with_curl();
    for _ in 0..2 {
        let run = s.pinax_at_a_terminal(&["setup"], &["no", "no", "no"]).ok();
        assert_eq!(run.stdout.matches(QUESTION).count(), 3, "{}", run.stdout);
        let asked = run.stdout.split(QUESTION).nth(2).expect("the third question");
        let size = asked.split_once(ADDS_THE_APP).unwrap_or_else(|| panic!("no {ADDS_THE_APP:?} in {asked}")).1;
        assert_eq!(size.trim(), format!("{} MB.", s.curl().megabytes()));
        assert_eq!((of_the_app(&s), s.curl().asked()), (vec![], vec![]), "a no changes nothing");
    }
    let run = s.pinax_at_a_terminal(&["setup"], &["yes", "yes", "yess"]).ok();
    assert_eq!((of_the_app(&s), s.curl().asked()), (vec![], vec![]), "{}", run.stdout);
    is_connected(&s, CLAUDE);
    let run = s.pinax_at_a_terminal(&["setup"], &["no"]).ok();
    assert_eq!(run.stdout.matches(QUESTION).count(), 1, "with the rest in place it alone is asked: {}", run.stdout);
}

#[test]
fn ac225a_where_nothing_can_be_asked_the_app_is_not_added_and_how_it_is_is_said() {
    let s = sandbox().with_curl();
    for args in [&["setup", "--yes"][..], &["setup"]] {
        let run = s.pinax(args).ok();
        let said = lines_of_the_app(&run.stdout);
        assert_eq!(said.len(), 1, "{args:?}: a line of the app: {}", run.stdout);
        let size = format!(" {} MB", s.curl().megabytes());
        let words = ["`pinax setup`", "terminal", &size];
        assert!(words.iter().all(|word| said[0].contains(word)), "{args:?}: {said:?}");
        assert_eq!((of_the_app(&s), s.curl().asked()), (vec![], vec![]), "{args:?}");
    }
    let help = s.pinax(&["setup", "--help"]).ok().stdout;
    let of_yes = help.split_once("--yes").expect("its help").1.split_whitespace().collect::<Vec<_>>().join(" ");
    for says in ["does not add the Pinax app", "up to date"] {
        assert!(of_yes.contains(says), "{says:?}: {of_yes}");
    }
    let run = s.pinax(&["setup", "--remove", "--yes"]).ok();
    assert!(lines_of_the_app(&run.stdout).is_empty(), "there is none to take away: {}", run.stdout);
}

#[test]
fn ac225a_where_home_manager_installed_pinax_the_app_is_not_asked_for() {
    let s = sandbox().with_hc().with_curl();
    let run = s.pinax_at_a_terminal(&["setup"], &["no", "no", "no"]).ok();
    assert!(run.stdout.contains(ADDS_THE_APP), "it is, where it did not: {}", run.stdout);
    by_home_manager(&s, CLAUDE);
    let run = s.pinax_at_a_terminal(&["setup"], &["yes"]).code(1);
    assert_eq!(run.stdout.matches(QUESTION).count(), 1, "the other agent alone: {}", run.stdout);
    let run = s.pinax(&["setup", "--yes"]).code(1);
    assert!(lines_of_the_app(&run.stdout).is_empty(), "{}", run.stdout);

    let s = sandbox().with_hc().with_curl();
    s.pinax(&["setup", "--yes"]).ok();
    for file in reminders_files(&s) {
        fs::write(&file, text(&file).replace("pinax setup", "Home Manager")).expect("Home Manager's unit");
    }
    let run = s.pinax(&["setup", "--yes"]).code(1);
    assert!(lines_of_the_app(&run.stdout).is_empty(), "known by the reminders too: {}", run.stdout);
}

#[test]
fn ac225b_ac247a_a_yes_alone_is_answered_at_once_with_what_is_fetched_and_how_large_it_is() {
    let s = sandbox().with_hc().with_curl();
    let size = format!("about {} MB", s.curl().megabytes());
    let fetching = |said: &str| said.matches("app: fetching Electron").count();
    s.curl().is_offline();
    let run = s.pinax_at_a_terminal(&["setup"], &TO_THE_APP_ALONE).code(1);
    let (before, answered) = run.stdout.split_once(ADDS_THE_APP).expect("the question");
    assert_eq!(fetching(before), 0, "before it is asked: {before}");
    let line = answered.split_once("app: fetching ").unwrap_or_else(|| panic!("no word of it: {answered}")).1;
    let line = line.lines().next().expect("what is fetched");
    assert!(line.contains("Electron") && line.contains(&size), "{line}");
    s.curl().is_online_again();
    let run = s.pinax_at_a_terminal(&["setup"], &["no", "no", "no"]).ok();
    assert!(run.stdout.contains(ADDS_THE_APP), "it is asked: {}", run.stdout);
    assert_eq!(fetching(&run.stdout), 0, "after a no: {}", run.stdout);
    let run = s.pinax_at_a_terminal(&["setup"], &TO_THE_APP_ALONE).ok();
    let (before, _) = run.stdout.split_once(" — written").expect("it is added");
    assert_eq!(fetching(before), 1, "before it is there: {before}");
    let run = s.pinax(&["setup", "--yes"]).ok();
    assert_eq!(fetching(&run.stdout), 0, "with nothing to fetch: {}", run.stdout);
}

#[test]
fn ac225b_electron_is_asked_of_its_makers_and_what_is_not_the_one_pinax_was_built_with_is_refused() {
    let s = sandbox().with_hc().with_curl();
    s.pinax(&["setup", "--yes"]).ok();
    let before = (s.files_but_hc_s(), beside_the_home(&s));
    let spoilt: [fn(&Curl); 2] = [Curl::hands_what_is_no_archive, Curl::hands_the_archive_with_a_byte_more];
    for (one, spoils) in spoilt.iter().enumerate() {
        let run = s.pinax_at_a_terminal(&["setup"], &["no"]).ok();
        assert!(run.stdout.contains(ADDS_THE_APP), "{}", run.stdout);
        spoils(&s.curl());
        let run = s.pinax_at_a_terminal(&["setup"], &["yes"]).code(1);
        let said = lines_of_the_app(&run.stderr).join("\n");
        assert!(said.contains("left out") && said.contains("SHA-256"), "{}", run.stderr);
        assert_eq!((s.files_but_hc_s(), beside_the_home(&s)), before, "nothing of it is left");
        assert_eq!(of_the_app(&s), Vec::<String>::new());
        assert_eq!(s.curl().asked().len(), one + 1, "once each time: {:?}", s.curl().asked());
    }
}

#[test]
fn ac225b_with_no_network_or_no_curl_that_is_said_and_the_rest_of_setup_stands() {
    let offline = |s: Sandbox| {
        s.curl().is_offline();
        s
    };
    let there = [offline(sandbox().with_hc().with_curl()), offline(sandbox().with_hc().with_curl_on_the_path())];
    let there = there.map(|s| (s, "Could not resolve host", 1));
    for (s, why, asked) in there.into_iter().chain([(sandbox().with_hc(), "no-curl: not found", 0)]) {
        let but_the_rest_s = || {
            let mut files = s.files_but_hc_s();
            let is_the_rest_s = |path: &str| reminders_files(&s).contains(&at(&s, path));
            files
                .retain(|path, _| ![CLAUDE, ANTIGRAVITY].iter().any(|at| path.starts_with(at)) && !is_the_rest_s(path));
            (files, beside_the_home(&s))
        };
        let before = but_the_rest_s();
        let run = s.pinax_at_a_terminal(&["setup"], &["yes", "yes", "yes"]).code(1);
        let said = lines_of_the_app(&run.stderr).join("\n");
        assert!(said.contains("left out") && said.contains(why), "{why}: {}", run.stderr);
        assert_eq!(s.curl().asked().len(), asked, "{why}");
        assert_eq!(but_the_rest_s(), before, "{why}");
        assert_eq!(of_the_app(&s), Vec::<String>::new());
        is_connected(&s, CLAUDE);
        assert!(s.timers().running().is_some());
    }
}

#[test]
fn ac225b_no_other_command_of_pinax_fetches_it() {
    let s = clean_store(NOW).with_timers().with_hc().with_curl();
    s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    let another = s.root().join("another-store");
    let commands: [(&[&str], &[i32]); 13] = [
        (&["health"], &[0]),
        (&["day"], &[0]),
        (&["review"], &[0]),
        (&["sync"], &[0]),
        (&["check"], &[1]),
        (&["version"], &[0]),
        (&["hooks", "--install"], &[0]),
        (&["session-start", "claude-code"], &[0]),
        (&["notify", "--claim"], &[0, 3]),
        (&["setup", "--yes"], &[0]),
        (&["setup", "--remove"], &[2]),
        (&["init", "--no-gpg", another.to_str().expect("UTF-8")], &[0]),
        (&["uninstall", "--yes"], &[1]),
    ];
    let ask_nothing = |commands: &[(&[&str], &[i32])], fetched: usize| {
        for (args, codes) in commands {
            let run = s.pinax(args);
            assert!(codes.contains(&run.code), "{args:?}: {}: {}{}", run.code, run.stdout, run.stderr);
            assert_eq!(
                s.curl().asked_but_for_the_newest().len(),
                fetched,
                "{args:?}: {:?}",
                s.curl().asked_but_for_the_newest()
            );
        }
        s.serve(&[]).interrupt().ok();
        assert_eq!(
            s.curl().asked_but_for_the_newest().len(),
            fetched,
            "pinax web: {:?}",
            s.curl().asked_but_for_the_newest()
        );
    };
    ask_nothing(&commands, 0);
    s.pinax_at_a_terminal(&["setup"], &["yes"]).ok();
    assert_eq!(s.curl().asked_but_for_the_newest().len(), 1, "setup does, once it is told to");
    s.has_the_app_of_another_electron();
    let but_setup: Vec<_> = commands.into_iter().filter(|(args, _)| !["setup", "init"].contains(&args[0])).collect();
    ask_nothing(&but_setup, 1);
}

#[test]
fn ac225c_the_app_is_in_the_home_whole_and_nothing_else_is_written() {
    let s = sandbox().with_hc().with_curl();
    let but_the_app_s = || {
        let mut files = s.files_but_hc_s();
        files.retain(|path, _| !path.starts_with(APP) && Some(path.as_str()) != ENTRY);
        (files, beside_the_home(&s))
    };
    s.pinax_at_a_terminal(&["setup"], &["no", "no", "no"]).ok();
    let before = but_the_app_s();
    s.pinax_at_a_terminal(&["setup"], &TO_THE_APP_ALONE).ok();
    assert!(at(&s, APP).is_dir(), "the app is in the home: {:?}", of_the_app(&s));
    assert_eq!(but_the_app_s(), before);
    let ours = ["Contents/Info.plist", "Contents/Resources/electron.icns"].map(Path::new);
    let electron = s.curl().electron_s_files();
    assert!(electron.contains_key(Path::new(PROGRAM)) && electron.len() > 50, "{electron:?}");
    for (file, (mode, length)) in electron.iter().filter(|(file, _)| !ours.contains(&file.as_path())) {
        let held = at(&s, APP).join(file).symlink_metadata();
        let held = held.unwrap_or_else(|why| panic!("{}: {why}", file.display()));
        assert_eq!((held.is_symlink(), held.len()), (mode & 0o170_000 == 0o120_000, *length), "{}", file.display());
        assert!(held.is_symlink() || held.permissions().mode() & 0o777 == mode & 0o777, "{}", file.display());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn ac225c_its_entry_in_the_menu_starts_it_and_it_starts_the_pinax_that_wrote_it() {
    let s = sandbox().with_hc().with_curl();
    let pinax = s.home_dir("a folder").join("pinax");
    fs::copy(bin(), &pinax).expect("a Pinax of its own");
    s.at_a_terminal(&pinax, &["setup"], &TO_THE_APP_ALONE).ok();
    let entry = at(&s, ENTRY.expect("on Linux"));
    assert!(entry.is_file(), "an entry in the menu: {:?}", of_the_app(&s));
    let entry = text(&entry);
    let value = |key: &str| {
        let line = entry.lines().find_map(|line| line.strip_prefix(&format!("{key}=")));
        line.unwrap_or_else(|| panic!("no {key} in {entry}")).to_owned()
    };
    assert_eq!(
        (value("Name"), value("Type"), value("StartupWMClass")),
        ("Pinax".into(), "Application".into(), "pinax".into())
    );
    let words = shlex::split(&value("Exec")).expect("its words");
    let program = shown(&s, &format!("{APP}/{PROGRAM}"));
    assert_eq!(words, [program], "with no argument, so none that takes its sandbox away");
    assert!(Path::new(&value("Icon")).starts_with(at(&s, APP)) && Path::new(&value("Icon")).is_file(), "{entry}");

    fs::write(&pinax, "#!/bin/sh\necho 'the one that wrote it' >&2\nexit 1\n").expect("another in its place");
    let desk = s.desk_of(at(&s, APP).join(RESOURCES).join("app"));
    let mut app = desk.opens();
    app.offers("heading", "Pinax did not start");
    app.shows("the one that wrote it");
    app.closes();
}

#[test]
fn ac225d_run_again_it_brings_the_app_up_to_date_and_fetches_only_another_electron() {
    let s = sandbox().with_hc().with_curl();
    s.pinax_at_a_terminal(&["setup"], &["yes", "yes", "yes"]).ok();
    assert_eq!(s.curl().asked().len(), 1);
    let written = as_it_stands(&s);
    let run = s.pinax(&["setup"]).ok();
    let said = lines_of_the_app(&run.stdout).join("\n");
    assert!(said.contains("nothing to change") && said.contains(&shown(&s, APP)), "{}", run.stdout);
    assert_eq!(as_it_stands(&s), written);

    let older = |file: PathBuf| fs::write(&file, text(&file) + " ").expect("what an older Pinax wrote");
    let app = at(&s, APP).join(RESOURCES).join("app");
    let is_mended = |args: &[&str], answers: &[&str], fetched: usize| {
        let run = if answers.is_empty() { s.pinax(args) } else { s.pinax_at_a_terminal(args, answers) }.ok();
        let said = lines_of_the_app(&run.stdout).join("\n");
        assert!(said.contains("brought up to date"), "{}", run.stdout);
        assert_eq!(as_it_stands(&s), written);
        assert_eq!(s.curl().asked().len(), fetched, "{:?}", s.curl().asked());
        run
    };
    for file in [app.join("main.js"), app.join("package.json")].into_iter().chain(ENTRY.map(|entry| at(&s, entry))) {
        older(file);
        is_mended(&["setup", "--yes"], &[], 1);
    }
    older(app.join("main.js"));
    let held = as_it_stands(&s);
    let run = s.pinax(&["setup"]).code(2);
    assert!(run.stderr.contains("--yes") && run.stdout.contains(&shown(&s, APP)), "{}{}", run.stdout, run.stderr);
    assert_eq!(as_it_stands(&s), held, "with no terminal to ask on nothing changes");
    let run = is_mended(&["setup"], &["yes"], 1);
    assert!(run.stdout.contains("Bring the Pinax app up to date? [y/N]"), "nothing is downloaded: {}", run.stdout);

    s.has_the_app_of_another_electron();
    let held = as_it_stands(&s);
    s.curl().is_offline();
    let run = s.pinax(&["setup", "--yes"]).code(1);
    assert!(lines_of_the_app(&run.stderr).join("\n").contains("Could not resolve host"), "{}", run.stderr);
    assert_eq!(as_it_stands(&s), held, "the one that is there stays, whole");
    s.curl().is_online_again();
    s.curl().hands_the_archive_with_a_byte_more();
    let run = s.pinax(&["setup", "--yes"]).code(1);
    assert!(lines_of_the_app(&run.stderr).join("\n").contains("SHA-256"), "{}", run.stderr);
    assert_eq!(as_it_stands(&s), held, "nor does what is refused take its place");
    s.curl().hands_the_archive();
    is_mended(&["setup", "--yes"], &[], 4);
}

#[test]
fn ac225d_remove_takes_away_all_of_the_app_and_says_so() {
    let s = sandbox().with_hc().with_curl();
    let kept = s.home_dir(".local/share/applications").join("another.desktop");
    fs::write(&kept, "another's").expect("an entry of another program");
    let before = s.files_but_hc_s();
    s.pinax_at_a_terminal(&["setup"], &TO_THE_APP_ALONE).ok();
    fs::write(s.home_dir(WINDOW).join("window.json"), "{}").expect("where its window was");
    let run = s.pinax_at_a_terminal(&["setup", "--remove"], &["no"]).ok();
    assert!(run.stdout.contains(TAKES_THE_APP), "{}", run.stdout);
    let run = s.pinax(&["setup", "--remove"]).code(2);
    assert!(run.stderr.contains("--remove --yes"), "{}", run.stderr);
    let is_there = at(&s, APP).join(PROGRAM).is_file() && ENTRY.is_none_or(|entry| at(&s, entry).is_file());
    assert!(is_there, "neither a no nor no terminal takes it: {}", run.stdout);
    let run = s.pinax_at_a_terminal(&["setup", "--remove"], &["yes"]).ok();
    let said = run.stdout.rsplit(QUESTION).next().expect("what came of it");
    for path in [APP, WINDOW].into_iter().chain(ENTRY) {
        let says = |line: &&str| line.contains(&shown(&s, path)) && line.contains("taken away");
        assert!(lines_of_the_app(said.trim_start()).iter().any(says), "{path}: {}", run.stdout);
        assert!(!at(&s, path).exists(), "{path}");
    }
    assert_eq!(s.files_but_hc_s(), before);
    let run = s.pinax(&["setup", "--remove"]).ok();
    assert!(run.stdout.contains("nothing of pinax setup's is there"), "{}", run.stdout);
}

#[test]
fn ac225d_an_entry_or_a_folder_of_the_app_s_name_that_setup_did_not_write_is_left_and_named() {
    let folder = format!("{APP}/mine");
    for (file, named) in ENTRY.map(|entry| (entry, entry)).into_iter().chain([(folder.as_str(), APP)]) {
        let s = sandbox().with_hc().with_curl();
        let file = at(&s, file);
        fs::create_dir_all(file.parent().expect("its folder")).expect("its folder");
        fs::write(&file, "of the person's own").expect("a file of the person's");
        let of_it = |run: &str| {
            lines_of_the_app(run).iter().any(|line| line.contains(&shown(&s, named)) && line.contains("did not write"))
        };
        let run = s.pinax_at_a_terminal(&["setup"], &["yes", "yes"]).code(1);
        assert!(of_it(&run.stderr) && !run.stdout.contains(ADDS_THE_APP), "{}{}", run.stdout, run.stderr);
        let run = s.pinax(&["setup", "--remove", "--yes"]).code(1);
        assert!(of_it(&run.stderr), "{}", run.stderr);
        assert_eq!((text(&file).as_str(), s.curl().asked()), ("of the person's own", vec![]));
    }
}

#[test]
fn ac257a_yes_and_app_add_the_app_with_no_question_and_no_terminal_as_a_yes_to_its_question_does() {
    let s = sandbox().with_curl();
    let run = s.pinax(&["setup", "--yes", "--app"]).ok();
    assert!(!run.stdout.contains(QUESTION), "{}", run.stdout);
    is_connected(&s, CLAUDE);
    assert!(s.timers().running().is_some());
    let by_a_yes = sandbox().with_hc().with_curl();
    by_a_yes.pinax_at_a_terminal(&["setup"], &["yes", "yes", "yes"]).ok();
    assert!(at(&s, APP).join(PROGRAM).is_file(), "{}", run.stdout);
    assert_eq!(of_the_app(&s), of_the_app(&by_a_yes));

    let written = as_it_stands(&s);
    let run = s.pinax(&["setup", "--yes", "--app"]).ok();
    assert!(lines_of_the_app(&run.stdout).join("\n").contains("nothing to change"), "{}", run.stdout);
    assert_eq!((as_it_stands(&s), s.curl().asked().len()), (written, 1));
}

#[test]
fn ac257a_yes_without_app_leaves_it_out_and_names_the_option_that_adds_it() {
    let s = sandbox().with_curl();
    let run = s.pinax(&["setup", "--yes"]).ok();
    let said = lines_of_the_app(&run.stdout);
    assert!(said.len() == 1 && said[0].contains("not added") && said[0].contains("`--app`"), "{}", run.stdout);
    assert_eq!((of_the_app(&s), s.curl().asked()), (vec![], vec![]));
}

#[test]
fn ac257a_with_no_terminal_and_no_yes_app_changes_nothing_and_what_would_do_it_is_said_whole() {
    let s = sandbox().with_curl();
    let before = s.files_of_home();
    let run = s.pinax(&["setup", "--app", "--no-reminders"]).code(2);
    assert!(lines_of_the_app(&run.stdout).iter().any(|line| line.contains("would be written")), "{}", run.stdout);
    assert!(run.stderr.contains("`pinax setup --yes --app --no-reminders`"), "{}", run.stderr);
    assert_eq!((s.files_of_home(), s.curl().asked()), (before, vec![]));

    s.pinax(&["setup", "--yes"]).ok();
    s.pinax(&["setup", "--app"]).ok();
    assert!(
        at(&s, APP).join(PROGRAM).is_file(),
        "with its answer given and nothing else to ask, no terminal is needed"
    );
}

#[test]
fn ac257a_where_home_manager_has_it_in_hand_app_changes_nothing_and_says_what_does_it_there() {
    let s = sandbox().with_curl();
    by_home_manager(&s, CLAUDE);
    let run = s.pinax(&["setup", "--yes", "--app"]).code(1);
    let said = lines_of_the_app(&run.stderr).join("\n");
    assert!(said.contains("Home Manager") && said.contains("`programs.pinax.app.enable = true`"), "{}", run.stderr);
    assert_eq!((of_the_app(&s), s.curl().asked()), (vec![], vec![]));
    is_connected(&s, ANTIGRAVITY);

    let s = sandbox().with_curl();
    s.pinax(&["setup", "--yes"]).ok();
    for file in reminders_files(&s) {
        fs::write(&file, text(&file).replace("pinax setup", "Home Manager")).expect("Home Manager's unit");
    }
    let run = s.pinax(&["setup", "--yes", "--app", "--no-reminders"]).code(1);
    assert!(run.stderr.contains("`programs.pinax.app.enable = true`"), "by its timer alone: {}", run.stderr);
    assert_eq!((of_the_app(&s), s.curl().asked()), (vec![], vec![]));
}

const LEAVES_THE_REMINDERS: &str = "reminders: left as they are";

#[test]
fn ac257b_no_reminders_leaves_them_as_they_are_says_so_and_does_the_rest() {
    let s = sandbox();
    let sets_up = || {
        let run = s.pinax(&["setup", "--yes", "--no-reminders"]).ok();
        let said: Vec<_> = run.stdout.lines().filter(|line| line.starts_with("reminders: ")).collect();
        assert!(said.len() == 1 && said[0].starts_with(LEAVES_THE_REMINDERS), "{}", run.stdout);
        assert!(!run.stderr.contains("reminders"), "{}", run.stderr);
    };
    sets_up();
    assert_eq!((are_written(&s), s.timers().running()), (vec![false], None), "not started");
    is_connected(&s, CLAUDE);

    s.pinax(&["setup", "--yes"]).ok();
    let file = &reminders_files(&s)[0];
    fs::write(file, text(file).replace("15", "20")).expect("what an older Pinax wrote");
    fs::remove_dir_all(at(&s, CLAUDE)).expect("the agent's folder is gone");
    let stands = || (reminders_files(&s).iter().map(|file| text(file)).collect::<Vec<_>>(), s.timers().running());
    let before = stands();
    assert!(before.1.is_some());
    sets_up();
    assert_eq!(stands(), before, "neither brought up to date nor taken away");
    is_connected(&s, CLAUDE);

    s.timers().is_silent();
    sets_up();
}

#[test]
fn ac257c_at_a_terminal_each_answers_its_own_question_and_the_others_are_asked() {
    let (agents, reminders) = ("Write this?", "Start the reminders?");
    let cases: [(&[&str], &[&str]); 3] = [
        (&["setup", "--app"], &[agents, reminders]),
        (&["setup", "--no-reminders"], &[agents, ADDS_THE_APP]),
        (&["setup", "--app", "--no-reminders"], &[agents]),
    ];
    for (args, asked) in cases {
        let s = sandbox().with_hc().with_curl();
        let run = s.pinax_at_a_terminal(args, &vec!["yes"; asked.len()]).ok();
        assert_eq!(run.stdout.matches(QUESTION).count(), asked.len(), "{args:?}: {}", run.stdout);
        assert!(asked.iter().all(|question| run.stdout.contains(question)), "{args:?}: {}", run.stdout);
        assert!(at(&s, APP).join(PROGRAM).is_file(), "{args:?}: by its question or by the option: {}", run.stdout);
        let is_left = args.contains(&"--no-reminders");
        assert_eq!(s.timers().running().is_none(), is_left, "{args:?}");
        assert_eq!(run.stdout.contains(LEAVES_THE_REMINDERS), is_left, "{args:?}: {}", run.stdout);
        is_connected(&s, CLAUDE);
    }
}

#[test]
fn ac257c_app_answers_whether_to_bring_it_up_to_date_too() {
    let s = sandbox().with_hc().with_curl();
    s.pinax(&["setup", "--yes", "--app"]).ok();
    let file = at(&s, APP).join(RESOURCES).join("app/main.js");
    let written = text(&file);
    fs::write(&file, format!("{written} ")).expect("what an older Pinax wrote");
    let run = s.pinax_at_a_terminal(&["setup", "--app"], &["no"]).ok();
    assert!(!run.stdout.contains(QUESTION) && run.stdout.contains("brought up to date"), "{}", run.stdout);
    assert_eq!(text(&file), written);
}

#[test]
fn ac257c_with_remove_either_is_a_usage_error() {
    let s = sandbox();
    s.pinax(&["setup", "--yes"]).ok();
    let before = (s.files_of_home(), s.timers().running());
    for option in ["--app", "--no-reminders"] {
        let run = s.pinax(&["setup", "--remove", "--yes", option]).code(2);
        let says = |words: &str| run.stderr.contains(words);
        assert!(says("cannot be used with") && says("--remove") && says(option), "{}", run.stderr);
        assert_eq!((s.files_of_home(), s.timers().running()), before, "{option}");
    }
}

const UPDATED: [&str; 3] = ["setup", "--updated-from", "0.6.0"];

fn is_of_an_older_pinax(s: &Sandbox) {
    let older = text(&manifest(s, CLAUDE)).replace(pinax_spec::store::VERSION, "0.6.0");
    fs::write(manifest(s, CLAUDE), older).expect("an older manifest");
    for file in reminders_files(s) {
        fs::write(&file, text(&file) + "\n").expect("what an older Pinax wrote");
    }
}

#[test]
fn ac270b_after_an_update_setup_writes_again_what_it_had_written_asks_nothing_and_adds_nothing() {
    let s = sandbox().with_curl();
    let before = s.files_of_home();
    let run = s.pinax(&UPDATED).ok();
    assert_eq!(run.stdout, "nothing of pinax setup's is there\n", "and no question");
    let others = |s: &Sandbox| files_but(s, &[".local/state/pinax"]);
    let was: Vec<_> = before.keys().filter(|path| !path.starts_with(".local")).cloned().collect();
    let is: Vec<_> = s.files_of_home().into_keys().filter(|path| !path.starts_with(".local")).collect();
    assert_eq!(is, was, "nothing is added");

    s.pinax(&["setup", "--yes", "--app"]).ok();
    fs::remove_dir_all(at(&s, ANTIGRAVITY)).expect("one that is not there");
    let reminders = || reminders_files(&s).iter().map(|file| text(file)).collect::<Vec<_>>();
    let (written, reminded) = (others(&s), reminders());
    is_of_an_older_pinax(&s);
    assert_ne!(reminders(), reminded);
    fs::write(at(&s, APP).join(RESOURCES).join("app/main.js"), "older").expect("an older app");
    let asked = s.curl().asked().len();
    let run = s.typing(&UPDATED, &[]).ok().run;
    assert!(!run.stdout.contains(QUESTION), "{}", run.stdout);
    assert_eq!(run.stdout.matches("brought up to date").count(), 3, "{}", run.stdout);
    assert_eq!(others(&s), written, "as `pinax setup` writes it, and Antigravity's is not added");
    assert_eq!(reminders(), reminded, "the reminders' files too");
    assert_eq!(s.curl().asked().len(), asked, "Electron is the one that is there");
}

#[test]
fn ac270b_after_an_update_what_home_manager_and_another_wrote_and_a_timer_stopped_by_hand_are_left() {
    let s = sandbox();
    s.pinax(&["setup", "--yes"]).ok();
    by_home_manager(&s, CLAUDE);
    by_hand(&s, ANTIGRAVITY);
    s.timers().is_stopped_by_hand();
    let before = files_but(&s, &[".local/state/pinax"]);
    let run = s.pinax(&UPDATED).ok();
    assert_eq!((files_but(&s, &[".local/state/pinax"]), s.timers().running()), (before, None), "{}", run.stdout);
}

#[test]
fn ac270e_after_an_update_a_part_that_cannot_be_brought_along_is_said_with_why_and_the_rest_is_done() {
    let s = sandbox();
    s.pinax(&["setup", "--yes"]).ok();
    is_of_an_older_pinax(&s);
    s.timers().is_silent();
    let run = s.pinax(&UPDATED).code(1);
    assert!(named(&run.stderr, &s) && run.stderr.contains("left out"), "{}", run.stderr);
    assert_eq!(parsed(&manifest(&s, CLAUDE))["version"], pinax_spec::store::VERSION);
}

#[test]
fn ac270b_updated_from_is_given_a_version_and_goes_with_no_other_option() {
    let s = sandbox();
    for more in ["--yes", "--app", "--no-reminders", "--remove"] {
        let run = s.pinax(&[&UPDATED[..], &[more]].concat()).code(2);
        assert!(run.stderr.contains("cannot be used with"), "{more}: {}", run.stderr);
    }
    let run = s.pinax(&["setup", "--updated-from", "soon"]).code(2);
    assert!(run.stderr.contains("invalid value 'soon'"), "{}", run.stderr);
}

const THE_INPUTS_WERE_OF: [(&str, u64); 3] =
    [("crane", 1797626930), ("home-manager", 1798379587), ("nixpkgs", 1798352418)];

#[test]
fn ac278e_the_flake_s_inputs_are_newer_than_they_were_and_what_follows_them_is_at_its_version() {
    let lock = parsed(&checkout().join("flake.lock"));
    for (input, was) in THE_INPUTS_WERE_OF {
        let of = lock["nodes"][input]["locked"]["lastModified"].as_u64().expect("when it was written");
        assert!(of > was, "{input} is brought up to date: {of}");
    }
    let place = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} (run through scripts/dev)"));
    let electron = parsed(&checkout().join("app/setup/electron.json"))["version"].as_str().expect("one").to_owned();
    if cfg!(target_os = "linux") {
        let of_the_flake = place("PINAX_ELECTRON");
        assert!(of_the_flake.contains(&format!("-electron-{electron}/")), "{electron}, not {of_the_flake}");
    }
    let driver = parsed(&checkout().join("web/node_modules/playwright-core/browsers.json"));
    let headless = driver["browsers"].as_array().expect("browsers").iter();
    let headless = headless.clone().find(|one| one["name"] == "chromium-headless-shell").expect("the one tests open");
    let revision = headless["revision"].as_str().expect("its revision");
    let browser = Path::new(&place("PINAX_BROWSERS")).join(format!("chromium_headless_shell-{revision}"));
    assert!(browser.exists(), "the driver is for the flake's browser: {}", browser.display());
}
