//! The procedures the shipped manual gives an agent, run exactly as written from the store's own
//! `.agents/rules/encryption.md` (brain's test_slow_procedures).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use pinax_spec::{CRYPT_HEADER, Run, Sandbox};

const G6: &str = "commit messages are generated: run `pinax commit` without -m; the narrative goes in --log";

const CANNOT_MERGE: &str = "changed here and on the remote, and git cannot merge encrypted files.\nFollow \"Two \
                            machines changed the same file\" in the manual (.agents/rules/encryption.md), then push.";

fn path(p: &Path) -> &str {
    p.to_str().expect("UTF-8")
}

fn blocks(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if line != "```sh" {
            continue;
        }
        let body: Vec<&str> = lines.by_ref().take_while(|l| *l != "```").collect();
        let tag = body.first().and_then(|l| l.strip_prefix("# ")).unwrap_or_else(|| panic!("a block without a tag"));
        let script = body.iter().map(|l| format!("{l}\n")).collect::<String>();
        assert!(out.insert(tag.to_owned(), script).is_none(), "two blocks tagged {tag}");
    }
    out
}

struct Two {
    s: Sandbox,
    a: PathBuf,
    b: PathBuf,
    remote: PathBuf,
    branch: &'static str,
    blocks: BTreeMap<String, String>,
}

impl Two {
    fn new(branch: &'static str) -> Two {
        let s = Sandbox::new();
        let (a, b, remote) = (s.store(), s.root().join("b"), s.root().join("remote.git"));
        s.initialised_store().ok();
        s.write_local(&format!(
            "[stores.\"{}\".hooks]\nwarm = \"off\"\n\n[stores.\"{}\".hooks]\nwarm = \"off\"\n",
            a.display(),
            b.display()
        ));
        s.git(&["config", "pinax.fixedClockCommits", "true"]).set_up();
        let blocks = blocks(&s.read(".agents/rules/encryption.md"));
        let two = Two { s, a, b, remote, branch, blocks };
        let first = two.block_on(&two.a.clone(), "first", None);
        assert_eq!(first.code, 0, "first: {}{}", first.stdout, first.stderr);
        let s = &two.s;
        if branch != "main" {
            s.git(&["branch", "-m", branch]).set_up();
        }
        s.git_in(s.root(), &["init", "-q", "--bare", path(&two.remote)]).set_up();
        s.git_in(&two.remote, &["symbolic-ref", "HEAD", &format!("refs/heads/{branch}")]).set_up();
        s.git(&["remote", "add", "origin", path(&two.remote)]).set_up();
        // The remote's starting point: no pre-push gate (it has its own tests).
        s.git(&["push", "-q", "--no-verify", "-u", "origin", branch]).set_up();
        let key = s.export_key_at(&two.a, "a");
        s.pinax(&["clone", path(&two.remote), path(&two.b), "--key-file", path(&key)]).ok();
        s.git_in(&two.b, &["config", "pinax.fixedClockCommits", "true"]).set_up();
        two
    }

    #[track_caller]
    fn pinax(&self, store: &Path, args: &[&str]) -> Run {
        self.s.pinax_env(&[("PINAX_DIR", path(store))], args).ok()
    }

    fn git(&self, dir: &Path, args: &[&str]) -> Run {
        self.s.git_in(dir, args)
    }

    fn remote_head(&self) -> String {
        self.git(&self.remote, &["rev-parse", self.branch]).ok().stdout.trim().to_owned()
    }

    fn head(&self, store: &Path) -> String {
        self.git(store, &["rev-parse", "HEAD"]).ok().stdout.trim().to_owned()
    }

    #[track_caller]
    fn page_on(&self, store: &Path, slug: &str, entry: &str) -> Run {
        self.pinax(store, &["new", "project", slug, "--status", "active"]);
        self.pinax(store, &["commit", "--log", &format!("{entry} — [[{slug}]]"), &format!("projects/{slug}.md")])
    }

    fn conflict(&self) {
        self.page_on(&self.a, "pa", "A entry");
        assert_eq!(self.remote_head(), self.head(&self.a), "A's commit is pushed");
        let run = self.page_on(&self.b, "pb", "B entry");
        assert!(run.stderr.contains("pinax: not pushed — "), "{}", run.stderr);
        assert!(run.stderr.contains(CANNOT_MERGE), "{}", run.stderr);
        assert_eq!(self.git(&self.b, &["status", "--porcelain"]).ok().stdout, "");
        assert!(!self.b.join(".git/rebase-merge").exists() && !self.b.join(".git/rebase-apply").exists());
        assert_ne!(self.remote_head(), self.head(&self.b));
    }

    fn block_on(&self, store: &Path, tag: &str, rel: Option<&str>) -> Run {
        let block = self.blocks.get(tag).unwrap_or_else(|| panic!("the manual has no block tagged {tag}"));
        let mut script = format!("STORE='{}'\n{block}", store.display());
        if let Some(rel) = rel {
            script = script.replace("<path>", rel);
        }
        self.s.shell(&script, &[("PINAX_DIR", path(store))])
    }

    fn block(&self, tag: &str, rel: Option<&str>) -> Run {
        self.block_on(&self.b, tag, rel)
    }

    #[track_caller]
    fn sh_ok(&self, tag: &str, rel: Option<&str>) -> Run {
        let run = self.block(tag, rel);
        assert_eq!(run.code, 0, "{tag}: {}{}", run.stdout, run.stderr);
        run
    }

    fn stop_at_conflict(&self) -> Vec<String> {
        let run = self.block("rebase", None);
        assert_ne!(run.code, 0, "the rebase stops");
        let unmerged = self.git(&self.b, &["diff", "--name-only", "--diff-filter=U"]).ok().stdout;
        let mut paths: Vec<String> = unmerged.split_whitespace().map(str::to_owned).collect();
        paths.sort();
        assert!(!paths.is_empty());
        paths
    }

    fn resolve(&self, paths: &[String]) {
        for p in paths {
            self.sh_ok("sides", Some(p));
            let kind = if p == "log.md" || p.starts_with("log-archive/") {
                "log"
            } else if p == "index.md" {
                "generated"
            } else {
                "text"
            };
            self.sh_ok(kind, Some(p));
            if kind == "log" {
                assert_eq!(self.sh_ok("lost", Some(p)).stdout, "", "a line was lost");
            }
            self.sh_ok("stage", Some(p));
        }
        for tag in ["clean", "commit", "continue", "push"] {
            self.sh_ok(tag, None);
        }
    }

    fn assert_resolved(&self) {
        assert_eq!(self.remote_head(), self.head(&self.b));
        assert_eq!(self.git(&self.b, &["status", "--porcelain"]).ok().stdout, "");
        assert!(!self.b.join("tmp/merge").exists());
        self.pinax(&self.b, &["check"]);
    }

    fn read(&self, store: &Path, rel: &str) -> String {
        std::fs::read_to_string(store.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
    }
}

#[test]
fn the_steps_as_written_resolve_two_machines_changes_and_push() {
    let two = Two::new("trunk");
    two.conflict();
    let paths = two.stop_at_conflict();
    assert_eq!(paths, ["index.md", "log.md"], "new pages: the conflicted paths");

    two.sh_ok("sides", Some("log.md"));
    std::fs::copy(two.b.join("tmp/merge/2"), two.b.join("log.md")).expect("the remote's side kept alone");
    let lost = two.sh_ok("lost", Some("log.md"));
    assert!(lost.stdout.contains("B entry"), "{}", lost.stdout);
    assert!(!lost.stdout.contains("A entry"), "{}", lost.stdout);

    two.resolve(&paths);
    two.assert_resolved();
    let log = two.read(&two.b, "log.md");
    let (a, b) = (log.find("A entry").expect("A's entry"), log.find("B entry").expect("B's entry"));
    assert!(a < b, "{log}");
    for page in ["pa", "pb"] {
        assert!(two.b.join(format!("projects/{page}.md")).is_file(), "{page}");
    }
    assert_eq!(
        two.git(&two.b, &["log", "-2", "--format=%s"]).ok().stdout,
        "projects: 1 file, log\nprojects: 1 file, log\n"
    );
    assert_eq!(two.git(&two.b, &["symbolic-ref", "--short", "HEAD"]).ok().stdout, "trunk\n");

    // An add-add conflict: both machines create the same log-archive file.
    two.git(&two.a, &["pull", "-q", "--rebase", "origin", "trunk"]).ok();
    for (store, line, day) in [(&two.a, "a-only", 1), (&two.b, "b-only", 2)] {
        std::fs::create_dir_all(store.join("log-archive")).expect("the archive's directory");
        std::fs::write(
            store.join("log-archive/2026.md"),
            format!("# Log archive 2026\n\n- 2026-11-0{day} — {line} entry\n"),
        )
        .expect("an archive");
    }
    two.pinax(&two.a, &["commit", "log-archive/2026.md"]);
    let run = two.pinax(&two.b, &["commit", "log-archive/2026.md"]);
    assert!(run.stderr.contains("pinax: not pushed — log-archive/2026.md changed here"), "{}", run.stderr);
    let paths = two.stop_at_conflict();
    assert_eq!(paths, ["log-archive/2026.md"], "a new log-archive file: the paths");
    let stages = two.git(&two.b, &["ls-files", "-u"]).ok().stdout;
    assert_eq!(stages.matches(" 1\t").count(), 0, "an add-add conflict has no base: {stages}");
    two.resolve(&paths);
    two.assert_resolved();
    let text = two.read(&two.b, "log-archive/2026.md");
    assert!(text.contains("a-only entry") && text.contains("b-only entry"), "{text}");
}

#[test]
fn the_gate_refuses_a_marker_a_plaintext_stage_and_gits_own_message() {
    let two = Two::new("main");
    let mut last = None;
    for (store, who) in [(&two.a, "A"), (&two.b, "B")] {
        two.pinax(store, &["new", "project", "shared", "--status", "active"]);
        let page = store.join("projects/shared.md");
        let text = two.read(store, "projects/shared.md");
        std::fs::write(&page, format!("{text}{who} wrote this\n")).expect("the page");
        last = Some(two.pinax(store, &["commit", "--log", &format!("{who} entry — [[shared]]"), "projects/shared.md"]));
    }
    let run = last.expect("B's commit");
    assert!(run.stderr.contains("not pushed"), "{}", run.stderr);
    let paths = two.stop_at_conflict();
    assert_eq!(paths, ["log.md", "projects/shared.md"], "the conflicted paths");
    for p in &paths {
        two.sh_ok("sides", Some(p));
        if p == "projects/shared.md" {
            two.block("text", Some(p)); // leaves markers; its exit status counts them
        } else {
            two.sh_ok("log", Some(p));
        }
        two.sh_ok("stage", Some(p));
    }
    let shared = two.b.join("projects/shared.md");
    assert!(two.read(&two.b, "projects/shared.md").contains("<<<<<<<"));
    two.sh_ok("clean", None);

    let run = two.block("commit", None);
    assert_ne!(run.code, 0);
    assert!(run.stderr.contains("unresolved conflict markers"), "{}", run.stderr);

    let kept: String = two
        .read(&two.b, "projects/shared.md")
        .split_inclusive('\n')
        .filter(|l| !l.starts_with("<<<<<<<") && !l.starts_with("=======") && !l.starts_with(">>>>>>>"))
        .collect();
    std::fs::write(&shared, kept).expect("the page");
    two.git(&two.b, &["add", "projects/shared.md"]).ok();

    // log.md staged in plaintext is refused by G2 (--renormalize: `stage` added this very file, which git would skip
    // as unchanged).
    two.git(
        &two.b,
        &[
            "-c",
            "filter.git-crypt.clean=cat",
            "-c",
            "filter.git-crypt.required=false",
            "add",
            "--renormalize",
            "log.md",
        ],
    )
    .ok();
    let staged = two.s.git_bytes_in(&two.b, &["cat-file", "blob", ":log.md"]);
    assert!(!staged.starts_with(CRYPT_HEADER), "the bypass staged ciphertext");
    let run = two.git(&two.b, &["commit", "-q", "-C", "REBASE_HEAD"]).code(1);
    assert!(run.stderr.contains("log.md: staged in plaintext"), "{}", run.stderr);

    // git's own message is refused by G6 (--renormalize: the file is byte for byte what the bypass staged).
    two.git(&two.b, &["add", "--renormalize", "log.md"]).ok();
    let run = two.git(&two.b, &["commit", "--no-edit"]).code(1);
    assert!(run.stderr.contains(G6), "{}", run.stderr);
}
