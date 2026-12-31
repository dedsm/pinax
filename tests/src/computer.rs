use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use crate::noted::news;
use crate::work_changed::is_a_program;
use crate::{Sandbox, SetUp, fm};

pub const OLDER: &str = "# An older manual\n";

pub const HALL: &str = "projects/hall.md";

pub const TO_BE_CODED: &str = "\n## Milestones\n\n- [ ] 2027-01-31 — Report sent\n- [ ] Somewhen\n";

pub const GATE_SAID: &str = "refused by the gate";

pub struct Refusing {
    pub program: String,
    refuses: PathBuf,
}

impl Refusing {
    #[track_caller]
    pub fn commits_again(&self) {
        fs::remove_file(&self.refuses).set_up("a gate that refuses");
    }
}

impl Sandbox {
    #[track_caller]
    pub fn git_that_refuses_a_commit_and_shuts_the_store(&self) -> String {
        let git = self.root().join("shutting-git");
        let does = format!(
            "case \" $* \" in *' commit '*) echo '{GATE_SAID}' >&2; chmod a-w '{}'; exit 1 ;; esac\nexec git \"$@\"",
            self.store().display()
        );
        is_a_program(&git, &does);
        git.to_string_lossy().into_owned()
    }

    #[track_caller]
    pub fn git_that_refuses_a_commit(&self) -> Refusing {
        let (program, refuses) = (self.root().join("refusing-git"), self.root().join("refuses"));
        let script = format!(
            "#!/bin/sh\nfor a in \"$@\"; do if [ \"$a\" = commit ] && [ -e '{}' ]; then echo '{GATE_SAID}' >&2; exit 1; \
             fi; done\nexec git \"$@\"\n",
            refuses.display()
        );
        fs::write(&refuses, "").set_up("that it refuses");
        fs::write(&program, script).set_up("the program");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).set_up("its mode");
        Refusing { program: program.to_str().set_up("UTF-8").to_owned(), refuses }
    }

    #[track_caller]
    pub fn left_by_an_older_pinax(&self) {
        self.committed_store();
        self.write("AGENTS.md", OLDER);
        self.write("PERSONAL.md", "# Personal\n\nSearch with rg.\n");
        self.write(HALL, &(fm("Hall", "project", "active", &[], "") + TO_BE_CODED));
        self.was_told(news().get(2..).set_up("three notes or more"));
        self.pinax(&["reindex"]).set_up();
        self.is_saved_as_it_is();
    }

    #[track_caller]
    pub fn is_saved_as_it_is(&self) {
        self.git(&["add", "-A"]).set_up();
        self.commit_past_hooks("store: as another Pinax left it");
    }
}
