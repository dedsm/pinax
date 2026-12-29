use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const SHAPES: [(&str, u32); 4] =
    [("light-wide", 1440), ("dark-wide", 1440), ("light-narrow", 760), ("dark-narrow", 760)];

pub struct Drawn {
    pub code: Option<i32>,
    pub list: Vec<String>,
    pub said: String,
}

#[track_caller]
pub fn draw(args: &[&str]) -> Drawn {
    draw_from(&crate::bin(), args)
}

#[track_caller]
pub fn draw_from(pinax: &Path, args: &[&str]) -> Drawn {
    let program = std::env::var_os("NEXTEST_BIN_EXE_pinax-pictures").map(PathBuf::from);
    let program = program.expect("expected the program `scripts/dev draw` runs, pinax-pictures");
    let out = Command::new(program).env("PINAX_BIN", pinax).args(args).output().expect("it runs");
    Drawn {
        code: out.status.code(),
        list: String::from_utf8(out.stdout).expect("UTF-8").lines().map(str::to_owned).collect(),
        said: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

pub fn files(folder: &Path) -> BTreeSet<String> {
    let Ok(held) = fs::read_dir(folder) else { return BTreeSet::new() };
    held.map(|entry| entry.expect("an entry").file_name().into_string().expect("UTF-8")).collect()
}

#[track_caller]
pub fn states(list: &[String]) -> BTreeSet<String> {
    let names = list.iter().map(|name| {
        let shape = SHAPES.iter().find_map(|(shape, _)| name.strip_suffix(&format!("-{shape}.png")));
        shape.unwrap_or_else(|| panic!("expected {name} to say light or dark, wide or narrow")).to_owned()
    });
    names.collect()
}
