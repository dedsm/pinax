use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::{GITATTRIBUTES, Sandbox, SetUp};

pub const TASKS_BRANCH: &str = "pinax-tasks";

pub const TASKS: &str = "tasks";

pub fn task(uuid: &str, id: u32, tags: &[&str], project: &str) -> Value {
    serde_json::json!({
        "uuid": uuid, "id": id, "status": "pending", "summary": "a task", "notes": "",
        "tags": tags, "project": project, "priority": "P2",
        "created": "2026-12-04T10:00:00+01:00", "resolved": "0001-01-01T00:00:00Z",
        "due": "0001-01-01T00:00:00Z",
    })
}

fn kept_as(task: &Value) -> String {
    let text = |key: &str| task[key].as_str().filter(|held| !held.is_empty() && !held.starts_with("0001-"));
    let state = match text("status") {
        Some("active") => "started",
        Some("paused") => "stopped",
        _ => "open",
    };
    let mut lines = vec![format!("text = {}", task["summary"]), format!("state = \"{state}\"")];
    if task["tags"].as_array().is_some_and(|tags| !tags.is_empty()) {
        lines.push(format!("tags = {}", task["tags"]));
    }
    lines.extend(text("project").map(|project| format!("project = {project:?}")));
    lines.extend(text("due").map(|due| format!("due = {}", &due[..10])));
    lines.extend(text("created").map(|at| format!("created = {at}")));
    lines.extend(text("resolved").map(|at| format!("done = {at}")));
    lines.extend(text("notes").map(|notes| format!("notes = {notes:?}")));
    lines.extend(text("priority").map(|priority| format!("\n[fields]\npriority = {priority:?}")));
    lines.join("\n") + "\n"
}

impl Sandbox {
    pub fn tasks_folder(&self) -> PathBuf {
        self.tasks_folder_of(&self.store())
    }

    pub fn tasks_folder_of(&self, repository: &Path) -> PathBuf {
        repository.join(TASKS)
    }

    #[track_caller]
    fn keeps_tasks_at(&self, repository: &Path) -> PathBuf {
        self.encrypts_at(repository);
        self.tasks_folder_of(repository)
    }

    #[track_caller]
    fn encrypts_at(&self, repository: &Path) {
        if !repository.join(".git").exists() {
            self.git_init_at(repository);
            self.crypt(repository, &["init"]);
            self.filter_at(repository);
            fs::write(repository.join(".gitattributes"), GITATTRIBUTES).set_up("the store's attributes");
            self.git_in(repository, &["config", "pinax.fixedClockCommits", "true"]).set_up();
        }
    }

    #[track_caller]
    fn keep_these_at(&self, repository: &Path, sub: &str, tasks: &Value) {
        let folder = self.keeps_tasks_at(repository);
        let _ = fs::remove_dir_all(folder.join(sub));
        fs::create_dir_all(folder.join(sub)).set_up("the tasks' folder");
        for task in tasks.as_array().set_up("the tasks") {
            let id = task["uuid"].as_str().set_up("a task's permanent id");
            fs::write(folder.join(sub).join(format!("{id}.toml")), kept_as(task)).set_up("a task's file");
        }
        self.commits_tasks_at(repository);
    }

    #[track_caller]
    fn commits_tasks_at(&self, repository: &Path) {
        let changed = self.git_in(repository, &["status", "--porcelain", "-uall", "--", TASKS]).set_up().stdout;
        if changed.is_empty() {
            return;
        }
        self.git_in(repository, &["add", "-A", "--", TASKS]).set_up();
        let past = ["-c", "maintenance.auto=false", "-c", "core.hooksPath=/dev/null"];
        self.git_in(repository, &[&past[..], &["commit", "-q", "-m", "tasks: 1 file", "--", TASKS]].concat()).set_up();
    }

    #[track_caller]
    pub fn tasks(&self, json: &Value) {
        self.tasks_at(&self.store(), json);
    }

    #[track_caller]
    pub fn tasks_at(&self, repository: &Path, json: &Value) {
        self.keep_these_at(repository, "open", json);
    }

    #[track_caller]
    pub fn resolved(&self, json: &Value) {
        self.keep_these_at(&self.store(), "done", json);
    }

    #[track_caller]
    pub fn unreadable_task(&self) {
        let folder = self.keeps_tasks_at(&self.store());
        fs::create_dir_all(folder.join("open")).set_up("the open tasks' folder");
        fs::write(folder.join("open").join("broken.toml"), "text = \n").set_up("a broken task");
    }

    #[track_caller]
    pub fn readable_again(&self) {
        fs::remove_file(self.tasks_folder().join("open").join("broken.toml")).set_up("the broken task gone");
    }

    #[track_caller]
    pub fn keeps_task(&self, text: &str, tags: &[&str], created: &str) -> String {
        self.keeps_task_due(text, tags, created, None)
    }

    #[track_caller]
    pub fn keeps_task_due(&self, text: &str, tags: &[&str], created: &str, due: Option<&str>) -> String {
        let folder = self.keeps_tasks_at(&self.store());
        let held = walkdir::WalkDir::new(&folder).into_iter().flatten().filter(|e| e.path().extension().is_some());
        let uuid = format!("{:08x}-0000-4000-8000-000000000000", held.count() + 0xa0);
        let mut task = task(&uuid, 0, tags, "");
        task["summary"] = text.into();
        task["priority"] = "".into();
        task["created"] = format!("{created}T10:00:00Z").into();
        task["due"] = due.map(|due| format!("{due}T00:00:00Z")).unwrap_or_default().into();
        fs::create_dir_all(folder.join("open")).set_up("the open tasks' folder");
        fs::write(folder.join("open").join(format!("{uuid}.toml")), kept_as(&task)).set_up("a task's file");
        self.commits_tasks_at(&self.store());
        uuid
    }

    #[track_caller]
    pub fn keeps_task_file(&self, rel: &str, text: &str) {
        let folder = self.keeps_tasks_at(&self.store());
        let file = folder.join(rel);
        fs::create_dir_all(file.parent().set_up("a parent")).set_up("the task's folder");
        fs::write(file, text).set_up("a task's file");
        self.commits_tasks_at(&self.store());
    }

    #[track_caller]
    pub fn kept_task(&self, uuid: &str) -> Value {
        self.pinax(&["task", "show", uuid, "--json"]).ok().json()["task"].clone()
    }

    #[track_caller]
    pub fn task_is_open(&self, uuid: &str) -> bool {
        self.committed_tasks().contains(&format!("open/{uuid}.toml"))
    }

    #[track_caller]
    pub fn notes_by_hand(&self, uuid: &str) {
        let rel = format!("done/{uuid}.toml");
        let text = self.task_file(&rel);
        fs::write(self.tasks_folder().join(&rel), format!("notes = \"by hand\"\n{text}"))
            .set_up("the finished task's file");
        self.commits_tasks_at(&self.store());
    }

    #[track_caller]
    pub fn task_file(&self, rel: &str) -> String {
        fs::read_to_string(self.tasks_folder().join(rel)).unwrap_or_else(|why| panic!("no task's file {rel}: {why}"))
    }

    #[track_caller]
    pub fn committed_tasks(&self) -> Vec<String> {
        let files = self.git(&["ls-tree", "-r", "--name-only", &format!("HEAD:{TASKS}")]);
        files.stdout.lines().map(str::to_owned).collect()
    }

    #[track_caller]
    pub fn object(&self, id: &str) -> Vec<u8> {
        self.command(Path::new("git"), &self.store()).args(["cat-file", "blob", id]).output().set_up("an object").stdout
    }

    #[track_caller]
    pub fn task_commits(&self) -> Vec<String> {
        let log = self.git(&["log", "--format=%B%x1e", "--", TASKS]);
        if log.code != 0 {
            return Vec::new();
        }
        log.stdout.split('\u{1e}').map(|m| m.trim().to_owned()).filter(|m| !m.is_empty()).collect()
    }
}

impl Sandbox {
    #[track_caller]
    pub fn git_crypt_lock(&self) {
        self.crypt(&self.store(), &["lock"]);
    }
}

impl Sandbox {
    pub fn branch_folder_of(&self, repository: &Path) -> PathBuf {
        repository.join(".git").join("pinax").join(TASKS)
    }

    pub fn branch_folder(&self) -> PathBuf {
        self.branch_folder_of(&self.store())
    }

    #[track_caller]
    pub fn is_of_23(&self) {
        self.is_of_23_at(&self.store());
    }

    #[track_caller]
    fn is_of_23_at(&self, repository: &Path) {
        fs::write(repository.join(".pinax-version"), "23\n").set_up("the stamp of a store of before");
        self.git_in(repository, &["add", "--", ".pinax-version"]).set_up();
        let past = ["-c", "maintenance.auto=false", "-c", "core.hooksPath=/dev/null"];
        let commit = ["commit", "-q", "--allow-empty", "-m", "store: 1 file", "--", ".pinax-version"];
        self.git_in(repository, &[&past[..], &commit].concat()).set_up();
    }

    #[track_caller]
    pub fn keeps_on_the_branch(&self, files: &[(&str, Option<&str>)]) -> String {
        self.keeps_on_the_branch_of(&self.store(), files)
    }

    #[track_caller]
    pub fn keeps_on_the_branch_of(&self, repository: &Path, files: &[(&str, Option<&str>)]) -> String {
        let folder = self.branch_checked_out_at(repository);
        for (rel, text) in files {
            let file = folder.join(rel);
            fs::create_dir_all(file.parent().set_up("a parent")).set_up("the task's folder");
            match text {
                Some(text) => fs::write(file, text).set_up("a task's file"),
                None => fs::remove_file(file).set_up("a task's file gone"),
            }
        }
        self.git_in(&folder, &["add", "-A"]).set_up();
        let past = ["-c", "maintenance.auto=false", "-c", "core.hooksPath=/dev/null"];
        self.git_in(&folder, &[&past[..], &["commit", "-q", "-m", "tasks: 1 file"]].concat()).set_up();
        self.git_in(&folder, &["rev-parse", "HEAD"]).set_up().stdout.trim().to_owned()
    }

    #[track_caller]
    pub fn branch_checked_out_at(&self, repository: &Path) -> PathBuf {
        let folder = self.branch_folder_of(repository);
        if folder.exists() {
            return folder;
        }
        let at = folder.to_str().set_up("the folder's path is UTF-8");
        let of_origin = format!("refs/remotes/origin/{TASKS_BRANCH}");
        let is_there = |name: &str| self.git_in(repository, &["rev-parse", "-q", "--verify", name]).code == 0;
        let is_known = is_there(&of_origin);
        let of_it: &[&str] = if is_known {
            &["--no-checkout", "-b", TASKS_BRANCH, at, &of_origin]
        } else {
            &["--orphan", "-b", TASKS_BRANCH, at]
        };
        self.git_in(repository, &[&["worktree", "add", "-q"], of_it].concat()).set_up();
        let copy = self.installed_key(&folder);
        fs::create_dir_all(copy.parent().set_up("a parent")).set_up("the key's folder");
        fs::copy(self.installed_key(repository), copy).set_up("the key in the tasks' folder");
        if is_known {
            self.git_in(&folder, &["reset", "-q", "--hard"]).set_up();
        } else {
            fs::write(folder.join(".gitattributes"), GITATTRIBUTES).set_up("the tasks' attributes");
        }
        folder
    }
}
