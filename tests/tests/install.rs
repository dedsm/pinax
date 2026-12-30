use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use pinax_spec::release::{MACHINES, Release};
use pinax_spec::site::{page, yaml_read};
use pinax_spec::{APP, Run, Sandbox, checkout};
use serde_json::Value;

const BY_CURL: &str = "curl --proto '=https' --tlsv1.2 -LsSf https://github.com/dedsm/pinax/releases/latest/download/";

const BY_NIX: &str = "nix --extra-experimental-features \"nix-command flakes\" profile install";

const FRONT: &str = "index.mdx";

const FIRST_STORE: &str = "tutorials/your-first-store.mdx";

const SECOND_MACHINE: &str = "guides/use-a-second-machine.md";

const BEFORE: &str = "the pinax there was before\n";

#[track_caller]
fn put_one_before(s: &Sandbox) {
    let installed = s.installed();
    fs::create_dir_all(installed.parent().expect("its folder")).expect("its folder");
    let _ = fs::remove_file(&installed);
    fs::write(&installed, format!("#!/bin/sh\necho {BEFORE}")).expect("a pinax there before");
    fs::set_permissions(&installed, fs::Permissions::from_mode(0o755)).expect("a pinax that runs");
}

#[track_caller]
fn answers(s: &Sandbox) {
    let said = s.installed_pinax().run(&["--version"]).ok().stdout;
    assert_eq!(said, s.pinax(&["--version"]).ok().stdout, "the pinax of the release");
}

#[track_caller]
fn finds_pinax(s: &Sandbox, shell: &str, kind: &str) {
    let found = s.runner(shell).run(&[kind, "-c", "command -v pinax"]).ok();
    assert_eq!(found.stdout.trim(), s.installed().to_str().expect("UTF-8"), "{shell} {kind}:\n{}", found.stderr);
}

#[test]
fn ac194a_a_release_is_pinax_for_three_machines_each_with_its_sum_and_the_install_script() {
    let s = Sandbox::new();
    let plan = Release::planned(&s).dist(&["plan", "--output-format=json"]).stdout;
    let plan: Value = serde_json::from_str(&plan).expect("a plan");
    let files: Vec<&String> = plan["artifacts"].as_object().expect("its files").keys().collect();
    let mut expected = vec!["pinax-cli-installer.sh".to_owned(), "sha256.sum".to_owned()];
    for machine in MACHINES {
        let archive = format!("pinax-cli-{machine}.tar.gz");
        let inside = plan["artifacts"][&archive]["assets"].as_array().expect("what it holds");
        let programs: Vec<_> =
            inside.iter().filter(|one| one["kind"] == "executable").map(|one| &one["name"]).collect();
        assert_eq!(programs, ["pinax"], "{archive} holds one program");
        expected.extend([format!("{archive}.sha256"), archive]);
    }
    expected.sort();
    assert_eq!(files, expected.iter().collect::<Vec<_>>());
}

#[test]
fn ac194a_the_run_that_publishes_a_release_attests_all_of_it_before_it_is_seen() {
    let release = ".github/workflows/release.yml";
    assert!(checkout().join(release).is_file(), "expected the run that publishes a release, {release}");
    let host = yaml_read(release)["jobs"]["host"].clone();
    let mut steps = host["steps"].as_array().expect("the steps of the job that publishes").iter();
    let attests = |step: &&Value| step["uses"].as_str().is_some_and(|uses| uses.starts_with("actions/attest@"));
    let attested = steps.find(attests).expect("a step that attests what is published");
    assert_eq!(attested["with"]["subject-path"].as_str().map(str::trim), Some("artifacts/*"), "all of it");
    assert!(
        steps.any(|step| step["run"].as_str().is_some_and(|run| run.contains("--draft=false"))),
        "before it is seen"
    );
}

#[test]
fn ac194b_the_script_puts_pinax_in_the_home_and_a_new_shell_finds_it() {
    let s = Sandbox::new();
    let release = Release::built(&s);
    let run = release.install().ok();
    let said = format!("{}{}", run.stdout, run.stderr);
    assert!(!said.contains("checksum"), "the sum is held and looked at:\n{said}");
    let script = fs::read_to_string(release.installer()).expect("the script");
    let sums = script.lines().filter_map(|line| line.trim().strip_prefix("_checksum_value=\"")).collect::<Vec<_>>();
    assert_eq!(sums.iter().filter(|sum| sum.len() == 65).count(), MACHINES.len(), "a sum for each machine: {sums:?}");
    answers(&s);
    let beside = fs::read_dir(s.home().join(".local/bin")).expect("the folder").count();
    assert_eq!(beside, 1, "pinax alone is put there: {:?}", s.files_of_home().keys());
    finds_pinax(&s, "bash", "-l");
    finds_pinax(&s, "zsh", "-i");

    fs::remove_dir_all(s.home()).expect("the home taken away");
    fs::create_dir_all(s.home()).expect("another home");
    fs::write(s.home().join(".bashrc"), "alias ll='ls -l'").expect("a shell's settings");
    fs::write(s.home().join(".bash_profile"), "export EDITOR=vi\n").expect("a shell's settings");
    release.install().ok();
    finds_pinax(&s, "bash", "-l");
    finds_pinax(&s, "bash", "-i");
    let settings = s.files_of_home();
    release.install().ok();
    assert_eq!(s.files_of_home(), settings, "an update adds nothing to a shell's settings");
}

#[test]
fn ac194b_a_file_whose_sum_is_not_the_one_the_script_holds_is_refused_and_what_was_there_stays() {
    let s = Sandbox::new();
    let release = Release::built(&s);
    put_one_before(&s);
    let before = s.files_of_home();
    let archive = release.archive();
    let mut changed = fs::read(&archive).expect("the archive");
    changed.push(b'\n');
    fs::write(&archive, changed).expect("another archive");
    let run = release.install().code(1);
    assert!(run.stderr.contains("checksum mismatch"), "{}", run.stderr);
    assert_eq!(s.files_of_home(), before);
    assert_eq!(s.installed_pinax().run(&[]).ok().stdout, BEFORE);
}

#[test]
fn ac194b_run_again_it_replaces_pinax_and_a_store_made_before_goes_on_with_its_hooks() {
    let s = Sandbox::new();
    let release = Release::built(&s);
    release.install().ok();
    s.installed_pinax().run(&["init", "--no-gpg"]).ok();
    s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    let all = s.git(&["ls-files", "-z", "--cached", "--others", "--exclude-standard"]).ok().stdout;
    s.installed_pinax().input(all.as_bytes()).run(&["commit", "--paths-from-stdin"]).ok();
    s.bare_remote();

    put_one_before(&s);
    release.install().ok();
    answers(&s);
    s.installed_pinax().run(&["new", "goal", "half-marathon", "--title", "Run a half marathon"]).ok();
    s.installed_pinax().run(&["commit", "goals/half-marathon.md"]).ok();
    s.git(&["push", "-q", "origin", "main"]).ok();
    assert_eq!(s.remote_head(), s.git(&["rev-parse", "HEAD"]).ok().stdout.trim());

    fs::remove_file(s.installed()).expect("pinax taken away");
    s.git(&["commit", "-q", "--no-verify", "--allow-empty", "-m", "store: nothing"]).ok();
    let run = s.git(&["push", "-q", "origin", "main"]);
    assert_ne!(run.code, 0, "the store's hook is the installed pinax's");
}

#[track_caller]
fn says(of: &str, text: &str, all: &[&str]) {
    for one in all {
        assert!(text.contains(one), "{of} says {one:?}");
    }
}

#[test]
fn ac194d_the_pages_and_the_readme_give_the_line_what_it_needs_and_nix_as_the_other_way() {
    let readme = fs::read_to_string(checkout().join("README.md")).expect("the README");
    let (front, first) = (page(FRONT), page(FIRST_STORE));
    let line = format!("{BY_CURL}pinax-cli-installer.sh | sh\n");
    for (of, text) in [("the front page", &front), ("the first store", &first), ("the README", &readme)] {
        says(of, text, &[&line, BY_NIX, "xattr -d com.apple.quarantine", "in a browser"]);
        let (before, after) = text.split_once(&line).expect("the line");
        let before = &before[before.rfind("\n## ").expect("a part that installs")..];
        for program in ["git", "git-crypt", "curl"] {
            let named = |word: &str| word.trim_matches(['`', ',', '.', ';', ':', '(', ')']) == program;
            assert!(before.split_whitespace().any(named), "{of} says before the line that it needs {program}");
        }
        assert!(after.contains(BY_NIX), "{of} gives the line first and Nix as the other way");
    }
    says("the second machine", &page(SECOND_MACHINE), &[&line]);
}

const RELEASE: &str = ".github/workflows/release.yml";

const TRIAL: &str = ".github/workflows/release-trial.yml";

#[test]
fn ac204e_a_release_is_published_once_a_trial_of_each_of_its_programs_has_passed() {
    let release = yaml_read(RELEASE);
    let jobs = release["jobs"].as_object().expect("its jobs");
    let trial = |job: &Value| job["uses"].as_str().is_some_and(|uses| uses.ends_with(TRIAL));
    let host = &jobs["host"];
    let needs = host["needs"].as_array().expect("what the job that publishes needs");
    let condition = host["if"].as_str().expect("when it runs");
    let trials: Vec<_> = jobs.iter().filter(|(_, job)| trial(job)).collect();
    assert!(!trials.is_empty(), "a job that tries the release");
    for (name, job) in trials {
        assert!(needs.iter().any(|one| one == name.as_str()), "{needs:?}");
        assert!(condition.contains(&format!("needs.{name}.result == 'success'")), "{condition}");
        assert!(job.get("if").is_none() && job.get("continue-on-error").is_none(), "{name} is passed over by nothing");
        let waits = job["needs"].as_array().expect("what it waits for");
        assert_eq!(waits, &["plan", "build-local-artifacts"], "without which nothing is published either");
    }
    assert!(jobs["build-local-artifacts"]["strategy"]["matrix"].is_string(), "one job builds each program");

    let tried = yaml_read(TRIAL);
    let mut machines = Vec::new();
    for (name, job) in tried["jobs"].as_object().expect("the trials") {
        assert!(job.get("if").is_none() && job.get("continue-on-error").is_none(), "{name} is passed over by nothing");
        for step in job["steps"].as_array().expect("its steps") {
            assert!(step.get("if").is_none() && step.get("continue-on-error").is_none(), "{name}: {step}");
        }
        let each = job["strategy"]["matrix"]["include"].as_array().into_iter().flatten();
        for one in each {
            let runner = one["runner"].as_str().expect("where it runs");
            let machine = one["machine"].as_str().expect("the program it tries");
            let of = match runner {
                "ubuntu-22.04" => "x86_64-unknown-linux-gnu",
                "ubuntu-22.04-arm" => "aarch64-unknown-linux-gnu",
                mac if mac.starts_with("macos-") => "aarch64-apple-darwin",
                other => panic!("no machine of a release: {other}"),
            };
            assert_eq!(machine, of, "{runner}");
            assert_eq!(job["runs-on"], "${{ matrix.runner }}");
            let runs = |step: &Value| step["run"].as_str().is_some_and(|run| run.contains("scripts/release-trial"));
            assert!(job["steps"].as_array().expect("its steps").iter().any(runs), "{name} tries it");
            machines.push(machine.to_owned());
        }
    }
    machines.sort();
    machines.dedup();
    assert_eq!(machines, MACHINES, "each program is tried");
    let starts =
        |workflow: &Value| workflow["on"].as_object().expect("what starts it").keys().cloned().collect::<Vec<_>>();
    assert_eq!((starts(&release), starts(&tried)), (vec!["push".to_owned()], vec!["workflow_call".to_owned()]));
    assert!(release["on"]["push"].get("branches").is_none(), "a tag alone");
    for file in fs::read_dir(checkout().join(".github/workflows")).expect("the workflows") {
        let path = file.expect("a workflow").path();
        let calls = fs::read_to_string(&path).expect("a workflow").contains("/release-trial.yml");
        let tries = path.ends_with("release.yml") || path.ends_with("release-rehearsal.yml");
        assert_eq!(calls, tries, "{}: a release and its rehearsal alone call it", path.display());
    }
}

const REHEARSAL: &str = ".github/workflows/release-rehearsal.yml";

const NIGHTLY: &str = ".github/workflows/release-rehearsal-nightly.yml";

const FRESH: &str = "scripts/check.d/rehearsal";

const LOOP_CONFIG: &str = ".claude/skills/pinax/loop/config.json";

const INSTALLS: &str = "#!/bin/sh\necho \"$(basename \"$0\") ${DEBIAN_FRONTEND:-asks} $*\" >> \"$ASKED\"\n";

#[track_caller]
fn workflow(file: &str) -> Value {
    assert!(checkout().join(file).is_file(), "expected the workflow {file}");
    yaml_read(file)
}

#[test]
fn ac259a_no_trial_waits_for_an_answer_to_what_the_packages_of_a_system_ask() {
    let s = Sandbox::new();
    let programs = s.home_dir("programs");
    for program in ["apt-get", "dnf", "brew"] {
        fs::write(programs.join(program), INSTALLS).expect("a system's packages");
        fs::set_permissions(programs.join(program), fs::Permissions::from_mode(0o755)).expect("one that runs");
    }
    let path = format!("{}:{}", programs.display(), std::env::var("PATH").expect("PATH"));
    let trial = yaml_read(TRIAL);
    let jobs = trial["jobs"].as_object().expect("its jobs").values();
    let systems: Vec<&Value> =
        jobs.filter_map(|job| job["strategy"]["matrix"]["include"].as_array()).flatten().collect();
    assert!(systems.len() >= MACHINES.len(), "each system it is tried on");
    for system in systems {
        let name = system["system"].as_str().expect("its name");
        let asked = s.home().join("asked");
        let _ = fs::remove_file(&asked);
        let env = [("PATH", path.as_str()), ("ASKED", asked.to_str().expect("UTF-8"))];
        s.runner("bash").env(&env).run(&["-c", system["needs"].as_str().expect("what it installs")]).ok();
        let asked = fs::read_to_string(&asked).expect("what its packages were asked");
        let installs: Vec<&str> = asked.lines().filter(|line| line.contains(" install ")).collect();
        assert!(!installs.is_empty(), "{name}: {asked}");
        for line in installs {
            let yes = line.split(' ').any(|word| word == "-y" || word == "-yq");
            let quiet = match line.split(' ').next() {
                Some("apt-get") => yes && line.starts_with("apt-get noninteractive "),
                Some("dnf") => yes,
                _ => true,
            };
            assert!(quiet, "{name} is installed with no question: {line}");
        }
    }
}

#[test]
fn ac259b_a_rehearsal_builds_what_a_release_would_and_puts_it_through_the_same_trials() {
    let (release, rehearsal) = (workflow(RELEASE), workflow(REHEARSAL));
    for build in ["build-local-artifacts", "build-global-artifacts"] {
        for part in ["needs", "strategy", "runs-on", "container", "env", "steps"] {
            assert_eq!(rehearsal["jobs"][build][part], release["jobs"][build][part], "{build}: {part}");
        }
    }
    let has_a_matrix = "fromJson(needs.plan.outputs.val).ci.github.artifacts_matrix.include != null";
    let condition = rehearsal["jobs"]["build-local-artifacts"]["if"].as_str().expect("when it builds");
    let condition = condition.trim_start_matches("${{ ").trim_end_matches(" }}");
    assert_eq!(condition.trim_end_matches(" && true"), has_a_matrix, "it builds, whatever started it");
    assert!(rehearsal["jobs"]["build-global-artifacts"].get("if").is_none(), "and so does the rest");
    let trial = &rehearsal["jobs"]["custom-release-trial"];
    assert_eq!(trial["uses"], release["jobs"]["custom-release-trial"]["uses"], "the release's own trials");
    for part in ["needs", "with"] {
        assert_eq!(trial[part], release["jobs"]["custom-release-trial"][part], "{part}");
    }
    let outputs = rehearsal["jobs"]["plan"]["outputs"].as_object().expect("what the plan gives the others");
    assert_eq!(outputs["val"], release["jobs"]["plan"]["outputs"]["val"]);
    for tag in ["tag", "tag-flag"] {
        let never =
            outputs[tag].as_str().is_none_or(|said| said.starts_with("${{ false && ") && said.ends_with(" || '' }}"));
        assert!(never, "no tag is taken from what it is started on: {}", outputs[tag]);
    }
    assert!(trial.get("if").is_none() && trial.get("continue-on-error").is_none(), "passed over by nothing");
    let steps = rehearsal["jobs"]["plan"]["steps"].as_array().expect("the steps of the plan");
    let plan = steps.iter().find(|step| step["id"] == "plan").expect("the step that plans");
    let plan = plan["run"].as_str().expect("what it runs");
    assert!(plan.contains("'plan'") && !plan.contains("github.event"), "a plan, whatever started it: {plan}");
}

#[test]
fn ac259b_a_rehearsal_makes_no_tag_no_release_and_no_draft_and_has_no_leave_to() {
    let rehearsal = workflow(REHEARSAL);
    assert_eq!(rehearsal["permissions"], serde_json::json!({"contents": "read"}));
    for (name, job) in rehearsal["jobs"].as_object().expect("its jobs") {
        if let Some(leaves) = job.get("permissions") {
            let leaves = leaves.as_object().unwrap_or_else(|| panic!("{name} says each leave: {leaves}"));
            assert!(leaves.values().all(|leave| leave == "read"), "{name}: {leaves:?}");
        }
        assert!(job.get("secrets").is_none() && job.get("environment").is_none(), "{name} is given no secret");
        let said = job.to_string();
        let creates = "false && format('host --steps=create";
        assert_eq!(said.matches("--steps=create").count(), said.matches(creates).count(), "{name} hosts no release");
        for publishes in [
            "git push",
            "git tag",
            "gh api",
            "gh release",
            "--steps=upload",
            "--steps=release",
            "release-notes.yml",
            "actions/attest@",
        ] {
            assert!(!said.contains(publishes), "{name}: {publishes}");
        }
        let secrets = said.matches("secrets.").count();
        assert_eq!(secrets, said.matches("secrets.GITHUB_TOKEN").count(), "{name} has the run's own token alone");
    }
}

#[test]
fn ac259e_a_rehearsal_is_no_part_of_the_checks_main_requires() {
    let (rehearsal, ci) = (workflow(REHEARSAL), workflow(".github/workflows/ci.yml"));
    assert!(!ci.to_string().contains("rehearsal"), "no job of CI's calls it or waits for it");
    let named = |workflow: &Value| -> Vec<String> {
        let jobs = workflow["jobs"].as_object().expect("its jobs").iter();
        let name = |(id, job): (&String, &Value)| job["name"].as_str().unwrap_or(id).to_owned();
        jobs.map(name).map(|name| name.split(" (").next().expect("a name").to_owned()).collect()
    };
    let checks = named(&ci);
    for name in named(&rehearsal) {
        assert!(!checks.contains(&name), "{name} could be taken for a check of CI's: {checks:?}");
    }
}

#[test]
fn ac259b_a_rehearsal_out_of_step_with_the_release_is_refused_and_written_again_from_it() {
    assert!(checkout().join(FRESH).is_file(), "expected the check {FRESH}");
    let s = Sandbox::new();
    let tree = s.home_dir("tree");
    let copy = |file: &str| {
        fs::create_dir_all(tree.join(file).parent().expect("its folder")).expect("its folder");
        fs::copy(checkout().join(file), tree.join(file)).expect(file);
    };
    [RELEASE, REHEARSAL, LOOP_CONFIG].into_iter().for_each(copy);
    let check = |args: &[&str]| {
        let root = tree.to_str().expect("UTF-8");
        s.tool_in(&checkout().join(FRESH), &tree, &[args, &[root]].concat())
    };
    check(&[]).ok();
    let release = fs::read_to_string(tree.join(RELEASE)).expect("the release");
    let step = "      - name: Build artifacts\n";
    assert!(release.contains(step), "a step of the build");
    let changed = release.replace(step, &format!("      - run: echo first\n{step}"));
    fs::write(tree.join(RELEASE), changed).expect("a release built another way");
    let refused = check(&[]);
    assert_ne!(refused.code, 0, "{}", refused.stdout);
    assert!(refused.stderr.contains(REHEARSAL) && refused.stderr.contains("--write"), "{}", refused.stderr);
    check(&["--write"]).ok();
    let config = fs::read_to_string(tree.join(LOOP_CONFIG)).expect("what a landing waits by");
    let waits = "\"scripts/release-trial\",";
    assert!(config.contains(waits), "a file whose change waits for a rehearsal");
    fs::write(tree.join(LOOP_CONFIG), config.replacen(waits, "", 1)).expect("one that waits for less");
    assert_ne!(check(&[]).code, 0, "a landing waits for a rehearsal by the files that start one");
    fs::write(tree.join(LOOP_CONFIG), config).expect("as it was");
    let written = fs::read_to_string(tree.join(REHEARSAL)).expect("the rehearsal");
    assert!(written.contains(&format!("      - run: echo first\n{step}")), "{written}");
    check(&[]).ok();
    let publishes = format!("{release}\n  another-that-publishes:\n    runs-on: ubuntu-22.04\n");
    fs::write(tree.join(RELEASE), publishes).expect("a release with a job nobody has looked at");
    let refused = check(&["--write"]);
    assert_ne!(refused.code, 0, "{}", refused.stdout);
    assert!(refused.stderr.contains("another-that-publishes"), "{}", refused.stderr);
}

#[test]
fn ac259c_ac259g_it_is_asked_for_each_night_when_due_and_can_be_started_by_hand() {
    assert!(workflow(REHEARSAL)["on"].as_object().expect("what starts it").contains_key("workflow_dispatch"));
    let nightly = workflow(NIGHTLY);
    let on = nightly["on"].as_object().expect("what starts it");
    assert_eq!(on.keys().collect::<Vec<_>>(), ["schedule"]);
    let crons = on["schedule"].as_array().expect("when");
    let when: Vec<&str> = crons[0]["cron"].as_str().expect("when").split(' ').collect();
    assert_eq!((crons.len(), &when[2..]), (1, &["*", "*", "*"][..]), "once a day");
    assert!(when[..2].iter().all(|part| part.parse::<u8>().is_ok()), "once a day: {when:?}");
    assert_eq!(nightly["permissions"], serde_json::json!({"contents": "read", "actions": "write"}));
    let jobs = nightly["jobs"].as_object().expect("its jobs");
    assert_eq!(jobs.len(), 1);
    let job = jobs.values().next().expect("a job");
    let steps = job["steps"].as_array().expect("its steps");
    let runs = |what: &str| {
        let found = steps.iter().position(|step| step["run"].as_str().is_some_and(|run| run.contains(what)));
        found.unwrap_or_else(|| panic!("a step that runs {what}"))
    };
    let (asks, starts) = (runs("rehearsed.mjs due"), runs("gh workflow run"));
    assert!(asks < starts, "it is asked for once it is known to be due");
    let id = steps[asks]["id"].as_str().expect("the id of the step that asks");
    for step in [asks, starts] {
        let given = steps[step]["env"]["GH_TOKEN"].as_str().or(job["env"]["GH_TOKEN"].as_str());
        assert_eq!(given, Some("${{ github.token }}"), "gh asks nothing without it: {}", steps[step]);
    }
    assert_eq!(steps[starts]["if"], format!("steps.{id}.outputs.due == 'true'"));
    let file = REHEARSAL.rsplit('/').next().expect("its file");
    assert!(steps[starts]["run"].as_str().expect("what it runs").contains(file), "the rehearsal is what it starts");
    let with =
        steps.iter().find(|step| step["uses"].as_str().is_some_and(|uses| uses.starts_with("actions/checkout@")));
    let with = &with.expect("the checkout")["with"];
    assert_eq!((&with["ref"], &with["fetch-depth"]), (&"main".into(), &0.into()), "main, and what was rehearsed");
}

#[test]
fn ac259d_a_pull_request_that_changes_how_a_release_is_made_is_rehearsed_and_no_other() {
    let rehearsal = workflow(REHEARSAL);
    let on = rehearsal["on"].as_object().expect("what starts it");
    assert_eq!(on.keys().collect::<Vec<_>>(), ["pull_request", "workflow_dispatch"]);
    let paths = on["pull_request"]["paths"].as_array().expect("the files that ask for one");
    let asks = |file: &str| {
        paths.iter().map(|path| path.as_str().expect("a path")).any(|path| match path.strip_suffix("/**") {
            Some(folder) => file.starts_with(&format!("{folder}/")),
            None => path == file,
        })
    };
    let made = [
        "dist-workspace.toml",
        "scripts/release-trial",
        "scripts/release-again.mjs",
        ".github/build-setup.yml",
        ".github/tools.env",
        ".github/actions/node/action.yml",
        ".github/workflows/release-notes.yml",
        ".github/workflows/release-again.yml",
        RELEASE,
        TRIAL,
        REHEARSAL,
    ];
    for file in made {
        assert!(checkout().join(file).is_file(), "{file} is there");
        assert!(asks(file), "{file} is how a release is made: {paths:?}");
    }
    let of_the_release = ["Cargo.toml", "Cargo.lock", "CHANGELOG.md", ".github/release-please-manifest.json"];
    let others = ["crates/pinax-cli/src/main.rs", "nix/package.nix", "web/src/app.tsx", ".github/workflows/ci.yml"];
    for file in of_the_release.iter().chain(&others) {
        assert!(checkout().join(file).is_file(), "{file} is there");
        assert!(!asks(file), "{file} asks for none: {paths:?}");
    }
    for file in [&format!("site/src/content/docs/{FIRST_STORE}"), "changelog.d/0.7.0/ST1.new.md"] {
        assert!(!asks(file), "{file} asks for none: {paths:?}");
    }
}

#[track_caller]
fn tried(s: &Sandbox) -> Run {
    let from = Release::built(s).folder();
    let template = s.home_dir("every-new-repository");
    fs::write(template.join("config"), "[pinax]\n\tfixedClockCommits = true\n").expect("git's own template");
    let template = template.to_str().expect("UTF-8");
    s.runner("git").run(&["config", "--global", "init.templateDir", template]).ok();
    s.runner(checkout().join("scripts/release-trial")).run(&[from.to_str().expect("UTF-8")])
}

#[test]
fn ac204h_ac225f_the_trial_installs_a_release_with_the_app_uses_it_and_takes_it_off_with_nothing_left() {
    let s = Sandbox::new().with_timers().with_curl();
    let run = tried(&s).ok();
    assert!(!s.installed().exists() && s.store().join("pinax.toml").is_file(), "{}{}", run.stdout, run.stderr);
    assert_eq!(
        s.curl().asked().len(),
        2,
        "the app is added, by its question and by --app: {}{}",
        run.stdout,
        run.stderr
    );
    assert!(!s.home().join(APP).exists(), "and taken off");
}

#[cfg(target_os = "linux")]
#[test]
fn ac251a_the_trial_answers_each_question_of_setup_after_it_is_asked_and_the_app_is_added() {
    let s = Sandbox::new().with_timers_that_stop_and_watch_the_terminal().with_curl();
    let run = tried(&s);
    let said = format!("{}{}", run.stdout, run.stderr);
    assert_eq!(s.timers().typed_unasked(), Some(Vec::new()), "nothing is typed before a question: {said}");
    for question in ["Start the reminders? ", "Add the Pinax app to your menu? "] {
        assert_eq!(run.stdout.matches(question).count(), 1, "{question}: {said}");
    }
    assert_eq!(s.curl().asked().len(), 2, "the app is added, and again with no question: {said}");
    run.ok();
}

#[test]
fn ac257g_the_trial_adds_the_app_with_no_terminal_too_and_fails_when_that_does_not() {
    let in_a_container = Sandbox::new().with_timers().with_curl();
    in_a_container.timers().is_silent();
    in_a_container.curl().hands_the_archive_once();
    let run = tried(&in_a_container);
    assert_ne!(run.code, 0, "{}", run.stdout);
    let (by_a_yes, by_the_option) = run.stdout.split_once("release-trial: the app once more").expect("a second time");
    for (part, asked) in [(by_a_yes, 1), (by_the_option, 0)] {
        assert_eq!(part.matches("Add the Pinax app to your menu? ").count(), asked, "{}", run.stdout);
        assert_eq!(part.matches("app: fetching Electron").count(), 1, "{}", run.stdout);
    }
    let says = |line: &str| {
        line.starts_with("release-trial: pinax setup --yes --app") && line.contains("did not put the app in its place")
    };
    assert!(run.stderr.lines().any(says), "where no timer answers the app is looked for all the same: {}", run.stderr);
}

fn blames_the_yes(run: &Run) -> bool {
    let says = |line: &str| line.starts_with("release-trial: ") && line.contains("did not take the yes");
    run.stderr.lines().any(says)
}

#[cfg(target_os = "linux")]
#[test]
fn ac251b_the_trial_fails_and_says_so_when_setup_does_not_take_the_yes() {
    let s = Sandbox::new().with_timers_that_make_a_yes_the_end_of_the_input().with_curl();
    let run = tried(&s);
    assert_ne!(run.code, 0, "{}", run.stdout);
    assert!(run.stdout.contains("the app was not added"), "setup took no yes: {}{}", run.stdout, run.stderr);
    assert_eq!(s.curl().asked(), Vec::<String>::new(), "nothing was fetched");
    assert!(blames_the_yes(&run), "{}", run.stderr);
}

#[test]
fn ac225f_the_trial_fails_when_the_app_is_not_added() {
    let s = Sandbox::new().with_timers().with_curl();
    s.curl().is_offline();
    let run = tried(&s);
    assert_ne!(run.code, 0, "{}", run.stdout);
    assert!(
        run.stderr.lines().any(|line| line.starts_with("release-trial: ") && line.contains("app")),
        "{}",
        run.stderr
    );
    assert!(!blames_the_yes(&run), "it was taken, and the fetch failed: {}", run.stderr);
}

#[cfg(target_os = "linux")]
#[test]
fn ac225f_the_trial_fails_when_the_app_or_its_entry_in_the_menu_is_not_in_its_place() {
    let with_no_menu = Sandbox::new().with_timers().with_curl();
    fs::write(with_no_menu.home_dir(".local/share").join("applications"), "").expect("no folder for its entry");
    let s = Sandbox::new().with_timers().with_curl();
    let elsewhere = s.home_dir("elsewhere");
    let elsewhere = s.with_env("XDG_DATA_HOME", elsewhere.to_str().expect("UTF-8"));
    for (s, missing) in [(elsewhere, "pinax-app"), (with_no_menu, "pinax.desktop")] {
        let run = tried(&s);
        assert_eq!(s.curl().asked().len(), 1, "it was added: {}{}", run.stdout, run.stderr);
        assert_ne!(run.code, 0, "{}", run.stdout);
        let says = |line: &str| line.starts_with("release-trial: ") && line.contains(missing);
        assert!(run.stderr.lines().any(says), "{missing}: {}", run.stderr);
    }
}

#[test]
fn ac204h_the_trial_fails_when_something_is_left() {
    let s = Sandbox::new().with_curl();
    let leaves = s.root().join("systemctl");
    fs::write(&leaves, "#!/bin/sh\ntouch \"$HOME/left-behind\"\nmkdir -p \"$HOME/left-empty\"\n")
        .expect("a program that leaves a file");
    fs::set_permissions(&leaves, fs::Permissions::from_mode(0o755)).expect("one that runs");
    let leaves = leaves.to_str().expect("UTF-8").to_owned();
    let s = s.with_env("PINAX_SYSTEMCTL", &leaves).with_env("PINAX_LAUNCHCTL", &leaves);
    let run = tried(&s);
    assert_ne!(run.code, 0, "{}", run.stdout);
    assert!(run.stderr.contains("left-behind") && run.stderr.contains("left-empty"), "{}", run.stderr);
}

#[test]
fn a_step_that_may_be_passed_over_reads_no_json_in_its_environment_which_github_works_out_first() {
    let folder = ".github/workflows";
    let mut looked_at = 0;
    for file in fs::read_dir(checkout().join(folder)).expect("the workflows") {
        let file = format!("{folder}/{}", file.expect("a workflow").file_name().to_string_lossy());
        let workflow = yaml_read(&file);
        for step in
            workflow["jobs"].as_object().expect("its jobs").values().flat_map(|job| job["steps"].as_array()).flatten()
        {
            if step.get("if").is_some() {
                looked_at += 1;
                let env = step["env"].to_string().to_lowercase();
                assert!(!env.contains("fromjson("), "{file}: {}: {env}", step["name"]);
            }
        }
    }
    assert!(looked_at > 0, "steps that may be passed over");
}

#[test]
fn ac205d_a_release_that_ended_with_a_job_no_machine_took_is_asked_for_again_by_a_workflow_that_starts_when_it_ends() {
    let file = ".github/workflows/release-again.yml";
    assert!(checkout().join(file).is_file(), "a workflow asks again");
    let again = yaml_read(file);
    let on = &again["on"]["workflow_run"];
    assert_eq!(on["workflows"], serde_json::json!([yaml_read(RELEASE)["name"]]), "the release's run, by its name");
    assert_eq!(on["types"], serde_json::json!(["completed"]));
    for (leave, how) in [("contents", "read"), ("actions", "write"), ("checks", "read")] {
        assert_eq!(again["permissions"][leave], how, "{leave}");
    }
    let asks =
        |step: &&Value| step["run"].as_str().is_some_and(|run| run.starts_with("node scripts/release-again.mjs"));
    let mut found = again["jobs"]
        .as_object()
        .expect("its jobs")
        .values()
        .filter_map(|job| job["steps"].as_array().expect("its steps").iter().find(asks).map(|step| (job, step)));
    let (job, step) = found.next().expect("a step that asks again");
    let when = job["if"].as_str().expect("when it asks");
    let all: Vec<&str> = when.split(" && ").collect();
    assert!(all.contains(&"github.event.workflow_run.conclusion != 'success'") && !when.contains("||"), "{when}");
    assert!(all.contains(&"github.event.workflow_run.triggering_actor.login != 'github-actions[bot]'"), "{when}");
    assert!(!when.contains("run_attempt"), "an attempt a person starts is followed like the first: {when}");
    assert_eq!(step["run"], "node scripts/release-again.mjs \"$RUN\"");
    assert_eq!(step["env"]["RUN"], "${{ github.event.workflow_run.id }}", "the release's run, not its own");
    assert_eq!(step["env"]["GH_TOKEN"], "${{ github.token }}");
}
