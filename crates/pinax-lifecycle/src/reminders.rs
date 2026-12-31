use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use pinax_kernel::relpath::RelPath;
use serde::{Deserialize, Serialize};

use crate::agents::{marks, shipped};
use crate::ports::{PersonHome, Timer};
use crate::setup::{Act, Connection, Part, Question, Said};
use crate::updates::{OfSetup, Renewed, Wants, renewed};

pub const LEFT_AS_THEY_ARE: &str = "reminders: left as they are: `--no-reminders`";

const SHOWS: [&str; 2] = ["notify", "--show"];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Declared {
    name: String,
    description: String,
    every_minutes: PartOfAnHour,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(try_from = "u8")]
struct PartOfAnHour(u8);

impl TryFrom<u8> for PartOfAnHour {
    type Error = String;

    fn try_from(minutes: u8) -> Result<PartOfAnHour, String> {
        match 60_u8.checked_rem(minutes) {
            Some(0) if minutes < 60 => Ok(PartOfAnHour(minutes)),
            _ => Err(format!("{minutes} minutes are no part of an hour that divides it")),
        }
    }
}

static DECLARED: LazyLock<Declared> = LazyLock::new(|| {
    serde_json::from_str(shipped("reminders.json")).expect("what is declared of the reminders' timer")
});

pub fn name() -> &'static str {
    &DECLARED.name
}

pub fn every_minutes() -> u8 {
    DECLARED.every_minutes.0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    Systemd,
    Launchd,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct Agent<'a> {
    label: &'a str,
    installed_by: &'a str,
    program_arguments: Vec<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    environment_variables: Option<Environment<'a>>,
    start_calendar_interval: Vec<At>,
}

#[derive(Serialize)]
struct Environment<'a> {
    #[serde(rename = "PATH")]
    path: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct At {
    minute: u8,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Marked {
    installed_by: Option<String>,
}

// D-078
const UNIT_MARK: &str = "X-InstalledBy=";

fn quoted(word: &str) -> String {
    format!("\"{}\"", word.replace('\\', "\\\\").replace('"', "\\\"").replace('%', "%%"))
}

fn service_unit(pinax: &str, path: Option<&str>) -> String {
    let Declared { description, .. } = &*DECLARED;
    let mark = &marks().setup;
    let starts = [&[quoted(pinax).as_str()], &SHOWS[..]].concat().join(" ");
    let looks_in = path.map(|path| format!("Environment={}\n", quoted(&format!("PATH={path}")))).unwrap_or_default();
    format!(
        "[Unit]\nDescription={description}\n{UNIT_MARK}{mark}\n\n[Service]\nType=oneshot\n{looks_in}ExecStart={starts}\n"
    )
}

fn timer_unit() -> String {
    let Declared { description, every_minutes: PartOfAnHour(minutes), .. } = &*DECLARED;
    let mark = &marks().setup;
    format!(
        "[Unit]\nDescription={description}\n{UNIT_MARK}{mark}\n\n[Timer]\nOnCalendar=*:0/{minutes}\n\
         Persistent=true\n\n[Install]\nWantedBy=timers.target\n"
    )
}

fn agent(pinax: &str, path: Option<&str>) -> Vec<u8> {
    let agent = Agent {
        label: name(),
        installed_by: &marks().setup,
        program_arguments: [&[pinax], &SHOWS[..]].concat(),
        environment_variables: path.map(|path| Environment { path }),
        start_calendar_interval: (0..60).step_by(DECLARED.every_minutes.0.into()).map(|minute| At { minute }).collect(),
    };
    let mut held = Vec::new();
    plist::to_writer_xml(&mut held, &agent).unwrap_or_else(|_| unreachable!("texts and numbers are a property list"));
    held
}

impl Service {
    fn looks_in(self) -> &'static [&'static str] {
        match self {
            Service::Systemd => &["/usr/local/sbin", "/usr/local/bin", "/usr/sbin", "/usr/bin", "/sbin", "/bin"],
            Service::Launchd => &["/usr/bin", "/bin", "/usr/sbin", "/sbin"],
        }
    }

    // D-095
    fn path(self, tools_in: &[PathBuf]) -> Option<String> {
        let its_own = self.looks_in();
        let is_its_own = |folder: &Path| its_own.iter().any(|one| Path::new(one) == folder);
        if tools_in.iter().all(|folder| is_its_own(folder)) {
            return None;
        }
        let folders = tools_in.iter().filter_map(|folder| folder.to_str());
        let others = its_own.iter().copied().filter(|one| !tools_in.iter().any(|folder| folder == Path::new(one)));
        Some(folders.chain(others).collect::<Vec<_>>().join(":"))
    }

    pub fn files(self, pinax: &str, tools_in: &[PathBuf]) -> Vec<(RelPath, Vec<u8>)> {
        let path = self.path(tools_in);
        let path = path.as_deref();
        let at = |folder: &str, kind: &str| {
            RelPath::new(&format!("{folder}/{}.{kind}", name())).unwrap_or_else(|_| unreachable!("a file of the home"))
        };
        let unit = |kind| at(".config/systemd/user", kind);
        match self {
            Service::Systemd => {
                vec![
                    (unit("timer"), timer_unit().into_bytes()),
                    (unit("service"), service_unit(pinax, path).into_bytes()),
                ]
            }
            Service::Launchd => vec![(at("Library/LaunchAgents", "plist"), agent(pinax, path))],
        }
    }

    fn mark(self, held: &[u8]) -> Option<String> {
        match self {
            Service::Systemd => {
                String::from_utf8_lossy(held).lines().find_map(|line| line.strip_prefix(UNIT_MARK)).map(str::to_owned)
            }
            Service::Launchd => plist::from_bytes::<Marked>(held).ok()?.installed_by,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Stand {
    Free,
    Current,
    Stopped,
    Older { is_running: bool },
    Another(Vec<(RelPath, Left)>),
    Silent(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Left {
    HomeManager,
    Another(String),
}

pub struct Plan<'h> {
    act: Act,
    home: &'h dyn PersonHome,
    timer: &'h dyn Timer,
    files: Vec<(RelPath, Vec<u8>)>,
    stand: Stand,
    store: String,
}

fn left(service: Service, home: &dyn PersonHome, path: &RelPath) -> Option<Left> {
    let held = match home.read(path) {
        Ok(None) if !home.holds(path) => return None,
        Ok(held) => held,
        Err(why) => return Some(Left::Another(why)),
    };
    let marks = marks();
    match held.and_then(|held| service.mark(&held)) {
        Some(mark) if mark == marks.setup => None,
        Some(mark) if mark == marks.home_manager => Some(Left::HomeManager),
        _ => Some(Left::Another("pinax setup did not write it".to_owned())),
    }
}

fn stand(service: Service, act: Act, files: &[(RelPath, Vec<u8>)], home: &dyn PersonHome, timer: &dyn Timer) -> Stand {
    let another: Vec<_> =
        files.iter().filter_map(|(path, _)| Some((path.clone(), left(service, home, path)?))).collect();
    if !another.is_empty() {
        return Stand::Another(another);
    }
    let is_free = !files.iter().any(|(path, _)| home.holds(path));
    if is_free && act == Act::Remove {
        return Stand::Free;
    }
    match timer.is_running() {
        Err(why) => Stand::Silent(why),
        Ok(_) if is_free => Stand::Free,
        Ok(is_running) => {
            let is_as_written =
                files.iter().all(|(path, bytes)| home.read(path).is_ok_and(|held| held.as_ref() == Some(bytes)));
            match (is_as_written, is_running) {
                (true, true) => Stand::Current,
                (true, false) => Stand::Stopped,
                (false, is_running) => Stand::Older { is_running },
            }
        }
    }
}

impl<'h> Plan<'h> {
    pub fn new(
        act: Act,
        service: Service,
        home: &'h dyn PersonHome,
        timer: &'h dyn Timer,
        pinax: &str,
        tools_in: &[PathBuf],
        store: &str,
    ) -> Plan<'h> {
        let files = service.files(pinax, tools_in);
        let stand = stand(service, act, &files, home, timer);
        Plan { act, home, timer, files, stand, store: store.to_owned() }
    }

    fn line<'p>(&self, paths: impl IntoIterator<Item = &'p RelPath>, what: &str) -> String {
        let paths: Vec<String> = paths.into_iter().map(|path| self.home.shown(path).display().to_string()).collect();
        format!("reminders: {} — {what}", paths.join(" and "))
    }

    fn of_all(&self, what: &str) -> String {
        self.line(self.files.iter().map(|(path, _)| path), what)
    }

    fn change(&self) -> Option<(String, String)> {
        let every = format!(
            "every {} minutes it looks whether a reminder of the store in {} is due",
            DECLARED.every_minutes.0, self.store
        );
        match (self.act, &self.stand) {
            (Act::Write, Stand::Free) => Some((
                format!("would be written, and the timer started: {every}"),
                format!("written, and the timer started: {every}"),
            )),
            (Act::Write, Stand::Older { .. }) => Some((
                format!(
                    "not as this Pinax writes it, would be brought up to date, and the timer started again: {every}"
                ),
                format!("brought up to date, and the timer started again: {every}"),
            )),
            (Act::Write, Stand::Stopped) => Some((
                format!("the timer does not run, and would be started: {every}"),
                format!("the timer started: {every}"),
            )),
            (Act::Remove, Stand::Current | Stand::Stopped | Stand::Older { .. }) => Some((
                "would be taken away, and the timer stopped".to_owned(),
                "taken away, and the timer stopped".to_owned(),
            )),
            _ => None,
        }
    }

    pub fn connection(&self) -> Connection {
        match &self.stand {
            _ if self.change().is_some() => Connection::Offered,
            Stand::Current => Connection::Connected,
            Stand::Another(files) if files.iter().all(|(_, left)| *left == Left::HomeManager) => {
                Connection::ByHomeManager
            }
            _ => Connection::Left,
        }
    }

    pub fn connects(&self) -> Connection {
        match (&self.stand, self.connection()) {
            (Stand::Silent(why), _) => Connection::Failed(why.clone()),
            (_, Connection::Offered) => self.write().map_or_else(Connection::Failed, |()| Connection::Connected),
            (_, stands) => stands,
        }
    }

    pub fn renews(&self, wants: &Wants<'_>) -> Option<(Renewed, Said)> {
        let done = match &self.stand {
            _ if !wants.takes(OfSetup::Reminders) => return None,
            Stand::Current => (Ok(()), "nothing to change"),
            Stand::Older { is_running: true } => (self.write(), "brought up to date, and the timer started again"),
            Stand::Older { is_running: false } => (self.write_files(), "brought up to date"),
            Stand::Stopped if wants.is_again() => (self.start(), "the timer started"),
            Stand::Silent(why) if self.is_there() => (Err(why.clone()), ""),
            Stand::Free | Stand::Stopped | Stand::Another(_) | Stand::Silent(_) => return None,
        };
        Some(renewed(OfSetup::Reminders, done, |what| self.of_all(what)))
    }

    pub fn there(&self) -> Option<OfSetup> {
        let is_there = match self.stand {
            Stand::Current | Stand::Older { .. } => true,
            Stand::Silent(_) => self.is_there(),
            Stand::Free | Stand::Stopped | Stand::Another(_) => false,
        };
        is_there.then_some(OfSetup::Reminders)
    }

    fn is_there(&self) -> bool {
        self.files.iter().any(|(path, _)| self.home.holds(path))
    }

    fn write_files(&self) -> Result<(), String> {
        self.files.iter().try_for_each(|(path, bytes)| self.home.write(path, bytes))
    }

    fn write(&self) -> Result<(), String> {
        self.write_files()?;
        self.start()
    }

    fn start(&self) -> Result<(), String> {
        self.timer.start().map_err(|why| format!("the timer did not start ({why})"))
    }

    fn remove(&self) -> Result<(), String> {
        self.timer.stop().map_err(|why| format!("the timer did not stop ({why})"))?;
        self.files.iter().try_for_each(|(path, _)| self.home.remove(path))
    }
}

impl Part for Plan<'_> {
    fn stands(&self) -> Vec<Said> {
        match &self.stand {
            Stand::Current if self.act == Act::Write => vec![Said::Out(self.of_all("nothing to change"))],
            Stand::Silent(why) => vec![Said::LeftOut(self.of_all(&format!("left out: {why}")))],
            Stand::Another(files) => {
                let said = |(path, left): &(RelPath, Left)| {
                    let why = match (left, self.act) {
                        (Left::HomeManager, _) => "Home Manager wrote it".to_owned(),
                        (Left::Another(why), Act::Remove) => why.clone(),
                        (Left::Another(why), Act::Write) => {
                            format!("{why}. To have pinax setup write it, take it away first")
                        }
                    };
                    Said::LeftOut(self.line([path], &format!("left as it is: {why}")))
                };
                files.iter().map(said).collect()
            }
            _ => Vec::new(),
        }
    }

    fn is_kept(&self) -> bool {
        match &self.stand {
            Stand::Silent(_) => true,
            Stand::Another(left) => {
                self.files.iter().any(|(path, _)| self.home.holds(path) && !left.iter().any(|(other, _)| other == path))
            }
            _ => false,
        }
    }

    fn is_out_of_reach(&self) -> bool {
        matches!(self.stand, Stand::Silent(_))
    }

    fn proposed(&self) -> Vec<String> {
        self.change().map(|(would, _)| self.of_all(&would)).into_iter().collect()
    }

    fn is_home_manager_s(&self) -> bool {
        matches!(&self.stand, Stand::Another(files) if files.iter().any(|(_, left)| *left == Left::HomeManager))
    }

    fn question(&self) -> Question {
        match self.act {
            Act::Write => Question::StartTheReminders,
            Act::Remove => Question::TakeTheReminders,
        }
    }

    fn refused(&self) -> &'static str {
        match self.act {
            Act::Write => "the reminders were not started",
            Act::Remove => "the reminders were not taken away",
        }
    }

    fn carry_out(&self) -> Vec<Said> {
        let Some((_, done)) = self.change() else { return Vec::new() };
        let carried = match self.act {
            Act::Write => self.write(),
            Act::Remove => self.remove(),
        };
        vec![match carried {
            Ok(()) => Said::Out(self.of_all(&done)),
            Err(why) => Said::LeftOut(self.of_all(&format!("left out: {why}"))),
        }]
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::ports::memory::MemoryHome;

    #[derive(Default)]
    struct MemoryTimer(Cell<bool>);

    impl Timer for MemoryTimer {
        fn is_running(&self) -> Result<bool, String> {
            Ok(self.0.get())
        }

        fn start(&self) -> Result<(), String> {
            self.0.set(true);
            Ok(())
        }

        fn stop(&self) -> Result<(), String> {
            self.0.set(false);
            Ok(())
        }
    }

    const PINAX: &str = "/home/a b/it's/100%/\"pinax\" & <co>";

    #[test]
    fn the_timer_runs_every_part_of_an_hour_and_no_other_number_of_minutes() {
        let is_taken = |minutes: &u8| PartOfAnHour::try_from(*minutes).is_ok();
        assert_eq!((0..=u8::MAX).filter(is_taken).collect::<Vec<_>>(), [1, 2, 3, 4, 5, 6, 10, 12, 15, 20, 30]);
    }

    #[test]
    fn systemd_is_told_pinax_s_path_as_one_word_with_no_specifier_in_it() {
        let unit = service_unit(PINAX, None);
        let starts = "ExecStart=\"/home/a b/it's/100%%/\\\"pinax\\\" & <co>\" notify --show\n";
        assert!(unit.ends_with(starts), "{unit}");
    }

    #[test]
    fn launchd_is_told_the_words_and_each_quarter_of_an_hour() {
        let held = plist::from_bytes::<plist::Dictionary>(&agent(PINAX, None)).expect("a property list");
        let words = held["ProgramArguments"].as_array().expect("its words").iter();
        assert_eq!(words.filter_map(|word| word.as_string()).collect::<Vec<_>>(), [PINAX, "notify", "--show"]);
        let times = held["StartCalendarInterval"].as_array().expect("its times").iter();
        let minute = |time: &plist::Value| time.as_dictionary()?.get("Minute")?.as_unsigned_integer();
        assert_eq!(times.filter_map(minute).collect::<Vec<_>>(), [0, 15, 30, 45]);
        assert_eq!(held["Label"].as_string(), Some("pinax-health"));
    }

    #[test]
    fn a_timer_is_told_where_the_tools_are_only_when_it_would_not_look_there() {
        let folders = |all: &[&str]| all.iter().map(PathBuf::from).collect::<Vec<_>>();
        let path = |service: Service, all: &[&str]| service.path(&folders(all));
        for service in [Service::Systemd, Service::Launchd] {
            assert_eq!((path(service, &[]), path(service, &["/bin", "/usr/bin"])), (None, None), "{service:?}");
        }
        assert_eq!(path(Service::Systemd, &["/usr/local/bin"]), None);
        let of_a_mac = "/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin";
        assert_eq!(path(Service::Launchd, &["/usr/local/bin", "/usr/bin"]).as_deref(), Some(of_a_mac));

        let tools = folders(&["/my tools/100%"]);
        let unit = service_unit(PINAX, Service::Systemd.path(&tools).as_deref());
        assert!(unit.contains("\nEnvironment=\"PATH=/my tools/100%%:/usr/local/sbin:"), "{unit}");
        let held = agent(PINAX, Service::Launchd.path(&tools).as_deref());
        let held = plist::from_bytes::<plist::Dictionary>(&held).expect("a property list");
        let set = held["EnvironmentVariables"].as_dictionary().expect("its variables");
        assert_eq!(set["PATH"].as_string(), Some("/my tools/100%:/usr/bin:/bin:/usr/sbin:/sbin"));
    }

    #[test]
    fn on_either_system_what_setup_wrote_is_known_as_its_own_and_what_another_wrote_is_left() {
        for service in [Service::Systemd, Service::Launchd] {
            let (home, timer) = (MemoryHome::default(), MemoryTimer::default());
            let plan = |act, pinax| Plan::new(act, service, &home, &timer, pinax, &[], "~/pinax");
            assert_eq!(plan(Act::Write, PINAX).stand, Stand::Free);
            plan(Act::Write, PINAX).carry_out();
            assert_eq!(plan(Act::Write, PINAX).stand, Stand::Current);
            assert_eq!(plan(Act::Write, "/opt/newer/pinax").stand, Stand::Older { is_running: true });
            timer.0.set(false);
            assert_eq!(plan(Act::Write, PINAX).stand, Stand::Stopped);

            let files = service.files(PINAX, &[]);
            let (path, bytes) = &files[0];
            let by_home_manager = String::from_utf8_lossy(bytes).replace("pinax setup", "Home Manager");
            for (held, why) in [
                (by_home_manager.as_str(), Left::HomeManager),
                ("of the person's own", Left::Another("pinax setup did not write it".to_owned())),
            ] {
                home.write(path, held.as_bytes()).expect("written");
                assert_eq!(plan(Act::Remove, PINAX).stand, Stand::Another(vec![(path.clone(), why)]), "{service:?}");
            }
            home.write(path, bytes).expect("written");
            plan(Act::Remove, PINAX).carry_out();
            assert!(home.0.borrow().is_empty(), "{service:?}");
        }
    }
}
