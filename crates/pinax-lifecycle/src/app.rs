use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use include_dir::{Dir, include_dir};
use pinax_kernel::relpath::RelPath;
use serde::{Deserialize, Serialize};

use crate::agents::marks;
use crate::notes::Installed;
use crate::ports::{Electron, PersonHome};
use crate::setup::{Act, Part, Question, Said};
use crate::updates::{OfSetup, Renewed, Wants, renewed};

static SHIPPED: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../../app");

const MANIFEST: &str = "package.json";

const RECORD: &str = "installed.json";

const ENTRY_MARK: &str = "X-InstalledBy=";

const HOLDS_PROGRAMS_TO_LEAVE: RelPath = RelPath::from_static("proc/sys/kernel/apparmor_restrict_unprivileged_userns");

const LEAVE: RelPath = RelPath::from_static("etc/apparmor.d/pinax-app");

#[derive(Deserialize)]
struct Release {
    version: String,
    url: String,
    archives: BTreeMap<String, Archive>,
}

#[derive(Clone, Debug, Deserialize)]
struct Archive {
    sha256: String,
    bytes: u64,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    installed_by: String,
    electron: String,
}

static RELEASE: LazyLock<Release> = LazyLock::new(|| {
    serde_json::from_str(shipped("setup/electron.json")).expect("what is declared of Electron's release")
});

#[derive(Deserialize)]
struct Manifest {
    name: String,
}

static SETTINGS: LazyLock<RelPath> = LazyLock::new(|| {
    let manifest: Manifest = serde_json::from_str(shipped(MANIFEST)).expect("what the app says of itself");
    rel(&manifest.name)
});

fn bytes_of(path: &str) -> &'static [u8] {
    SHIPPED.get_file(path).map_or_else(|| unreachable!("app/ holds {path}"), |file| file.contents())
}

fn shipped(path: &str) -> &'static str {
    std::str::from_utf8(bytes_of(path)).unwrap_or_else(|_| unreachable!("app/{path} is text"))
}

fn rel(path: &str) -> RelPath {
    RelPath::new(path).unwrap_or_else(|_| unreachable!("{path} is a path of the home"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    LinuxX64,
    LinuxArm64,
    MacArm64,
}

impl System {
    pub fn of(os: &str, arch: &str) -> Option<System> {
        match (os, arch) {
            ("linux", "x86_64") => Some(System::LinuxX64),
            ("linux", "aarch64") => Some(System::LinuxArm64),
            ("macos", "aarch64") => Some(System::MacArm64),
            _ => None,
        }
    }

    fn is_mac(self) -> bool {
        self == System::MacArm64
    }

    pub fn folders(self, home: &Path, data: PathBuf, settings: PathBuf) -> Folders {
        if self.is_mac() {
            Folders { programs: home.join("Applications"), settings: home.join("Library/Application Support") }
        } else {
            Folders { programs: data, settings }
        }
    }

    fn archive(self) -> &'static Archive {
        &RELEASE.archives[self.id()]
    }

    fn id(self) -> &'static str {
        match self {
            System::LinuxX64 => "linux-x64",
            System::LinuxArm64 => "linux-arm64",
            System::MacArm64 => "darwin-arm64",
        }
    }

    fn url(self) -> String {
        RELEASE.url.replace("{{version}}", &RELEASE.version).replace("{{system}}", self.id())
    }

    fn megabytes(self) -> u64 {
        (self.archive().bytes + 500_000) / 1_000_000
    }

    fn layout(self) -> Layout {
        if self.is_mac() {
            Layout {
                place: rel("Pinax.app"),
                part: rel("Pinax.app.part"),
                unpacked: rel("Pinax.app.part/Electron.app"),
                resources: "Contents/Resources",
                program: "Contents/MacOS/Electron",
                entry: None,
            }
        } else {
            Layout {
                place: rel("pinax-app"),
                part: rel("pinax-app.part"),
                unpacked: rel("pinax-app.part"),
                resources: "resources",
                program: "electron",
                entry: Some(rel("applications/pinax.desktop")),
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folders {
    pub programs: PathBuf,
    pub settings: PathBuf,
}

pub fn is_nix_s_to_add(installed: &Installed, others: &[&dyn Part]) -> bool {
    *installed == Installed::WithNix || others.iter().any(|part| part.is_home_manager_s())
}

pub fn why_it_is_not_added(is_nix_s: bool) -> Said {
    let why = if is_nix_s {
        "with Nix, Home Manager adds it, by `programs.pinax.app.enable = true` in its configuration. `pinax web` shows \
         the same screens in a browser"
    } else {
        "there is no Pinax app for this system"
    };
    Said::LeftOut(format!("app: not added: {why}"))
}

struct Layout {
    place: RelPath,
    part: RelPath,
    unpacked: RelPath,
    resources: &'static str,
    program: &'static str,
    entry: Option<RelPath>,
}

impl Layout {
    fn resource(&self, root: &RelPath, file: &str) -> RelPath {
        rel(&format!("{root}/{}/{file}", self.resources))
    }

    fn program(&self) -> RelPath {
        rel(&format!("{}/{}", self.place, self.program))
    }
}

#[derive(Clone, Copy)]
pub struct Places<'h> {
    pub programs: &'h dyn PersonHome,
    pub settings: &'h dyn PersonHome,
    pub machine: &'h dyn PersonHome,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Held {
    Nothing,
    Ours,
    Another(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Stand {
    Free,
    Current,
    Older { fetches: bool },
    Another(Vec<(RelPath, String)>),
}

pub struct Plan<'h> {
    act: Act,
    places: Places<'h>,
    electron: &'h dyn Electron,
    system: System,
    layout: Layout,
    files: Vec<(String, Vec<u8>)>,
    entry: Option<(RelPath, Vec<u8>)>,
    stand: Stand,
    ours: Vec<RelPath>,
}

fn files(system: System, pinax: &str) -> Vec<(String, Vec<u8>)> {
    let pinax = serde_json::Value::from(pinax).to_string();
    let manifest = shipped(MANIFEST).replace("{{version}}", env!("CARGO_PKG_VERSION"));
    let manifest = manifest.replace("\"{{pinax}}\"", &pinax).into_bytes();
    let as_shipped = SHIPPED.files().filter_map(|file| {
        let name = file.path().to_str().filter(|name| *name != MANIFEST)?;
        Some((format!("app/{name}"), file.contents().to_vec()))
    });
    let icon = if system.is_mac() { ("electron.icns", "setup/pinax.icns") } else { ("pinax.svg", "setup/pinax.svg") };
    let of_ours = [(format!("app/{MANIFEST}"), manifest), (icon.0.to_owned(), bytes_of(icon.1).to_vec())];
    as_shipped.chain(of_ours).collect()
}

// D-094
fn as_a_word_of_exec(path: &str) -> String {
    let quoted: String = path
        .chars()
        .flat_map(|one| match one {
            '"' | '`' | '$' | '\\' => vec!['\\', one],
            '%' => vec!['%', '%'],
            _ => vec![one],
        })
        .collect();
    format!("\"{quoted}\"").replace('\\', "\\\\")
}

fn entry(program: &str, icon: &str) -> Vec<u8> {
    let entry = shipped("setup/pinax.desktop").replace("{{exec}}", &as_a_word_of_exec(program));
    let entry = entry.replace("{{icon}}", &icon.replace('\\', "\\\\"));
    format!("{entry}{ENTRY_MARK}{}\n", marks().setup).into_bytes()
}

fn record() -> Vec<u8> {
    let record = Record { installed_by: marks().setup.clone(), electron: RELEASE.version.clone() };
    serde_json::to_vec(&record).unwrap_or_else(|_| unreachable!("two texts are JSON"))
}

fn held_record(home: &dyn PersonHome, layout: &Layout) -> Result<Option<Record>, String> {
    let held = home.read(&layout.resource(&layout.place, RECORD))?;
    let record = held.and_then(|held| serde_json::from_slice::<Record>(&held).ok());
    Ok(record.filter(|record| record.installed_by == marks().setup))
}

fn another_s<T>(held: Result<Option<T>, String>) -> Held {
    match held {
        Ok(Some(_)) => Held::Ours,
        Ok(None) => Held::Another("pinax setup did not write it".to_owned()),
        Err(why) => Held::Another(why),
    }
}

fn of_the_place(home: &dyn PersonHome, layout: &Layout) -> Held {
    if home.is_free(&layout.place) { Held::Nothing } else { another_s(held_record(home, layout)) }
}

fn of_the_entry(home: &dyn PersonHome, entry: &RelPath) -> Held {
    if !home.holds(entry) {
        return Held::Nothing;
    }
    let mark = format!("{ENTRY_MARK}{}", marks().setup);
    let is_ours = |held: &Vec<u8>| String::from_utf8_lossy(held).lines().any(|line| line == mark);
    another_s(home.read(entry).map(|held| held.filter(is_ours)))
}

// D-094
fn with_our_name(list: &[u8]) -> Result<Vec<u8>, String> {
    let not_read = |why: plist::Error| format!("Electron's Info.plist: {why}");
    let mut list: plist::Dictionary = plist::from_bytes(list).map_err(not_read)?;
    let named: BTreeMap<String, String> =
        serde_json::from_str(shipped("setup/bundle.json")).expect("what is declared of the app on a Mac");
    let version = ["CFBundleShortVersionString", "CFBundleVersion"].map(|key| (key, env!("CARGO_PKG_VERSION")));
    for (key, value) in named.iter().map(|(key, value)| (key.as_str(), value.as_str())).chain(version) {
        list.insert(key.to_owned(), value.into());
    }
    list.remove("ElectronAsarIntegrity");
    let mut held = Vec::new();
    plist::to_writer_xml(&mut held, &list).map_err(not_read)?;
    Ok(held)
}

// D-094
fn attached_to(program: &Path) -> String {
    let as_itself = |one| if "*?[]{}^\"\\".contains(one) { vec!['\\', one] } else { vec![one] };
    format!("profile pinax-app \"{}\"", program.to_string_lossy().chars().flat_map(as_itself).collect::<String>())
}

impl<'h> Plan<'h> {
    pub fn new(act: Act, system: System, places: Places<'h>, electron: &'h dyn Electron, pinax: &str) -> Plan<'h> {
        let layout = system.layout();
        let home = places.programs;
        let shown = |path: &RelPath| home.shown(path).to_string_lossy().into_owned();
        let icon = shown(&layout.resource(&layout.place, "pinax.svg"));
        let entry = layout.entry.clone().map(|path| (path, entry(&shown(&layout.program()), &icon)));
        let files = files(system, pinax);
        let mut plan =
            Plan { act, places, electron, system, layout, files, entry, stand: Stand::Free, ours: Vec::new() };
        plan.looks();
        plan
    }

    fn looks(&mut self) {
        let home = self.places.programs;
        let place = of_the_place(home, &self.layout);
        let entry = self.entry.as_ref().map(|(path, _)| (path.clone(), of_the_entry(home, path)));
        let held: Vec<_> = std::iter::once((self.layout.place.clone(), place.clone())).chain(entry).collect();
        let is_ours = |(path, held): &(RelPath, Held)| (*held == Held::Ours).then(|| path.clone());
        self.ours = held.iter().filter_map(is_ours).collect();
        if home.holds(&self.layout.part) {
            self.ours.push(self.layout.part.clone());
        }
        let another = |(path, held): (RelPath, Held)| match held {
            Held::Another(why) => Some((path, why)),
            _ => None,
        };
        let another: Vec<_> = held.into_iter().filter_map(another).collect();
        self.stand = if !another.is_empty() {
            Stand::Another(another)
        } else if place == Held::Nothing {
            Stand::Free
        } else {
            self.stands_ours()
        };
    }

    fn stands_ours(&self) -> Stand {
        let home = self.places.programs;
        let is = |path: &RelPath, bytes: &[u8]| home.read(path).is_ok_and(|held| held.as_deref() == Some(bytes));
        let is_this_electron = held_record(home, &self.layout)
            .is_ok_and(|record| record.is_some_and(|record| record.electron == RELEASE.version));
        let fetches = !(is_this_electron && home.holds(&self.layout.program()));
        let place = &self.layout.place;
        let is_as_written = self.files.iter().all(|(file, bytes)| is(&self.layout.resource(place, file), bytes))
            && self.entry.iter().all(|(path, bytes)| is(path, bytes));
        if is_as_written && !fetches { Stand::Current } else { Stand::Older { fetches } }
    }

    fn line<'p>(&self, paths: impl IntoIterator<Item = &'p RelPath>, what: &str) -> String {
        let paths: Vec<_> = paths.into_iter().map(|path| self.places.programs.shown(path)).collect();
        let settings = (self.act == Act::Remove && self.places.settings.holds(&SETTINGS))
            .then(|| self.places.settings.shown(&SETTINGS));
        let paths: Vec<_> = paths.into_iter().chain(settings).map(|path| path.display().to_string()).collect();
        format!("app: {} — {what}", paths.join(" and "))
    }

    fn of_all(&self, what: &str) -> String {
        match self.act {
            Act::Write => self.line([&self.layout.place].into_iter().chain(self.layout.entry.as_ref()), what),
            Act::Remove => self.line(&self.ours, what),
        }
    }

    fn fetches(&self) -> bool {
        self.act == Act::Write && matches!(self.stand, Stand::Free | Stand::Older { fetches: true })
    }

    fn change(&self) -> Option<(String, &'static str)> {
        let from = format!("Electron {}, fetched from its makers' release", RELEASE.version);
        match (self.act, &self.stand) {
            (Act::Write, Stand::Free) => {
                let what = "a window of its own with every screen of `pinax web`";
                Some((format!("would be written: {what}, in {from}"), "written"))
            }
            (Act::Write, Stand::Older { fetches: true }) => {
                Some((format!("of another Pinax, would be brought up to date, with {from}"), "brought up to date"))
            }
            (Act::Write, Stand::Older { fetches: false }) => {
                Some(("of another Pinax, would be brought up to date".to_owned(), "brought up to date"))
            }
            (Act::Remove, _) if !self.ours.is_empty() => Some(("would be taken away".to_owned(), "taken away")),
            _ => None,
        }
    }

    fn fill(&self, root: &RelPath) -> Result<(), String> {
        let home = self.places.programs;
        home.remove_all(&self.layout.resource(root, "app"))?;
        self.files.iter().try_for_each(|(file, bytes)| home.write(&self.layout.resource(root, file), bytes))?;
        if self.system.is_mac() {
            let list = rel(&format!("{root}/Contents/Info.plist"));
            let held = home.read(&list)?.ok_or_else(|| "Electron has no Info.plist".to_owned())?;
            home.write(&list, &with_our_name(&held)?)?;
        }
        Ok(())
    }

    fn fetch(&self) -> Result<(), String> {
        let (home, layout) = (self.places.programs, &self.layout);
        self.electron.fetch(&self.system.url(), &self.system.archive().sha256, &home.shown(&layout.part))?;
        self.fill(&layout.unpacked)?;
        home.write(&layout.resource(&layout.unpacked, RECORD), &record())?;
        home.remove_all(&layout.place)?;
        home.rename(&layout.unpacked, &layout.place)
    }

    fn write(&self) -> Result<(), String> {
        let home = self.places.programs;
        if self.fetches() {
            let fetched = self.fetch();
            home.remove_all(&self.layout.part)?;
            fetched?;
        } else {
            self.fill(&self.layout.place)?;
        }
        self.entry.iter().try_for_each(|(path, bytes)| home.write(path, bytes))
    }

    fn remove(&self) -> Result<(), String> {
        let (home, layout) = (self.places.programs, &self.layout);
        self.places.settings.remove_all(&SETTINGS)?;
        if let Some(entry) = layout.entry.as_ref().filter(|entry| self.ours.contains(entry)) {
            home.remove(entry)?;
        }
        home.remove_all(&layout.part)?;
        if self.ours.contains(&layout.place) {
            home.rename(&layout.place, &layout.part)?;
        }
        home.remove_all(&layout.part)
    }

    fn profile(&self) -> String {
        attached_to(&self.places.programs.real(&self.layout.program()))
    }

    fn has_leave(&self) -> bool {
        let held = self.places.machine.read(&LEAVE).ok().flatten().unwrap_or_default();
        String::from_utf8_lossy(&held).contains(&self.profile())
    }

    fn asks_leave(&self) -> bool {
        let holds = self.places.machine.read(&HOLDS_PROGRAMS_TO_LEAVE).ok().flatten();
        holds.is_some_and(|held| held.trim_ascii() != b"0") && !self.has_leave()
    }

    fn gives_leave(&self) -> String {
        let profile = [
            "abi <abi/4.0>,",
            "include <tunables/global>",
            &format!("{} flags=(unconfined) {{", self.profile()),
            "  userns,",
            "}",
        ];
        let profile = shlex::try_join(profile).unwrap_or_else(|_| unreachable!("a path holds no NUL"));
        format!("printf '%s\\n' {profile} | sudo tee /{LEAVE} >/dev/null && sudo apparmor_parser --replace /{LEAVE}")
    }

    fn how_leave_is_given(&self) -> Option<Said> {
        self.asks_leave().then(|| {
            Said::Out(format!(
                "app: no window opens until you give the program at that path leave to start its sandbox. Run this \
                 once, and it asks for the administrator's password:\n{}",
                self.gives_leave()
            ))
        })
    }

    fn how_leave_is_taken_back(&self) -> Option<Said> {
        self.has_leave().then(|| {
            Said::Out(format!(
                "app: /{LEAVE} — stays: the leave you gave it. This takes it back, and asks for the administrator's \
                 password:\nsudo apparmor_parser --remove /{LEAVE} && sudo rm /{LEAVE}"
            ))
        })
    }

    pub fn renews(&self, wants: &Wants<'_>) -> Option<(Renewed, Said)> {
        let done = match self.stand {
            _ if !wants.takes(OfSetup::App) => return None,
            Stand::Current => (Ok(()), "nothing to change"),
            Stand::Older { .. } => (self.write(), "brought up to date"),
            Stand::Free | Stand::Another(_) => return None,
        };
        Some(renewed(OfSetup::App, done, |what| self.of_all(what)))
    }

    pub fn there(&self) -> Option<OfSetup> {
        matches!(self.stand, Stand::Current | Stand::Older { .. }).then_some(OfSetup::App)
    }

    pub fn is_offered(&self) -> bool {
        self.act == Act::Write && self.stand == Stand::Free
    }

    pub fn how_it_is_added(&self) -> String {
        format!(
            "app: not added. `--app` adds the Pinax app to your menu, and `pinax setup`, in a terminal, asks whether to: \
             it downloads about {} MB",
            self.system.megabytes()
        )
    }
}

impl Part for Plan<'_> {
    fn stands(&self) -> Vec<Said> {
        match (&self.stand, self.act) {
            (Stand::Current, Act::Write) => {
                let stands = Said::Out(self.of_all("nothing to change"));
                [stands].into_iter().chain(self.how_leave_is_given()).collect()
            }
            (Stand::Another(files), act) => {
                let first = if act == Act::Write { ". To have pinax setup write it, take it away first" } else { "" };
                let shown = |path: &RelPath| self.places.programs.shown(path).display().to_string();
                let said = |(path, why): &(RelPath, String)| {
                    Said::LeftOut(format!("app: {} — left as it is: {why}{first}", shown(path)))
                };
                files.iter().map(said).collect()
            }
            _ => Vec::new(),
        }
    }

    fn proposed(&self) -> Vec<String> {
        let Some((would, _)) = self.change() else { return Vec::new() };
        let shut = "app: this system lets no program start a sandbox without its administrator's leave, and the app \
                    never runs without one. Until you give it, no window opens: the command that does is said once the \
                    app is written";
        let shut = (self.act == Act::Write && self.asks_leave()).then(|| shut.to_owned());
        [self.of_all(&would)].into_iter().chain(shut).collect()
    }

    fn question(&self) -> Question {
        match (self.act, &self.stand) {
            (Act::Remove, _) => Question::TakeTheApp,
            (Act::Write, Stand::Older { .. }) => Question::UpdateTheApp,
            (Act::Write, _) => Question::AddTheApp,
        }
    }

    fn asks(&self) -> String {
        let question = self.question().asks();
        if self.fetches() {
            format!("{question} It downloads about {} MB.", self.system.megabytes())
        } else {
            question.to_owned()
        }
    }

    fn begins(&self) -> Option<String> {
        self.fetches().then(|| {
            format!(
                "app: fetching Electron from its makers' release, about {} MB. It can take some minutes",
                self.system.megabytes()
            )
        })
    }

    fn refused(&self) -> &'static str {
        match self.question() {
            Question::TakeTheApp => "the app was not taken away",
            Question::UpdateTheApp => "the app was not brought up to date",
            _ => "the app was not added",
        }
    }

    fn carry_out(&self) -> Vec<Said> {
        let Some((_, done)) = self.change() else { return Vec::new() };
        let said = self.of_all(done);
        let leave = match self.act {
            Act::Write => self.how_leave_is_given(),
            Act::Remove => self.how_leave_is_taken_back(),
        };
        let carried = match self.act {
            Act::Write => self.write(),
            Act::Remove => self.remove(),
        };
        match carried {
            Ok(()) => [Said::Out(said)].into_iter().chain(leave).collect(),
            Err(why) => vec![Said::LeftOut(self.of_all(&format!("left out: {why}")))],
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::PathBuf;

    use super::*;
    use crate::ports::memory::MemoryHome;

    const INFO: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\"><dict>\
                        <key>CFBundleName</key><string>Electron</string>\
                        <key>CFBundleExecutable</key><string>Electron</string>\
                        <key>ElectronAsarIntegrity</key><dict/></dict></plist>";

    struct Makers<'h> {
        home: &'h MemoryHome,
        files: &'static [&'static str],
        asked: RefCell<Vec<(String, String)>>,
    }

    impl Electron for Makers<'_> {
        fn fetch(&self, url: &str, sha256: &str, into: &Path) -> Result<(), String> {
            self.asked.borrow_mut().push((url.to_owned(), sha256.to_owned()));
            let into = into.strip_prefix(self.home.shown(&rel("x")).parent().expect("its root")).expect("of the home");
            let put = |file: &str, held: &[u8]| self.home.write(&rel(&format!("{}/{file}", into.display())), held);
            self.files
                .iter()
                .try_for_each(|file| put(file, if file.ends_with(".plist") { INFO.as_bytes() } else { b"" }))
        }
    }

    const FOR_LINUX: &[&str] = &["electron", "version", "resources/default_app.asar"];

    const FOR_A_MAC: &[&str] = &[
        "LICENSE",
        "Electron.app/Contents/Info.plist",
        "Electron.app/Contents/MacOS/Electron",
        "Electron.app/Contents/Resources/electron.icns",
    ];

    #[derive(Default)]
    struct Computer {
        programs: MemoryHome,
        settings: MemoryHome,
        machine: MemoryHome,
    }

    impl Computer {
        fn makers(&self, system: System) -> Makers<'_> {
            let files = if system.is_mac() { FOR_A_MAC } else { FOR_LINUX };
            Makers { home: &self.programs, files, asked: RefCell::default() }
        }

        fn plan<'h>(&'h self, act: Act, system: System, makers: &'h Makers<'h>) -> Plan<'h> {
            let places = Places { programs: &self.programs, settings: &self.settings, machine: &self.machine };
            Plan::new(act, system, places, makers, "/opt/\"a\"/pinax")
        }

        fn holds_programs_to_leave(&self, held: &str) {
            self.machine.write(&HOLDS_PROGRAMS_TO_LEAVE, held.as_bytes()).expect("it is written");
        }
    }

    fn out(said: &[Said]) -> String {
        let line = |said: &Said| match said {
            Said::Out(line) => line.clone(),
            Said::LeftOut(line) => panic!("left out: {line}"),
        };
        said.iter().map(line).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn an_electron_is_known_for_each_computer_pinax_is_released_for_and_no_other() {
        let of = |os, arch| System::of(os, arch).map(System::url);
        let release =
            format!("https://github.com/electron/electron/releases/download/v{0}/electron-v{0}", RELEASE.version);
        assert_eq!(of("linux", "x86_64"), Some(format!("{release}-linux-x64.zip")));
        assert_eq!(of("linux", "aarch64"), Some(format!("{release}-linux-arm64.zip")));
        assert_eq!(of("macos", "aarch64"), Some(format!("{release}-darwin-arm64.zip")));
        assert_eq!((of("macos", "x86_64"), of("freebsd", "x86_64")), (None, None));
        for system in [System::LinuxX64, System::LinuxArm64, System::MacArm64] {
            assert!(system.archive().sha256.len() == 64 && system.megabytes() > 100, "{system:?}");
        }
    }

    #[test]
    fn it_goes_where_each_system_keeps_a_person_s_programs_and_its_settings_beside_the_others() {
        let of = |system: System| {
            let Folders { programs, settings } = system.folders(Path::new("/h"), "/data".into(), "/config".into());
            (programs.display().to_string(), settings.display().to_string())
        };
        assert_eq!(of(System::LinuxX64), ("/data".to_owned(), "/config".to_owned()));
        let of_a_mac = ("/h/Applications".to_owned(), "/h/Library/Application Support".to_owned());
        assert_eq!(of(System::MacArm64), of_a_mac);
        assert_eq!(SETTINGS.to_string(), "pinax-app");
    }

    #[test]
    fn on_a_mac_it_is_a_bundle_of_our_name_in_applications_brought_up_to_date_and_taken_away_whole() {
        let computer = Computer::default();
        let makers = computer.makers(System::MacArm64);
        let plan = |act| computer.plan(act, System::MacArm64, &makers);
        let list = || {
            let held =
                computer.programs.read(&rel("Pinax.app/Contents/Info.plist")).expect("it reads").expect("it is there");
            plist::from_bytes::<plist::Dictionary>(&held).expect("a property list")
        };
        assert!(plan(Act::Write).is_offered());
        assert!(out(&plan(Act::Write).carry_out()).contains("written"));
        let written = list();
        let named = |key: &str| written.get(key).and_then(plist::Value::as_string).map(str::to_owned);
        assert_eq!(named("CFBundleName").as_deref(), Some("Pinax"));
        assert_eq!(named("CFBundleIdentifier").as_deref(), Some("io.github.dedsm.pinax"));
        assert_eq!(named("CFBundleVersion").as_deref(), Some(env!("CARGO_PKG_VERSION")));
        assert_eq!(named("CFBundleExecutable").as_deref(), Some("Electron"), "what is Electron's own stays");
        assert!(!written.contains_key("ElectronAsarIntegrity"));
        let manifest = rel("Pinax.app/Contents/Resources/app/package.json");
        let manifest = computer.programs.read(&manifest).expect("it reads").expect("it is there");
        let manifest: serde_json::Value = serde_json::from_slice(&manifest).expect("JSON");
        assert_eq!(manifest["pinax"], "/opt/\"a\"/pinax");
        let icon = rel("Pinax.app/Contents/Resources/electron.icns");
        assert_eq!(computer.programs.read(&icon).expect("it reads").as_deref(), Some(bytes_of("setup/pinax.icns")));
        assert!(!computer.programs.holds(&rel("Pinax.app.part/LICENSE")), "nothing is left beside it");
        assert!(
            plan(Act::Write).proposed().is_empty() && out(&plan(Act::Write).stands()).contains("nothing to change")
        );

        computer.programs.write(&icon, b"an older one").expect("it is written");
        assert_eq!(plan(Act::Write).asks(), "Bring the Pinax app up to date?");
        assert!(out(&plan(Act::Write).carry_out()).contains("brought up to date"));
        assert_eq!((makers.asked.borrow().len(), list()), (1, written));

        computer.settings.write(&rel("pinax-app/window.json"), b"{}").expect("it is written");
        assert!(out(&plan(Act::Remove).carry_out()).contains("taken away"));
        for (home, held) in
            [(&computer.programs, "Pinax.app/Contents/Info.plist"), (&computer.settings, "pinax-app/window.json")]
        {
            assert!(!home.holds(&rel(held)), "{held}");
        }
        assert!(plan(Act::Remove).proposed().is_empty());
    }

    #[test]
    fn a_system_that_lets_no_program_start_a_sandbox_is_told_before_it_is_asked_and_after_with_the_command() {
        let computer = Computer::default();
        let makers = computer.makers(System::LinuxX64);
        let plan = |act| computer.plan(act, System::LinuxX64, &makers);
        for held in ["0\n", ""] {
            computer.holds_programs_to_leave(held);
            assert_eq!(plan(Act::Write).proposed().len() == 1, held == "0\n", "{held:?}");
        }
        computer.holds_programs_to_leave("1\n");
        let proposed = plan(Act::Write).proposed();
        assert!(proposed[1].contains("no window opens"), "{proposed:?}");
        assert!(!proposed.join("\n").contains("sudo"), "the command is said once the app is there: {proposed:?}");
        let said = out(&plan(Act::Write).carry_out());
        let command = said.lines().find(|line| line.contains("sudo")).expect("the command").to_owned();
        assert_eq!(out(&plan(Act::Write).stands()).matches(&command).count(), 1, "and again until it was run");
        let words = shlex::split(&command).expect("a shell's words");
        let profile = words[2..].iter().take_while(|word| *word != "|").cloned().collect::<Vec<_>>().join("\n");
        let program = computer.programs.shown(&rel("pinax-app/electron")).display().to_string();
        assert_eq!(profile.matches("profile ").count(), 1, "{profile}");
        assert!(profile.contains(&format!("profile pinax-app \"{program}\" flags=(unconfined) {{")), "{profile}");
        assert!(!out(&plan(Act::Remove).stands()).contains("sudo"));

        computer.machine.write(&LEAVE, profile.as_bytes()).expect("what the command writes");
        assert!(!out(&plan(Act::Write).stands()).contains("sudo"), "with leave nothing is asked");
        let said = out(&plan(Act::Remove).carry_out());
        assert!(said.contains("taken away") && said.contains("apparmor_parser --remove"), "{said}");
    }

    #[test]
    fn what_a_menu_and_a_profile_read_of_a_path_is_that_path_whatever_it_holds() {
        assert_eq!(as_a_word_of_exec("/home/a b/100%/electron"), "\"/home/a b/100%%/electron\"");
        assert_eq!(as_a_word_of_exec("/a\"b$c\\d"), r#""/a\\"b\\$c\\\\d""#);
        let computer = Computer::default();
        let makers = computer.makers(System::LinuxX64);
        let plan = computer.plan(Act::Write, System::LinuxX64, &makers);
        let odd = PathBuf::from("/a*b{c}");
        assert_eq!(attached_to(&odd), "profile pinax-app \"/a\\*b\\{c\\}\"");
        assert!(!plan.has_leave());
    }
}
