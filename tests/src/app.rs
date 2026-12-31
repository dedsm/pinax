use std::fs;
use std::io::{BufRead as _, BufReader};
use std::ops::{Deref, DerefMut};
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError};

use crate::browser::runs_what_is_pinned;
use crate::hc::script;
use crate::web::lines_of;
use crate::{Client, LINE_WAIT, Run, SETUP, Sandbox, SetUp, WINDOW, bin, checkout, copy_tree};

const ELECTRON: &str = "PINAX_ELECTRON";

// D-089
const INSIDE_THE_SANDBOX_OF_THE_CHECK: &str = "--no-sandbox";

const NAMES_ITS_PORT: &str = "--remote-debugging-port=0";

const LISTENS: &str = "DevTools listening on ";

const A_SCREEN: &str = "exec 3>&1 >/dev/null 2>&1; exec Xvfb -displayfd 3 -screen 0 1600x1000x24 -nolisten tcp";

const ITS_WINDOWS: &str = "exec openbox --startup 'echo up' 2>/dev/null";

const ASKS: &str = "^Not kept yet$";

const ANOTHER_PROGRAM: &str = "const { app, BrowserWindow } = require('electron')
app.setPath('userData', __dirname + '/kept')
app.whenReady().then(() => new BrowserWindow().maximize())
";

const SAYS_ITS_MENU: &str = "Object.defineProperty(process, 'platform', { value: 'darwin' })
const { app, Menu } = require('electron')
const flat = (menu) => menu.items.flatMap((item) => [item, ...(item.submenu ? flat(item.submenu) : [])])
app.on('browser-window-created', () => {
  const keys = flat(Menu.getApplicationMenu()).filter((item) => item.accelerator || item.role)
  const said = keys.map((item) => `${item.role} ${item.accelerator ?? item.getDefaultRoleAccelerator()}`.replace('CmdOrCtrl', 'CommandOrControl'))
  require('node:fs').writeFileSync(process.env.HOME + '/menu', said.join('\\n'))
})
";

const A_CAMERA_AND_A_MICROPHONE: &str = "--use-fake-device-for-media-stream";

const NAMED_IN: &str = "DevToolsActivePort";

const A_BROWSER: &str = "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$HOME/opened\"\n";

pub struct Desk<'s> {
    sandbox: &'s Sandbox,
    screen: Child,
    windows: Child,
    display: String,
    app: PathBuf,
}

pub struct App<'d> {
    desk: &'d Desk<'d>,
    child: Child,
    said: Receiver<String>,
    at: String,
    client: Client,
}

impl Sandbox {
    #[track_caller]
    pub fn desk(&self) -> Desk<'_> {
        self.desk_with(&bin())
    }

    #[track_caller]
    pub fn desk_with(&self, pinax: &Path) -> Desk<'_> {
        let (written, app) = (checkout().join("app"), self.real().join("app"));
        assert!(written.is_dir(), "expected the app in {}", written.display());
        copy_tree(&written, &app);
        let manifest = app.join("package.json");
        let written = fs::read_to_string(&manifest).set_up("the app's manifest");
        let pinax = pinax.canonicalize().unwrap_or(pinax.to_owned());
        let filled = written.replace("{{pinax}}", &pinax.display().to_string()).replace("{{version}}", "0.0.0");
        fs::write(&manifest, filled).set_up("the app's manifest");
        self.desk_of(app)
    }

    #[track_caller]
    pub fn desk_of(&self, app: PathBuf) -> Desk<'_> {
        for opener in ["xdg-open", "xdg-email"] {
            script(&self.programs().join(opener), A_BROWSER);
        }
        let (screen, display) = self.says_a_line(A_SCREEN, "");
        let display = format!(":{display}");
        let (windows, _) = self.says_a_line(ITS_WINDOWS, &display);
        Desk { sandbox: self, screen, windows, display, app }
    }

    #[track_caller]
    fn says_a_line(&self, script: &str, display: &str) -> (Child, String) {
        let mut command = self.command(Path::new("sh"), self.root());
        let mut child =
            command.args(["-c", script]).env("DISPLAY", display).stdout(Stdio::piped()).spawn().set_up(script);
        let mut said = String::new();
        BufReader::new(child.stdout.take().set_up("its line")).read_line(&mut said).set_up("its line");
        assert!(!said.trim().is_empty(), "{SETUP}{script} says a line once it is up");
        (child, said.trim().to_owned())
    }

    #[track_caller]
    pub fn program(&self, name: &str, does: &str) -> PathBuf {
        let at = self.programs().join(name);
        script(&at, &format!("#!/bin/sh\n{does}\n"));
        at
    }
}

impl Desk<'_> {
    fn command(&self, own: &[&str]) -> Command {
        let electron = std::env::var_os(ELECTRON).set_up(&format!("{ELECTRON} (run through scripts/dev)"));
        let mut command = self.sandbox.command(Path::new(&electron), self.sandbox.root());
        let path = command.get_envs().find_map(|(name, value)| (name == "PATH").then_some(value?.to_owned()));
        let path = path.set_up("a PATH");
        let path = std::env::join_paths([self.sandbox.programs()].into_iter().chain(std::env::split_paths(&path)));
        command.args(own).env("PATH", path.set_up("a PATH"));
        command.env("DISPLAY", &self.display).env("SHELL", "/bin/sh").envs(runs_what_is_pinned());
        command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
        command
    }

    #[track_caller]
    pub fn opens(&self) -> App<'_> {
        self.opens_with(&[])
    }

    #[track_caller]
    pub fn opens_with(&self, env: &[(&str, &str)]) -> App<'_> {
        self.opens_as(&[], env)
    }

    #[track_caller]
    fn opens_as(&self, own: &[&str], env: &[(&str, &str)]) -> App<'_> {
        let of_a_test = [INSIDE_THE_SANDBOX_OF_THE_CHECK, NAMES_ITS_PORT, A_CAMERA_AND_A_MICROPHONE];
        let mut command = self.command(&[&of_a_test, own].concat());
        let mut child = command.arg(&self.app).envs(env.iter().copied()).spawn().set_up("Electron runs");
        let said = lines_of(child.stderr.take().set_up("its stderr"));
        let mut before = Vec::new();
        let at = loop {
            match said.recv_timeout(LINE_WAIT) {
                Ok(line) => match line.strip_prefix(LISTENS) {
                    Some(at) => break at.to_owned(),
                    None => before.push(line),
                },
                Err(_) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("expected the app to run; it said:\n{}", before.join("\n"));
                }
            }
        };
        self.is_there();
        let client = Client::of_the_app(self.sandbox, &at);
        App { desk: self, child, said, at, client }
    }

    #[track_caller]
    pub fn starts_it_again(&self) -> Run {
        Run::from(self.command(&[INSIDE_THE_SANDBOX_OF_THE_CHECK]).arg(&self.app).output().set_up("Electron runs"))
    }

    #[track_caller]
    pub fn starts_it_as_a_menu_does(&self) -> (Option<i32>, String) {
        let dumps_no_core = format!("--pid={}", std::process::id());
        self.sandbox.runner("prlimit").run(&[&dumps_no_core, "--core=1:"]).set_up();
        let ended = self.command(&[]).arg(&self.app).output().set_up("Electron runs");
        (ended.status.signal(), String::from_utf8_lossy(&ended.stderr).into_owned())
    }

    #[track_caller]
    fn xdotool(&self, args: &[&str]) -> String {
        let ran = Command::new("timeout")
            .args(["20", "xdotool"])
            .args(args)
            .env("DISPLAY", &self.display)
            .output()
            .set_up("xdotool");
        let run = Run::from(ran);
        run.set_up().stdout.trim().to_owned()
    }

    #[track_caller]
    fn window(&self) -> String {
        let found = self.xdotool(&["search", "--sync", "--onlyvisible", "--class", "pinax"]);
        let found: Vec<&str> = found.lines().collect();
        assert_eq!(found.len(), 1, "expected one window of the app: {found:?}");
        found[0].to_owned()
    }

    #[track_caller]
    pub fn presses(&self, keys: &str) {
        self.xdotool(&["key", keys]);
    }

    #[track_caller]
    pub fn title(&self) -> String {
        self.xdotool(&["getwindowname", &self.window()])
    }

    #[track_caller]
    pub fn place(&self) -> Vec<i32> {
        let told = self.xdotool(&["getwindowgeometry", "--shell", &self.window()]);
        let read = |name: &str| told.lines().find_map(|line| line.strip_prefix(name)?.parse().ok());
        ["X=", "Y=", "WIDTH=", "HEIGHT="].map(|name| read(name).set_up("where the window is")).to_vec()
    }

    #[track_caller]
    pub fn puts_it_at(&self, (x, y): (i32, i32), (width, height): (i32, i32)) {
        let (window, [x, y, width, height]) = (self.window(), [x, y, width, height].map(|n| n.to_string()));
        self.xdotool(&["windowmove", "--sync", &window, &x, &y, "windowsize", "--sync", &window, &width, &height]);
    }

    #[track_caller]
    pub fn puts_it_away(&self) {
        self.xdotool(&["windowminimize", "--sync", &self.window()]);
    }

    #[track_caller]
    pub fn covers_it(&self) -> Covered {
        let at = self.sandbox.root().join("another");
        fs::create_dir_all(&at).set_up("another program");
        fs::write(at.join("main.js"), ANOTHER_PROGRAM).set_up("another program");
        fs::write(at.join("package.json"), "{\"name\":\"another\",\"main\":\"main.js\"}").set_up("another program");
        let mut command = self.command(&[INSIDE_THE_SANDBOX_OF_THE_CHECK]);
        let child = command.current_dir(&at).arg(&at).spawn().set_up("another program");
        self.xdotool(&["search", "--sync", "--onlyvisible", "--class", "another"]);
        Covered(child)
    }

    #[track_caller]
    pub fn its_keys_on_a_mac(&self) -> String {
        let says = self.sandbox.root().join("says-its-menu.js");
        fs::write(&says, SAYS_ITS_MENU).set_up("what says the app's menu");
        let says = says.display().to_string();
        let mut app = self.opens_as(&["-r", &says], &[]);
        app.waits_for(crate::waiting::script("document.readyState"), "a page", |state| state == "complete");
        app.closes();
        fs::read_to_string(self.sandbox.home().join("menu")).set_up("the app's menu")
    }

    #[track_caller]
    pub fn asks(&self) {
        self.xdotool(&["search", "--sync", "--onlyvisible", "--name", ASKS]);
    }

    #[track_caller]
    fn comes_to_what_asks(&self, title: &str) {
        let named = format!("^{title}$");
        let asked = self.xdotool(&["search", "--sync", "--onlyvisible", "--name", &named]);
        self.xdotool(&["windowfocus", "--sync", asked.lines().next().set_up("the system's own window")]);
    }

    #[track_caller]
    pub fn shuts_the_window_that_asks(&self, title: &str) {
        self.comes_to_what_asks(title);
        self.presses("Escape");
    }

    #[track_caller]
    pub fn is_shown_a_folder(&self, title: &str, folder: &Path) {
        self.types_a_place(title, folder, "alt+o");
    }

    #[track_caller]
    pub fn is_shown_a_file(&self, title: &str, file: &Path) {
        self.types_a_place(title, file, "alt+o");
    }

    #[track_caller]
    pub fn is_told_where_to_save(&self, title: &str, file: &Path) {
        self.types_a_place(title, file, "alt+s");
    }

    #[track_caller]
    fn types_a_place(&self, title: &str, place: &Path, takes_it: &str) {
        self.comes_to_what_asks(title);
        self.xdotool(&["type", "--delay", "20", &place.to_string_lossy()]);
        self.presses(takes_it);
    }

    #[track_caller]
    pub fn is_there(&self) {
        self.window();
    }
}

pub struct Covered(Child);

impl Drop for Covered {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Drop for Desk<'_> {
    fn drop(&mut self) {
        for child in [&mut self.windows, &mut self.screen] {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl App<'_> {
    #[track_caller]
    pub fn closes(self) {
        self.desk.presses("ctrl+w");
        self.is_over();
    }

    #[track_caller]
    pub fn is_over(mut self) {
        self.ends();
    }

    #[track_caller]
    pub fn ends(&mut self) {
        loop {
            match self.said.recv_timeout(LINE_WAIT) {
                Ok(_) => {}
                Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => panic!("expected the app to end, with all it started"),
            }
        }
        assert_eq!(self.child.wait().set_up("the app ends").code(), Some(0));
    }

    #[track_caller]
    pub fn shuts_its_window(&mut self) {
        self.client.is_shut();
    }

    #[track_caller]
    pub fn has_a_window_again(&mut self) {
        self.desk.is_there();
        self.client = Client::of_the_app(self.desk.sandbox, &self.at);
    }

    fn where_it_listens(&self) -> PathBuf {
        self.desk.sandbox.home().join(WINDOW).join(NAMED_IN)
    }

    #[track_caller]
    fn waits_until(&self, holds: &str) {
        let waits = format!("timeout 60 sh -c 'until [ {holds} \"$AT\" ]; do sleep 0.05; done'");
        self.desk.sandbox.shell(&waits, &[("AT", &self.where_it_listens().display().to_string())]).set_up();
    }

    #[track_caller]
    pub fn starts_itself_again(&mut self) {
        self.ends();
        self.waits_until("-s");
        let said = fs::read_to_string(self.where_it_listens()).set_up("where the app listens");
        let (port, path) = said.trim().split_once('\n').set_up("a port and a path");
        self.at = format!("ws://127.0.0.1:{port}{path}");
        self.has_a_window_again();
    }

    #[track_caller]
    pub fn closes_the_one_it_started(self) {
        self.desk.presses("ctrl+w");
        self.waits_until("! -e");
    }

    #[track_caller]
    pub fn its_page_is_run_with(&mut self) -> Vec<String> {
        let of_it = |pid: &str| {
            let words = fs::read(format!("/proc/{pid}/cmdline")).ok()?;
            let words: Vec<_> = words
                .split(|byte| [0, b' '].contains(byte))
                .map(|word| String::from_utf8_lossy(word).into_owned())
                .collect();
            let is_its_page = words.iter().any(|word| word == "--type=renderer")
                && words.iter().any(|word| *word == format!("--app-path={}", self.desk.app.display()));
            is_its_page.then_some(words)
        };
        let pids =
            fs::read_dir("/proc").set_up("what runs").filter_map(|entry| entry.ok()?.file_name().into_string().ok());
        let found: Vec<_> = pids.filter_map(|pid| of_it(&pid)).collect();
        assert!(!found.is_empty(), "{SETUP}no page of the app runs");
        found.concat()
    }

    #[track_caller]
    pub fn serves(&mut self) -> String {
        self.client.waits_for(crate::waiting::text_of("location.origin"), "pinax web's", |at| at.starts_with("http://"))
    }
}

impl Deref for App<'_> {
    type Target = Client;

    fn deref(&self) -> &Client {
        &self.client
    }
}

impl DerefMut for App<'_> {
    fn deref_mut(&mut self) -> &mut Client {
        &mut self.client
    }
}

impl Drop for App<'_> {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
