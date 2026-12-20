//! Pages as brain's tests write them, and a store `check` finds clean.

use crate::{Run, Sandbox};

/// The stamp of a store at the CLI's format.
pub const STAMP: (&str, &str) = (".pinax-version", "23\n");

/// What a `.gitkeep` holds once filled (brain.py 4709, `GITKEEP`).
pub const GITKEEP: &str = "# keeps this directory in git (an empty file cannot be stored encrypted)\n";

/// Brain's v22 PERSONAL.md template as brain's `sync` wrote it into a store (brain's `templates/PERSONAL.md`), which an
/// adopted store keeps.
pub const BRAIN_PERSONAL: &str = "# Personal instructions\n\n<!--\nThis file is yours. `brain sync` creates it once and \
                                  never touches it again, and it is not\npart of the manual: write standing \
                                  instructions for any agent working in this store here.\nIt may tighten the manual; \
                                  it cannot relax its guardrails or its governance.\n\nKeep it short, because agents \
                                  load it every session. Facts (your role, who you work with)\nbelong on pages: write \
                                  the instruction here and link the page, for example [[example-area]].\nThis comment \
                                  is the stub; delete it once you have written something of your own.\n-->\n";

/// A PERSONAL.md `check` finds clean: small, no frontmatter, no links.
pub const PERSONAL: (&str, &str) = ("PERSONAL.md", "# Personal\n\nStanding instructions to agents.\n");

/// A page of `kind` and `status` titled `title` (brain's `fm` in test_fast_fields): owner, created and updated, a
/// started date when it is active, `tags` inline when there are any, `extra` frontmatter lines after them, and a
/// heading for its body.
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

/// The bucket pages of `kind` live in.
pub fn bucket(kind: &str) -> String {
    if kind == "resource" { "resources".to_owned() } else { format!("{kind}s") }
}

impl Sandbox {
    /// Makes the store's path a store `check` finds clean while it holds no page: the stamp and PERSONAL.md.
    pub fn clean_store(&self) {
        for (rel, text) in [STAMP, PERSONAL] {
            self.write(rel, text);
        }
    }
}

impl Run {
    /// The stderr lines, less the fixed clock's note.
    pub fn said(&self) -> Vec<&str> {
        self.stderr.lines().filter(|l| !l.starts_with("pinax: clock overridden")).collect()
    }

    /// The `error: ` lines of stderr, each without its prefix.
    pub fn errors(&self) -> Vec<&str> {
        self.stderr.lines().filter_map(|l| l.strip_prefix("error: ")).collect()
    }

    /// The `warning: ` lines of stderr, each without its prefix.
    pub fn warnings(&self) -> Vec<&str> {
        self.stderr.lines().filter_map(|l| l.strip_prefix("warning: ")).collect()
    }
}

impl Sandbox {
    /// The line `pinax health --hook` points a session at the owner's instructions with, the store as a run names it.
    pub fn instructions_line(&self) -> String {
        format!("Pinax owner's instructions: {}/PERSONAL.md — read before writing to the store", self.store().display())
    }

    /// `pinax health --no-fetch --hook`'s lines, a run that found something or nothing, never one that failed.
    #[track_caller]
    pub fn hook_lines(&self) -> Vec<String> {
        let run = self.pinax(&["health", "--no-fetch", "--hook"]);
        assert!(run.code < 2, "expected exit 0 or 1\nstdout:\n{}\nstderr:\n{}", run.stdout, run.stderr);
        run.stdout.lines().map(str::to_owned).collect()
    }
}
