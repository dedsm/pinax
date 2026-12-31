use std::time::Duration;

use pinax_capture::report::Moment;
use pinax_kernel::date::LocalDateTime;
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::notes::without_the_ways;
use crate::ports::Looks;
use crate::updates::Updated;

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

const A_DAY: i64 = 86_400;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    pub version: Version,
    pub new: Vec<String>,
    pub changed: usize,
    pub removed: usize,
    pub fixed: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub at: LocalDateTime,
    pub newest: Release,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Looked {
    pub asked: Option<LocalDateTime>,
    pub answer: Option<Answer>,
    pub told: Option<Version>,
    pub updated: Option<Updated>,
    pub reports: Option<Moment>,
}

#[derive(Clone, Copy, Debug)]
pub struct WhileOpen {
    pub began: LocalDateTime,
    pub elapsed: Duration,
}

#[derive(Clone, Copy)]
enum Part {
    New,
    Changed,
    Removed,
    Fixed,
}

impl Part {
    fn named(name: &str) -> Option<Part> {
        Some(match name {
            "New" => Part::New,
            "Changed" => Part::Changed,
            "Removed" => Part::Removed,
            "Fixed" => Part::Fixed,
            _ => return None,
        })
    }
}

impl Release {
    pub fn parse(tag: &str, notes: &str) -> Option<Release> {
        let version = Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()?;
        let mut release = Release { version, new: Vec::new(), changed: 0, removed: 0, fixed: 0 };
        let (mut part, mut depth, mut said) = (None, 0, String::new());
        for event in Parser::new(notes) {
            match event {
                Event::Start(Tag::Heading { .. }) => said.clear(),
                Event::End(TagEnd::Heading(level)) => {
                    part = Part::named(said.trim()).filter(|_| level == HeadingLevel::H3);
                }
                Event::Start(Tag::Item) => {
                    depth += 1;
                    if depth == 1 {
                        said.clear();
                    } else {
                        said.push('\n');
                    }
                }
                Event::End(TagEnd::Item) => {
                    depth -= 1;
                    if depth == 0 {
                        release.takes(part, without_the_ways(&said));
                    }
                }
                Event::Text(text) => said.push_str(&text),
                Event::Code(code) => said.push_str(&format!("`{code}`")),
                Event::SoftBreak | Event::HardBreak | Event::Start(Tag::Paragraph) => said.push('\n'),
                _ => {}
            }
        }
        Some(release)
    }

    fn takes(&mut self, part: Option<Part>, said: String) {
        match part {
            Some(Part::New) => self.new.push(said),
            Some(Part::Changed) => self.changed += 1,
            Some(Part::Removed) => self.removed += 1,
            Some(Part::Fixed) => self.fixed += 1,
            None => {}
        }
    }

    pub fn page(&self) -> String {
        released(&format!("tag/v{}", self.version))
    }
}

pub(crate) fn released(what: &str) -> String {
    format!("{REPOSITORY}/releases/{what}")
}

pub fn address() -> String {
    format!("{}/releases/latest", REPOSITORY.replacen("https://github.com/", "https://api.github.com/repos/", 1))
}

pub fn install_line() -> String {
    let script = released("latest/download/pinax-cli-installer.sh");
    format!("curl --proto '=https' --tlsv1.2 -LsSf {script} | sh")
}

fn seconds_between(from: LocalDateTime, to: LocalDateTime) -> i64 {
    let of_day = |at: LocalDateTime| i64::from(at.hour()) * 3600 + i64::from(at.minute()) * 60 + i64::from(at.second());
    to.date().days_since(from.date()) * A_DAY + of_day(to) - of_day(from)
}

impl Looked {
    // D-106
    pub fn left_of_the_day(&self, now: LocalDateTime, open: &WhileOpen) -> Duration {
        let Some(asked) = self.asked else { return Duration::ZERO };
        let by_the_clock = seconds_between(asked, now);
        if by_the_clock < 0 {
            return Duration::ZERO;
        }
        let by_the_run = seconds_between(asked, open.began).saturating_add_unsigned(open.elapsed.as_secs());
        Duration::from_secs(u64::try_from(A_DAY - by_the_clock.max(by_the_run)).unwrap_or(0))
    }

    pub fn newer_than(&self, running: &Version) -> Option<&Release> {
        self.answer
            .as_ref()
            .map(|answer| &answer.newest)
            .filter(|newest| newest.version.cmp_precedence(running).is_gt())
    }

    // D-111
    pub fn is_told_of_reports(&self, newest: Moment) -> bool {
        self.reports.is_some_and(|told| told >= newest)
    }

    pub fn is_told_of(&self, release: &Release) -> bool {
        self.told.as_ref() == Some(&release.version)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    Look,
    WaitFor(Duration),
}

// D-106
pub fn claim(looks: &dyn Looks, now: LocalDateTime, open: &WhileOpen) -> Turn {
    let left = looks.read().left_of_the_day(now, open);
    if !left.is_zero() {
        return Turn::WaitFor(left);
    }
    let mut turn = Turn::WaitFor(Duration::from_secs(A_DAY.unsigned_abs()));
    let claimed = looks.update(&mut |looked| {
        let left = looked.left_of_the_day(now, open);
        if left.is_zero() {
            looked.asked = Some(now);
            turn = Turn::Look;
        } else {
            turn = Turn::WaitFor(left);
        }
        left.is_zero()
    });
    match claimed {
        Ok(()) => turn,
        Err(_) => Turn::WaitFor(Duration::from_secs(A_DAY.unsigned_abs())),
    }
}

pub fn asks_at_once(looks: &dyn Looks, now: LocalDateTime) -> Result<(), String> {
    looks.update(&mut |looked| looked.asked.replace(now) != Some(now))
}

pub fn keeps(looks: &dyn Looks, answer: &Answer) -> Result<(), String> {
    looks.update(&mut |looked| looked.answer.replace(answer.clone()).as_ref() != Some(answer))
}

pub fn closes(looks: &dyn Looks, version: &str) -> Result<(), String> {
    looks.update(&mut |looked| {
        let known = looked.answer.as_ref().map(|answer| &answer.newest.version);
        let Some(known) = known.filter(|known| known.to_string() == version).cloned() else { return false };
        looked.told.replace(known.clone()) != Some(known)
    })
}

// D-111
pub fn closes_reports(looks: &dyn Looks, newest: Moment) -> Result<(), String> {
    looks.update(&mut |looked| {
        let is_newer = !looked.is_told_of_reports(newest);
        if is_newer {
            looked.reports = Some(newest);
        }
        is_newer
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Mutex;

    use pinax_kernel::date::Date;

    use super::*;

    fn at(day: u8, hour: u8, minute: u8) -> LocalDateTime {
        LocalDateTime::new(Date::new(2026, 12, day).expect("a day"), hour, minute, 0).expect("a time")
    }

    #[test]
    fn it_is_asked_again_when_a_day_has_passed_and_when_the_clock_was_set_back() {
        let asked = |asked| Looked { asked, ..Looked::default() };
        let open = WhileOpen { began: at(9, 9, 0), elapsed: Duration::ZERO };
        assert!(asked(None).left_of_the_day(at(9, 9, 0), &open).is_zero());
        let morning = asked(Some(at(9, 9, 0)));
        for (now, is_due) in [
            (at(9, 9, 0), false),
            (at(9, 23, 59), false),
            (at(10, 8, 59), false),
            (at(10, 9, 0), true),
            (at(20, 1, 0), true),
            (at(9, 8, 59), true),
        ] {
            let open = WhileOpen { began: now, elapsed: Duration::ZERO };
            assert_eq!(morning.left_of_the_day(now, &open).is_zero(), is_due, "{now}");
        }
        for (began, hours, left) in [(at(9, 9, 0), 5, 19), (at(9, 20, 0), 13, 0), (at(8, 20, 0), 14, 23)] {
            let open = WhileOpen { began, elapsed: Duration::from_secs(hours * 3600) };
            let said = morning.left_of_the_day(at(9, 9, 0), &open);
            assert_eq!(said, Duration::from_secs(left * 3600), "open for {hours} hours since {began}");
        }
    }

    #[derive(Default)]
    struct InMemory(Mutex<Looked>);

    impl Looks for InMemory {
        fn path(&self) -> PathBuf {
            PathBuf::new()
        }

        fn read(&self) -> Looked {
            self.0.lock().expect("held").clone()
        }

        fn update(&self, change: &mut dyn FnMut(&mut Looked) -> bool) -> Result<(), String> {
            change(&mut self.0.lock().expect("held"));
            Ok(())
        }

        fn is_there(&self) -> bool {
            true
        }

        fn forget(&self) -> Result<(), String> {
            Ok(())
        }
    }

    #[test]
    fn one_run_alone_takes_the_look_of_a_day_and_the_message_closed_is_of_the_release_known() {
        let looks = InMemory::default();
        let open = WhileOpen { began: at(9, 9, 0), elapsed: Duration::ZERO };
        assert_eq!(claim(&looks, at(9, 9, 0), &open), Turn::Look);
        assert_eq!(claim(&looks, at(9, 9, 1), &open), Turn::WaitFor(Duration::from_secs(86_340)));
        closes(&looks, "1.0.0").expect("kept");
        assert_eq!(looks.read().told, None, "nothing is known yet");
        let newest = Release::parse("v1.0.0", "").expect("a release");
        keeps(&looks, &Answer { at: at(9, 9, 0), newest: newest.clone() }).expect("kept");
        closes(&looks, "0.9.0").expect("kept");
        assert!(!looks.read().is_told_of(&newest));
        closes(&looks, "1.0.0").expect("kept");
        assert!(looks.read().is_told_of(&newest));
    }

    #[test]
    fn a_release_is_newer_by_its_version_alone_and_one_with_no_version_is_none() {
        let running = Version::new(0, 7, 0);
        for (tag, is_newer) in
            [("v0.8.0", true), ("0.10.0", true), ("v0.7.0", false), ("v0.7.0+2", false), ("v0.6.9", false)]
        {
            let newest = Release::parse(tag, "");
            assert!(newest.is_some(), "{tag}");
            let answer = newest.map(|newest| Answer { at: at(9, 9, 0), newest });
            assert_eq!(Looked { answer, ..Looked::default() }.newer_than(&running).is_some(), is_newer, "{tag}");
        }
        assert_eq!(Release::parse("nightly", ""), None);
    }

    #[test]
    fn the_notes_are_read_by_their_parts_and_what_a_release_says_besides_is_none_of_them() {
        let notes = "# New\n\n- Not here.\n\n### New\n\n- One **thing**, by `a`\n  and more.\n  - Under it.\n\n- Two.\n  Get it with Nix: rebuild `x`.\n  Get it without Nix: `y`.\n\n\
                     ### Fixed\n- F.\n\n## Install\n\n- No.\n";
        let release = Release::parse("v1.0.0", notes).expect("a release");
        assert_eq!(release.new, ["One thing, by `a` and more. Under it.", "Two."]);
        assert_eq!((release.changed, release.removed, release.fixed), (0, 0, 1));
        assert_eq!(release.page(), "https://github.com/dedsm/pinax/releases/tag/v1.0.0");
        assert_eq!(address(), "https://api.github.com/repos/dedsm/pinax/releases/latest");
    }
}
