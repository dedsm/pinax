use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use pinax_spec::long_log::{LIMIT, log_of};
use pinax_spec::{Run, Sandbox};

const CANNOT_MERGE: &str = "changed here and on the remote, and git cannot merge encrypted files.\nThe rebase was taken \
                            back (`git rebase --abort`), and your commit is kept here: say which pages, and leave it \
                            to a person.";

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
        let first = two.block_on(&two.a, "first", None);
        assert_eq!(first.code, 0, "first: {}{}", first.stdout, first.stderr);
        let s = &two.s;
        if branch != "main" {
            s.git(&["branch", "-m", branch]).set_up();
        }
        s.git_in(s.root(), &["init", "-q", "--bare", path(&two.remote)]).set_up();
        s.git_in(&two.remote, &["symbolic-ref", "HEAD", &format!("refs/heads/{branch}")]).set_up();
        s.git(&["remote", "add", "origin", path(&two.remote)]).set_up();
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

    fn block_on(&self, store: &Path, tag: &str, sha: Option<&str>) -> Run {
        let block = self.blocks.get(tag).unwrap_or_else(|| panic!("the manual has no block tagged {tag}"));
        let block = block.replace("<sha>", sha.unwrap_or("<sha>"));
        self.s.shell(&format!("STORE='{}'\n{block}", store.display()), &[("PINAX_DIR", path(store))])
    }

    fn read(&self, store: &Path, rel: &str) -> String {
        std::fs::read_to_string(store.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
    }
}

#[test]
fn ac162h_the_steps_as_written_undo_a_commit_and_the_undoing_is_pushed() {
    let two = Two::new("trunk");
    two.page_on(&two.a, "pa", "A entry");
    let before = two.read(&two.a, "projects/pa.md");
    std::fs::write(two.a.join("projects/pa.md"), format!("{before}\nWrong.\n")).expect("the page");
    two.pinax(&two.a, &["commit", "projects/pa.md"]);
    let wrong = two.head(&two.a);
    let run = two.block_on(&two.a, "undo", Some(&wrong)).ok();
    assert_eq!(two.read(&two.a, "projects/pa.md"), before, "{}", run.stderr);
    let subjects = two.git(&two.a, &["log", "-2", "--format=%s"]).ok().stdout;
    assert_eq!(subjects, "projects: 1 file\nprojects: 1 file\n");
    assert!(!two.git(&two.a, &["status"]).ok().stdout.contains("revert"), "the revert is over");
    assert_eq!(two.git(&two.a, &["status", "--porcelain"]).ok().stdout, "");
    assert_eq!(two.remote_head(), two.head(&two.a));
}

#[test]
fn ac212b_one_subject_of_a_round_is_taken_back_by_the_steps_as_written_and_a_later_one_stays() {
    let two = Two::new("trunk");
    two.page_on(&two.a, "pa", "A entry");
    two.page_on(&two.a, "pb", "B entry");
    let (pa, pb) = (two.read(&two.a, "projects/pa.md"), two.read(&two.a, "projects/pb.md"));
    let write = |rel: &str, text: String| std::fs::write(two.a.join(rel), text).expect("the page");
    write("projects/pa.md", format!("{pa}\nPut in order.\n"));
    write("projects/pa-child.md", pa.replace("title: ", "title: Child of "));
    two.pinax(&two.a, &["commit", "--checked", "--log", "one", "projects/pa.md", "projects/pa-child.md"]);
    let first = two.head(&two.a);
    write("projects/pb.md", format!("{pb}\nPut in order.\n"));
    two.pinax(&two.a, &["commit", "--checked", "--log", "two", "projects/pb.md"]);

    let run = two.block_on(&two.a, "take back an older one", Some(&first)).ok();
    assert_eq!(two.read(&two.a, "projects/pa.md"), pa, "{}", run.stderr);
    assert!(!two.a.join("projects/pa-child.md").exists(), "the page it made is gone");
    assert_eq!(two.read(&two.a, "projects/pb.md"), format!("{pb}\nPut in order.\n"), "the later subject stays");
    assert!(!two.read(&two.a, "index.md").contains("pa-child"), "the catalog is made again");
    let log = two.read(&two.a, "log.md");
    assert!(log.contains("— one\n") && log.contains("— two\n"), "what happened stays told: {log}");
    assert_eq!(two.git(&two.a, &["status", "--porcelain"]).ok().stdout, "");
    assert_eq!(two.remote_head(), two.head(&two.a));
}

#[test]
fn ac212b_a_subject_is_not_taken_back_over_an_uncommitted_edit_or_a_later_commit_of_the_same_page() {
    let two = Two::new("trunk");
    two.page_on(&two.a, "pa", "A entry");
    let put = |line: &str| {
        let text = format!("{}\n{line}\n", two.read(&two.a, "projects/pa.md"));
        std::fs::write(two.a.join("projects/pa.md"), text).expect("the page");
    };
    let commit = || two.pinax(&two.a, &["commit", "--checked", "--log", "one", "projects/pa.md"]);
    let stops = |first: &str, why: &str| {
        let of = || (two.head(&two.a), two.read(&two.a, "projects/pa.md"));
        let before = of();
        assert_ne!(two.block_on(&two.a, "take back an older one", Some(first)).code, 0, "{why}");
        assert_eq!(of(), before, "{why}: the store is as it was");
    };
    put("Put in order.");
    commit();
    let first = two.head(&two.a);
    put("Written since.");
    stops(&first, "an edit nobody committed");
    commit();
    stops(&first, "a later commit of the same page");
}

#[test]
fn ac162h_a_page_changed_on_two_machines_is_taken_back_named_and_left_to_a_person() {
    let two = Two::new("trunk");
    two.conflict();
    let (kept, sent) = (two.head(&two.b), two.remote_head());
    let run = two.git(&two.b, &["pull", "-q", "--rebase", "origin", "trunk"]);
    assert_ne!(run.code, 0, "the rebase stops");
    let run = two.block_on(&two.b, "abort", None).ok();
    assert_eq!(run.stdout, "index.md\nlog.md\n", "which pages");
    assert_eq!((two.head(&two.b), two.remote_head()), (kept, sent));
    assert_eq!(two.git(&two.b, &["status", "--porcelain"]).ok().stdout, "");
    assert!(!two.b.join(".git/rebase-merge").exists() && !two.b.join(".git/rebase-apply").exists());
    assert!(two.b.join("projects/pb.md").is_file() && !two.b.join("projects/pa.md").exists());
}

#[test]
fn ac255a_an_older_commit_that_archived_is_taken_back_by_the_steps_as_written_and_no_entry_is_lost() {
    let two = Two::new("trunk");
    two.page_on(&two.a, "pa", "A entry");
    let write = |rel: &str, text: String| std::fs::write(two.a.join(rel), text).expect("the file");
    write("log.md", log_of(LIMIT, "- 2025-12-29 — the oldest of all"));
    two.pinax(&two.a, &["commit", "log.md"]);
    let pa = two.read(&two.a, "projects/pa.md");
    write("projects/pa.md", format!("{pa}\nWrong.\n"));
    two.pinax(&two.a, &["commit", "--log", "one", "projects/pa.md"]);
    let first = two.head(&two.a);
    let archives = || ["2025", "2026"].map(|year| two.read(&two.a, &format!("log-archive/{year}.md")));
    let archived = archives();
    two.page_on(&two.a, "pb", "B entry");

    let run = two.block_on(&two.a, "take back an older one", Some(&first)).ok();
    assert_eq!(two.read(&two.a, "projects/pa.md"), pa, "{}", run.stderr);
    assert_eq!(archives(), archived, "what moved stays where it is");
    assert_eq!(two.git(&two.a, &["status", "--porcelain"]).ok().stdout, "");
}
