use crate::{Sandbox, SetUp};

impl Sandbox {
    pub fn without(mut self, key: &str) -> Sandbox {
        self.extra.push((key.into(), None));
        self
    }

    pub fn in_zone(self, tz: &str) -> Sandbox {
        self.with_env("TZ", tz)
    }

    #[track_caller]
    pub fn with_no_program_but(self, programs: &[&str]) -> Sandbox {
        let folder = self.folder_of_programs("few-programs", programs);
        self.with_env("PATH", &folder)
    }

    #[track_caller]
    pub fn folder_of_programs(&self, name: &str, programs: &[&str]) -> String {
        let folder = self.real().join(name);
        std::fs::create_dir_all(&folder).set_up("a folder of programs");
        let path = std::env::var_os("PATH").unwrap_or_default();
        for program in programs {
            let found = std::env::split_paths(&path).map(|dir| dir.join(program)).find(|at| at.is_file());
            std::os::unix::fs::symlink(found.set_up(program), folder.join(program)).set_up(program);
        }
        folder.to_str().set_up("UTF-8").to_owned()
    }
}
