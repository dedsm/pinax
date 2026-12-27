use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use pinax_spec::workload::{clean_store, project};
use pinax_spec::{Sandbox, WORKSPACES, bin, checkout, reminders_files};
use serde_json::{Value, json};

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
    let run = s.pinax_at_a_terminal(&["setup"], &["yess", "yess"]).ok();
    asks(&run.stdout, NOT_WRITTEN);
    assert_eq!(are_there(), [false, false]);
    let run = s.pinax_at_a_terminal(&["setup"], &["yes", "yes"]).ok();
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
    let run = s.pinax_at_a_terminal(&["setup"], &["no", "no"]).code(1);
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
    let run = s.pinax_at_a_terminal(&["setup"], &["no", "yes"]).ok();
    let folder = shown(&s, CLAUDE);
    let place = |words: &str| run.stdout.find(words).unwrap_or_else(|| panic!("no {words:?} in {}", run.stdout));
    let questions: Vec<usize> = run.stdout.match_indices(QUESTION).map(|(at, _)| at).collect();
    assert_eq!(questions.len(), 2, "{}", run.stdout);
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

    let run = s.pinax_at_a_terminal(&["setup"], &["yes", "no"]).ok();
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
