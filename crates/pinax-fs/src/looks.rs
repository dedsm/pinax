use std::fs;
use std::path::{Path, PathBuf};

use pinax_attention::ports::date_time;
use pinax_kernel::date::LocalDateTime;
use pinax_lifecycle::newest::{Answer, Looked};
use pinax_lifecycle::ports::Looks;
use serde_json::{Value, json};

use crate::kept::Kept;

const FILE: &str = "newest.json";

const SCHEMA: i64 = 1;

#[derive(Clone, Debug)]
pub struct DiskLooks {
    kept: Kept,
}

impl DiskLooks {
    pub fn new(state_home: Option<&Path>, home: Option<&Path>) -> DiskLooks {
        DiskLooks { kept: Kept::named(FILE, state_home, home) }
    }

    fn error(&self, why: &std::io::Error) -> String {
        format!("{}: {why}", self.kept.path.display())
    }
}

fn read(raw: &Value) -> Looked {
    let time = |name: &str| raw[name].as_str().and_then(date_time);
    let newest = serde_json::from_value(raw["newest"].clone()).ok();
    Looked {
        asked: time("asked"),
        answer: time("answered").zip(newest).map(|(at, newest)| Answer { at, newest }),
        told: raw["told"].as_str().and_then(|version| version.parse().ok()),
        updated: serde_json::from_value(raw["updated"].clone()).ok(),
        reports: serde_json::from_value(raw["reports"].clone()).ok(),
    }
}

fn written(looked: &Looked) -> String {
    let time = |at: Option<LocalDateTime>| at.map(|at| at.to_string());
    let Looked { asked, answer, told, updated, reports } = looked;
    let (answered, newest) = answer.as_ref().map(|Answer { at, newest }| (*at, newest)).unzip();
    let told = told.as_ref().map(ToString::to_string);
    let raw = json!({
        "schema": SCHEMA,
        "asked": time(*asked),
        "answered": time(answered),
        "newest": newest,
        "told": told,
        "updated": updated,
        "reports": reports,
    });
    format!("{raw:#}")
}

impl Looks for DiskLooks {
    fn path(&self) -> PathBuf {
        self.kept.path.clone()
    }

    fn read(&self) -> Looked {
        let text = fs::read_to_string(&self.kept.path).unwrap_or_default();
        read(&serde_json::from_str(&text).unwrap_or_default())
    }

    fn update(&self, change: &mut dyn FnMut(&mut Looked) -> bool) -> Result<(), String> {
        let lock = self.kept.locked().map_err(|why| self.error(&why))?;
        let mut looked = self.read();
        if change(&mut looked) {
            self.kept.write(&written(&looked)).map_err(|why| self.error(&why))?;
        }
        drop(lock);
        Ok(())
    }

    fn is_there(&self) -> bool {
        self.kept.is_there()
    }

    fn forget(&self) -> Result<(), String> {
        self.kept.forget().map_err(|why| self.error(&why))
    }
}

#[cfg(test)]
mod tests {
    use pinax_lifecycle::newest::Release;

    use super::*;

    #[test]
    fn what_is_written_is_read_again_and_a_file_that_is_none_is_as_no_file() {
        let folder = tempfile::tempdir().expect("a folder");
        let looks = DiskLooks::new(Some(folder.path()), None);
        assert_eq!(looks.read(), Looked::default());
        let looked = Looked {
            asked: date_time("2026-12-09T09:00:00"),
            answer: date_time("2026-12-09T09:00:01")
                .zip(Release::parse("v0.8.0", "### New\n\n- A.\n\n### Fixed\n\n- B.\n"))
                .map(|(at, newest)| Answer { at, newest }),
            told: "0.7.0".parse().ok(),
            updated: serde_json::from_value(json!({
                "from": "0.6.0",
                "to": "0.7.0",
                "parts": [{"part": "claude-code", "why_not": null}, {"part": "reminders", "why_not": "no answer"}],
            }))
            .ok(),
            reports: serde_json::from_value(json!("2026-12-09T10:00:00+01:00")).ok(),
        };
        assert!(looked.updated.is_some() && looked.reports.is_some());
        looks
            .update(&mut |held| {
                *held = looked.clone();
                true
            })
            .expect("written");
        assert_eq!(looks.read(), looked);
        for text in [
            "",
            "[1]",
            "{\"answered\": \"2026-12-09T09:00:01\"}",
            "{\"asked\": 5, \"newest\": {\"version\": \"soon\"}, \"told\": []}",
        ] {
            fs::write(looks.path(), text).expect("another file");
            assert_eq!(looks.read(), Looked::default(), "{text}");
        }
        looks.forget().expect("taken away");
        assert!(!folder.path().join(crate::machine::DIR).exists());
    }
}
