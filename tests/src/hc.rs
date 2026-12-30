use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde_json::Value;

use crate::{Run, Sandbox, SetUp, bin, resolved};

const HC_S_STATE: &str = ".local/state/herdr-core";

const AGENT: &str = r#"#!/bin/sh
{
    echo "ran ${0##*/} with $#"
    echo "in $(pwd -P)"
    echo "page ${PINAX_PAGE-none}"
    [ -z "$PINAX_TASK" ] || echo "task $PINAX_TASK"
    echo "skip ${SKIP_PINAX_HOOK-unset}"
    pinax where --hook
} > "$HOME/agent-saw" 2>/dev/null
printf '{"cwd":"%s","session_id":"s1"}' "$PWD" | pinax session-start claude-code > "$HOME/hook-said" 2>/dev/null
echo ready
while read -r word; do
    printf '%s\n' "$word" >> "$HOME/agent-heard"
    case $word in
        work) printf '\033]7501;state=working\033\\' ;;
        flood) yes 'one more line of what an agent prints' | head -n 40000 ;;
        write) sh "$HOME/agent-writes" ;;
        wait) printf '\033]7501;state=blocked:kind=question\033\\' ;;
        clear) pinax where --hook > "$HOME/where-said" ;;
        fail) echo "bye now"; exit 3 ;;
        end) echo "bye now"; exit 0 ;;
    esac
    echo "did $word"
done
"#;

const RAW_AGENT: &str = r#"#!/bin/sh
stty raw -echo
exec 3<&0
ruled() {
    set -- $(stty size <&3)
    printf '\033[2J\033[H\033[38;2;10;120;30mgreen\033[0m\r\n%s rows %s columns\r\n' "$1" "$2"
    printf '%s\r\n' "$(printf "%${2}s" | tr ' ' '=')"
}
printf 'half caf\303'
head -c 1 <&3 > /dev/null
printf '\251 whole\r\n'
head -c 1 <&3 > /dev/null
trap resized=1 WINCH
ruled
cat -t <&3 &
while kill -0 $! 2>/dev/null; do
    if [ "$resized" ]; then resized=; ruled; else sleep 0.02; fi
done
"#;

const MARKING_AGENT: &str = r#"#!/bin/sh
yes 'one more line of what an agent prints' | head -n 2000
stty raw -echo
printf '\033[?2004hmarks asked\r\n'
exec cat -t
"#;

const SLOW_AGENT: &str = r#"#!/bin/sh
stty -echo
read -r then < "$HOME/slow-agent-may"
stty -icanon min 0 time 0
early=$(cat)
stty icanon min 1 time 0 echo
[ -z "$early" ] || printf 'too early: %s\n' "$early" >> "$HOME/agent-heard"
case $then in
    take) printf '\033]7501;state=idle\033\\' ;;
    ask) printf '\033]7501;state=blocked:kind=question\033\\' ;;
    end) echo "bye now"; exit 3 ;;
esac
exec claude
"#;

const OTHER_GENERATION: &str = r#"#!/bin/sh
while read -r asked; do
    id=$(printf '%s' "$asked" | sed 's/.*"id": *\([0-9]*\).*/\1/')
    echo '{"jsonrpc":"2.0","id":'"$id"',"error":{"code":-32000,"message":"protocol generation 1 not supported","data":{"kind":"unsupported_generation","hint":"this core speaks generation 2"}}}'
done
"#;

const REFUSING: &str = r#"#!/bin/sh
while read -r asked; do
    id=$(printf '%s' "$asked" | sed 's/.*"id": *\([0-9]*\).*/\1/')
    echo '{"jsonrpc":"2.0","id":'"$id"',"error":{"code":-32000,"message":"the core is full"}}'
done
"#;

const REFUSING_AT_TIMES: &str = r#"#!/bin/sh
real="$HOME/../bin/hc"
[ "$1" = connect ] || exec "$real" "$@"
IFS= read -r hello
asked=
case $hello in
    *'"framed":true'*) ;;
    *) IFS= read -r asked ;;
esac
printf '%s\n' "$asked" >> "$HOME/hc-asked"
silent=$(cat "$HOME/hc-is-silent-at" 2>/dev/null)
if [ "$silent" ] && printf '%s' "$asked" | grep -q "\"$silent\""; then exit 3; fi
if [ -e "$HOME/hc-tires-of-waiting" ] && printf '%s' "$asked" | grep -q '"terminal.wait".*"timeout":[1-9]'; then
    echo '{"jsonrpc":"2.0","id":0,"result":{}}'
    echo '{"jsonrpc":"2.0","id":1,"result":{"terminal":"t1","ended":false,"reason":"timeout","status":null,"turn":0,"children":[]}}'
    exit 0
fi
refused=$(cat "$HOME/hc-refuses" 2>/dev/null)
if [ "$refused" ] && printf '%s' "$asked" | grep -q "\"$refused\""; then
    echo '{"jsonrpc":"2.0","id":0,"result":{}}'
    echo '{"jsonrpc":"2.0","id":1,"error":{"code":-32000,"message":"the core is full"}}'
    exit 0
fi
{ printf '%s\n' "$hello"; [ -z "$asked" ] || printf '%s\n' "$asked"; cat; } | "$real" connect
"#;

const SILENT: &str = "#!/bin/sh\nexit 3\n";

const HANGING: &str = "#!/bin/sh\nexec sleep 60\n";

#[track_caller]
pub(crate) fn script(at: &Path, text: &str) {
    fs::create_dir_all(at.parent().set_up("a parent")).set_up("the programs' directory");
    fs::write(at, text).set_up("a program");
    fs::set_permissions(at, fs::Permissions::from_mode(0o755)).set_up("a program's mode");
}

impl Sandbox {
    pub(crate) fn programs(&self) -> PathBuf {
        self.real().join("bin")
    }

    #[track_caller]
    fn path_with(&self, rest: impl Iterator<Item = PathBuf>) -> String {
        let pinax = bin().parent().set_up("pinax's directory").to_path_buf();
        let path = std::env::join_paths([self.programs(), pinax].into_iter().chain(rest)).set_up("a PATH");
        path.into_string().ok().set_up("a PATH in UTF-8")
    }

    #[track_caller]
    pub fn with_hc(mut self) -> Sandbox {
        let pinned =
            std::env::var_os("PINAX_SPEC_HC").set_up("PINAX_SPEC_HC, the dev shell's hc (run through scripts/dev)");
        let hc = self.programs().join("hc");
        fs::create_dir_all(self.programs()).set_up("the programs' directory");
        std::os::unix::fs::symlink(pinned, &hc).set_up("hc on PATH");
        self.hc = Some(hc);
        let run = self.root().join("run");
        fs::create_dir_all(&run).set_up("a runtime directory");
        fs::set_permissions(&run, fs::Permissions::from_mode(0o700)).set_up("its mode");
        script(&self.programs().join("claude"), AGENT);
        script(&self.programs().join("raw-agent"), RAW_AGENT);
        script(&self.programs().join("marking-agent"), MARKING_AGENT);
        let path = self.path_with(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
        let login = format!("PATH='{path}'\nexport PATH\n");
        fs::write(self.home().join(".profile"), login).set_up("what a login shell reads");
        let run = run.to_str().set_up("UTF-8").to_owned();
        self.without("PINAX_HC")
            .with_env("PATH", &path)
            .with_env("SHELL", "/bin/sh")
            .with_env("XDG_RUNTIME_DIR", &run)
            .with_env("HC_SESSION", "spec")
            .with_env("HC_QUIET_MS", "1")
    }

    #[track_caller]
    pub fn without_hc(self) -> Sandbox {
        self.with_no("hc", "PINAX_HC")
    }

    #[track_caller]
    pub(crate) fn with_no(self, program: &str, variable: &str) -> Sandbox {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let kept = std::env::split_paths(&path).filter(|dir| !dir.join(program).exists());
        let path = self.path_with(kept.collect::<Vec<_>>().into_iter());
        self.without(variable).with_env("PATH", &path)
    }

    #[track_caller]
    pub fn with_hc_of_another_generation(self) -> Sandbox {
        self.with_hc_that(OTHER_GENERATION)
    }

    #[track_caller]
    pub fn with_hc_that_refuses(self) -> Sandbox {
        self.with_hc_that(REFUSING)
    }

    #[track_caller]
    pub fn with_hc_that_ends_at_once(self) -> Sandbox {
        self.with_hc_that(SILENT)
    }

    #[track_caller]
    pub fn with_hc_that_hangs(self) -> Sandbox {
        self.with_hc_that(HANGING)
    }

    #[track_caller]
    pub fn with_hc_that_refuses_at_times(self) -> Sandbox {
        let at = self.programs().join("hc-at-times");
        script(&at, REFUSING_AT_TIMES);
        let at = at.to_str().set_up("UTF-8").to_owned();
        self.with_env("PINAX_HC", &at)
    }

    #[track_caller]
    pub fn has_hc_refuse(&self, method: &str) {
        fs::write(self.home().join("hc-refuses"), method).set_up("what hc refuses");
    }

    #[track_caller]
    pub fn has_hc_fall_silent_at(&self, method: &str) {
        fs::write(self.home().join("hc-is-silent-at"), method).set_up("what hc is silent at");
    }

    #[track_caller]
    pub fn has_hc_tire_of_waiting(&self) {
        fs::write(self.home().join("hc-tires-of-waiting"), "").set_up("that hc waits no longer");
    }

    #[track_caller]
    pub fn waits_with_hc_again(&self) {
        fs::remove_file(self.home().join("hc-tires-of-waiting")).set_up("that hc waits again");
    }

    #[track_caller]
    pub fn runs_an_agent_that(&self, does: &str) {
        script(&self.programs().join("short-agent"), &format!("#!/bin/sh\n{does}\n"));
        self.write_local(&format!("[stores.\"{}\".web]\nagent = \"short-agent\"\n", self.store().display()));
    }

    #[track_caller]
    pub fn runs_the_slow_agent(&self) {
        script(&self.programs().join("slow-agent"), SLOW_AGENT);
        self.shell("mkfifo \"$HOME/slow-agent-may\"", &[]).set_up();
        self.write_local(&format!("[stores.\"{}\".web]\nagent = \"slow-agent\"\n", self.store().display()));
    }

    #[track_caller]
    pub fn lets_the_slow_agent(&self, then: &str) {
        fs::write(self.home().join("slow-agent-may"), format!("{then}\n")).set_up("what the slow agent does next");
    }

    #[track_caller]
    pub fn hc_is_asked(&self, method: &str) {
        let is_asked = || self.hc_was_asked().iter().any(|asked| asked.contains(&format!("\"{method}\"")));
        assert!((0..20000).any(|_| is_asked()), "hc was never asked {method}: {:?}", self.hc_was_asked());
    }

    #[track_caller]
    pub fn session_of_another_store(&self, program: &[&str]) -> String {
        let store = format!("pinax.store={}2", resolved(&self.store()));
        let args = [&["run", "--bg", "--label", &store], program].concat();
        let ran: Value = serde_json::from_str(&self.hc(&[], &args).set_up().stdout).set_up("hc's JSON");
        ran["address"].as_str().set_up("an address").to_owned()
    }

    #[track_caller]
    pub fn hc_is_killed(&self) {
        let status = self.hc(&[], &["server", "status", "--json"]).set_up();
        let status: Value = serde_json::from_str(&status.stdout).set_up("hc's JSON");
        let holders = status["holders"].as_array().set_up("what holds its terminals").iter();
        for one in holders.chain([&status]) {
            let pid = &one["pid"];
            self.shell(&format!("kill -9 {pid} && while kill -0 {pid} 2>/dev/null; do :; done"), &[]).set_up();
        }
    }

    pub fn hc_was_asked(&self) -> Vec<String> {
        self.lines_of("hc-asked")
    }

    #[track_caller]
    fn with_hc_that(self, does: &str) -> Sandbox {
        let at = self.programs().join("hc-instead");
        script(&at, does);
        let at = at.to_str().set_up("UTF-8").to_owned();
        self.with_env("PINAX_HC", &at)
    }

    #[track_caller]
    pub fn hc(&self, env: &[(&str, &str)], args: &[&str]) -> Run {
        self.runner(self.hc.as_deref().set_up("a sandbox made with_hc")).env(env).run(args)
    }

    #[track_caller]
    pub fn session(&self, page: Option<&str>, program: &[&str]) -> String {
        self.session_on(page.map(|page| ("pinax.page", page)), program)
    }

    #[track_caller]
    pub fn session_on(&self, on: Option<(&str, &str)>, program: &[&str]) -> String {
        let store = format!("pinax.store={}", resolved(&self.store()));
        let on = on.map(|(label, value)| format!("{label}={value}"));
        let labels = [Some(&store), on.as_ref()].into_iter().flatten().flat_map(|label| ["--label", label]);
        let args: Vec<&str> = ["run", "--bg"].into_iter().chain(labels).chain(program.iter().copied()).collect();
        let ran: Value = serde_json::from_str(&self.hc(&[], &args).set_up().stdout).set_up("hc's JSON");
        ran["address"].as_str().set_up("an address").to_owned()
    }

    #[track_caller]
    pub fn tell(&self, address: &str, word: &str) {
        self.hc(&[], &["send", "--force", address, word]).set_up();
    }

    #[track_caller]
    pub fn files_but_hc_s(&self) -> BTreeMap<String, String> {
        let files = self.files_of_home().into_iter().filter(|(path, _)| !path.starts_with(HC_S_STATE));
        let files = files.filter(|(path, _)| !self.home().join(path).is_dir());
        files.map(|(path, (mode, held))| (path, format!("{mode:o} {}", held.escape_ascii()))).collect()
    }

    #[track_caller]
    pub fn pinax_at_a_terminal(&self, args: &[&str], answers: &[&str]) -> Run {
        self.at_a_terminal(&bin(), args, answers)
    }

    #[track_caller]
    pub fn at_a_terminal(&self, pinax: &Path, args: &[&str], answers: &[&str]) -> Run {
        let ended = self.home().join("ended");
        self.shell("mkfifo \"$HOME/ended\"", &[]).set_up();
        let typed = "\"$@\" >\"$HOME/said\" 2>\"$HOME/warned\"; echo $? >\"$HOME/ended\"";
        let program = [&["run", "--bg", "sh", "-c", typed, "sh", pinax.to_str().set_up("UTF-8")], args].concat();
        let ran: Value = serde_json::from_str(&self.hc(&[], &program).set_up().stdout).set_up("hc's JSON");
        let address = ran["address"].as_str().set_up("an address");
        let (first, rest) = answers.split_first().set_up("an answer");
        self.tell(address, first);
        for answer in rest {
            let _ = self.hc(&[], &["send", "--force", address, answer]);
        }
        let code = fs::read_to_string(&ended).set_up("how it ended").trim().parse().set_up("an exit status");
        let read = |file: &str| {
            let at = self.home().join(file);
            let held = fs::read_to_string(&at).set_up("what it said");
            fs::remove_file(at).set_up("what it said, read");
            held
        };
        let run = Run { code, stdout: read("said"), stderr: read("warned") };
        fs::remove_file(ended).set_up("the pipe, read");
        run
    }

    #[track_caller]
    pub fn terminals(&self) -> Vec<Value> {
        let asked = r#"{"jsonrpc":"2.0","id":1,"method":"terminal.list","params":{"all":true}}"#;
        let hc = self.runner(self.hc.as_deref().set_up("a sandbox made with_hc"));
        let said = hc.input(format!("{asked}\n").as_bytes()).run(&["connect"]).set_up();
        let said: Value = serde_json::from_str(&said.stdout).set_up("hc's JSON");
        said["result"]["terminals"].as_array().set_up("hc's terminals").clone()
    }

    #[track_caller]
    pub fn opening_of(&self, address: &str) -> String {
        let hello = r#"{"jsonrpc":"2.0","id":0,"method":"hello","params":{"generation":1,"framed":true}}"#;
        let params = format!(r#"{{"terminal":"{address}","cols":80,"rows":24,"history":1000}}"#);
        let attach = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"terminal.attach","params":{params}}}"#);
        let length = u32::try_from(attach.len()).set_up("a short request").to_le_bytes();
        let asked = [format!("{hello}\n").as_bytes(), &[0; 5], &length, attach.as_bytes()].concat();
        let mut hc = self.command(self.hc.as_deref().set_up("a sandbox made with_hc"), self.root());
        let mut hc = hc.arg("connect").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().set_up("hc connect");
        let mut says = hc.stdin.take().set_up("its input");
        says.write_all(&asked).set_up("the requests");
        let mut heard = BufReader::new(hc.stdout.take().set_up("its output"));
        heard.read_line(&mut String::new()).set_up("the answer to hello");
        let opening = loop {
            let mut head = [0; 9];
            heard.read_exact(&mut head).set_up("a frame");
            let [channel, .., a, b, c, d] = head;
            let mut payload = vec![0; u32::from_le_bytes([a, b, c, d]) as usize];
            heard.read_exact(&mut payload).set_up("a frame's bytes");
            if channel != 0 {
                break payload;
            }
            let said = String::from_utf8_lossy(&payload);
            assert!(!said.contains(r#""error":"#), "hc refused: {said}");
        };
        drop(says);
        hc.wait().set_up("hc's end");
        String::from_utf8(opening).set_up("an opening in UTF-8")
    }

    #[track_caller]
    pub fn has_agent_write(&self, script: &str) {
        fs::write(self.home().join("agent-writes"), script).set_up("what the agent writes");
    }

    fn lines_of(&self, file: &str) -> Vec<String> {
        let held = fs::read_to_string(self.home().join(file)).unwrap_or_default();
        held.lines().map(str::to_owned).collect()
    }

    pub fn agent_saw(&self) -> Vec<String> {
        self.lines_of("agent-saw")
    }

    pub fn agent_heard(&self) -> Vec<String> {
        self.lines_of("agent-heard")
    }

    pub fn where_said(&self) -> Vec<String> {
        self.lines_of("where-said")
    }

    #[track_caller]
    pub fn start_hook_said(&self) -> String {
        let said = fs::read_to_string(self.home().join("hook-said")).set_up("what the start hook said");
        let said: Value = serde_json::from_str(&said).set_up("the start hook's JSON");
        said["hookSpecificOutput"]["additionalContext"].as_str().set_up("what it tells the agent").to_owned()
    }

    pub(crate) fn stop_hc(&self) {
        if let Some(hc) = &self.hc {
            let _ = self.command(hc, self.root()).args(["server", "stop"]).output();
        }
    }
}
