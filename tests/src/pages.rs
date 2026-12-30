use crate::{Run, Sandbox};

pub const STAMP: (&str, &str) = (".pinax-version", "24\n");

pub const GITKEEP: &str = "# keeps this directory in git (an empty file cannot be stored encrypted)\n";

pub const BRAIN_PERSONAL: &str = "# Personal instructions\n\n<!--\nThis file is yours. `brain sync` creates it once and \
                                  never touches it again, and it is not\npart of the manual: write standing \
                                  instructions for any agent working in this store here.\nIt may tighten the manual; \
                                  it cannot relax its guardrails or its governance.\n\nKeep it short, because agents \
                                  load it every session. Facts (your role, who you work with)\nbelong on pages: write \
                                  the instruction here and link the page, for example [[example-area]].\nThis comment \
                                  is the stub; delete it once you have written something of your own.\n-->\n";

pub const PERSONAL: (&str, &str) = ("PERSONAL.md", "# Personal\n\nStanding instructions to agents.\n");

pub fn fm(title: &str, kind: &str, status: &str, tags: &[&str], extra: &str) -> String {
    let mut lines = vec![
        format!("title: {title}"),
        format!("kind: {kind}"),
        format!("status: {status}"),
        "owner: me".to_owned(),
        "created: 2026-12-01".to_owned(),
        "updated: 2026-12-01".to_owned(),
    ];
    if status == "active" {
        lines.push("started: 2026-12-01".to_owned());
    }
    if !tags.is_empty() {
        lines.push(format!("tags: [{}]", tags.join(", ")));
    }
    format!("---\n{}\n{extra}---\n\n# {title}\n", lines.join("\n"))
}

pub fn bucket(kind: &str) -> String {
    if kind == "resource" { "resources".to_owned() } else { format!("{kind}s") }
}

impl Sandbox {
    pub fn clean_store(&self) {
        for (rel, text) in [STAMP, PERSONAL] {
            self.write(rel, text);
        }
        self.manual();
    }
}

impl Run {
    pub fn said(&self) -> Vec<&str> {
        self.stderr.lines().filter(|l| !l.starts_with("pinax: clock overridden")).collect()
    }

    pub fn errors(&self) -> Vec<&str> {
        self.stderr.lines().filter_map(|l| l.strip_prefix("error: ")).collect()
    }

    pub fn warnings(&self) -> Vec<&str> {
        self.stderr.lines().filter_map(|l| l.strip_prefix("warning: ")).collect()
    }
}

impl Sandbox {
    pub fn instructions_line(&self) -> String {
        format!("Pinax owner's instructions: {}/PERSONAL.md — read before writing to the store", self.store().display())
    }

    #[track_caller]
    pub fn hook_lines(&self) -> Vec<String> {
        let run = self.pinax(&["health", "--no-fetch", "--hook"]);
        assert!(run.code < 2, "expected exit 0 or 1\nstdout:\n{}\nstderr:\n{}", run.stdout, run.stderr);
        run.stdout.lines().map(str::to_owned).collect()
    }
}
