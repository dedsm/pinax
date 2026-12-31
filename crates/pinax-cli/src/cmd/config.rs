use std::io::{self, Write};

use pinax_config::resolved::Resolved;
use pinax_config::scaffold;
use pinax_config::value::Value;
use pinax_encryption::refusal::CommandClass;
use serde::Serialize;

use super::{Context, Ran, config_page, json};

#[derive(Debug, clap::Args)]
pub struct ConfigArgs {
    /// The resolution chain of one page's settings.
    #[arg(long, value_name = "PAGE")]
    pub page: Option<String>,
    /// Validate pinax.toml and local.toml: every error on stderr, exit 1 on any.
    #[arg(long)]
    pub check: bool,
    /// The settings in force as JSON.
    #[arg(long)]
    pub json: bool,
    /// Print the scaffold: every store key and its default, commented out (a new store's pinax.toml).
    #[arg(long)]
    pub defaults: bool,
}

impl ConfigArgs {
    pub fn never_asks(&self) -> bool {
        self.json
    }

    pub fn class(&self) -> CommandClass {
        if self.defaults { CommandClass::Other } else { CommandClass::PageReader }
    }
}

pub fn run(args: &ConfigArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    if args.defaults {
        out.write_all(scaffold::text().as_bytes())?;
        return Ok(0);
    }
    let config = match cx.config() {
        Ok(config) => config,
        Err(why) => {
            writeln!(err, "error: {why}")?;
            return Ok(1);
        }
    };
    warn(&config, err)?;
    if args.check {
        return check(&config, out, err);
    }
    for e in config.problems() {
        writeln!(err, "error: {e} (that file is ignored)")?;
    }
    if let Some(page) = &args.page {
        return config_page::run(page, args.json, &config, cx, out);
    }
    if args.json {
        writeln!(out, "{}", json::dumps(&Document::of(&config)))?;
    } else {
        table(&config, out)?;
    }
    Ok(if config.ok() { 0 } else { 1 })
}

fn warn(config: &Resolved, err: &mut dyn Write) -> io::Result<()> {
    for w in config.warnings() {
        writeln!(err, "warning: {w}")?;
    }
    for note in config.notes() {
        writeln!(err, "warning: {note}")?;
    }
    Ok(())
}

fn check(config: &Resolved, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let problems: Vec<_> = config.problems().collect();
    if problems.is_empty() {
        writeln!(out, "config ok")?;
        return Ok(0);
    }
    for e in &problems {
        writeln!(err, "error: {e}")?;
    }
    writeln!(err, "pinax config: {} error(s)", problems.len())?;
    Ok(1)
}

fn table(config: &Resolved, out: &mut dyn Write) -> io::Result<()> {
    let rows: Vec<(&str, String, &str)> =
        config.entries().iter().map(|e| (e.key.key, e.value.shown(), e.source.name())).collect();
    let w1 = rows.iter().map(|r| r.0.chars().count()).max().unwrap_or(0);
    let w2 = rows.iter().map(|r| r.1.chars().count()).max().unwrap_or(0);
    for (key, value, source) in &rows {
        writeln!(out, "{key:<w1$}  {value:<w2$}  {source}")?;
    }
    Ok(())
}

#[derive(Serialize)]
struct Document<'a> {
    keys: Vec<KeyRow<'a>>,
    builtin: Vec<BuiltinRow>,
    errors: Vec<String>,
}

#[derive(Serialize)]
struct KeyRow<'a> {
    key: &'a str,
    value: serde_json::Value,
    source: &'a str,
    default: serde_json::Value,
    overridable_by: &'a str,
    doc: &'a str,
}

#[derive(Serialize)]
struct BuiltinRow {
    name: String,
    value: String,
}

impl Document<'_> {
    fn of(config: &Resolved) -> Document<'_> {
        let keys = config
            .entries()
            .iter()
            .map(|e| KeyRow {
                key: e.key.key,
                value: json_value(&e.value),
                source: e.source.name(),
                default: json_value(&e.key.default),
                overridable_by: e.key.overridable_by,
                doc: e.key.doc,
            })
            .collect();
        Document { keys, builtin: Vec::new(), errors: config.problems().map(ToString::to_string).collect() }
    }
}

pub(super) fn json_value(value: &Value) -> serde_json::Value {
    match value {
        Value::Int(n) => (*n).into(),
        Value::Bool(b) => (*b).into(),
        Value::Str(s) => s.as_str().into(),
        Value::List(items) => items.as_slice().into(),
        Value::Date(Some(d)) => d.to_string().into(),
        Value::Date(None) => serde_json::Value::Null,
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use pinax_config::ports::MachineConfig;
    use pinax_config::validate::STORE_FILE;
    use pinax_electron::newest::OnGitHub;
    use pinax_electron::release::Release;
    use pinax_electron::updates::ByTheScript;
    use pinax_encryption::ports::{Checkout, MemoryGitCrypt, MemoryRepo};
    use pinax_exec::tool::Tool;
    use pinax_fs::looks::DiskLooks;
    use pinax_git::repo::Repo;
    use pinax_git::tasks::StoreTasks;
    use pinax_git::tasks_branch::OldTasks;
    use pinax_kernel::clock::StoppedClock;
    use pinax_kernel::date::{Date, LocalDateTime};
    use pinax_kernel::store::{MemoryRevisions, MemoryStore, ReadError};
    use pinax_lifecycle::ports::{Electron, Looks, Newest, Updater};
    use pinax_lifecycle::reminders::Service;
    use pinax_pages::ports::MemoryUniverse;
    use pinax_web::sessions::{HeldSessions, NoSpace, Sessions, Spaces};

    use super::*;

    struct NoMachine;

    impl MachineConfig for NoMachine {
        fn read_local(&self) -> Result<Vec<u8>, ReadError> {
            Err(ReadError::Missing)
        }

        fn can_be_written(&self) -> Result<(), String> {
            Err("nothing is written here".to_owned())
        }

        fn write_local(&self, _bytes: &[u8]) -> Result<(), String> {
            self.can_be_written()
        }

        fn store_key(&self, path: &Path) -> PathBuf {
            path.to_path_buf()
        }
    }

    fn run_with(store: &MemoryStore, check: bool, json: bool) -> (String, String, u8) {
        let date = Date::new(2026, 1, 15).expect("a date");
        let clock = StoppedClock(LocalDateTime::new(date, 9, 0, 0).expect("a time"));
        let repo = MemoryRepo::new(Checkout::NotARepository);
        let revisions = MemoryRevisions::without_head();
        let git = Repo::new(Tool::find("git", "PINAX_GIT", None, None), PathBuf::from("/s"));
        let sessions: Arc<dyn Sessions> = Arc::new(HeldSessions::default());
        let spaces: Arc<dyn Spaces> = Arc::new(Err(NoSpace::NoProgram));
        let curl = Tool::find("curl", "PINAX_CURL", None, None);
        let newest: Arc<dyn Newest> = Arc::new(OnGitHub::new(curl.clone(), None));
        let updater: Arc<dyn Updater + Send + Sync> = Arc::new(ByTheScript::new(curl.clone(), None));
        let electron: Arc<dyn Electron + Send + Sync> = Arc::new(Release::new(curl, None));
        let looks: Arc<dyn Looks> = Arc::new(DiskLooks::new(Some(Path::new("/nowhere")), None));
        let cx = Context {
            clock: &clock,
            store: Path::new("/s"),
            is_store_named: true,
            bare_store: None,
            store_with_no_variable: None,
            elsewhere: &|_, _| unreachable!("one store"),
            path: None,
            cwd: Path::new("/"),
            files: store,
            writer: store,
            universe: &MemoryUniverse::default(),
            machine: &NoMachine,
            ledger: &pinax_fs::ledger::DiskLedger::new(Some(Path::new("/nowhere")), None),
            repo: &repo,
            revisions: &revisions,
            git: &git,
            tasks: &StoreTasks { repo: &git, files: store, listed: &Vec::new },
            old_tasks: &OldTasks::new(&git),
            gitcrypt: &MemoryGitCrypt::default(),
            keyring: &pinax_encryption::ports::MemoryKeyring::default(),
            passwords: &pinax_encryption::ports::MemoryPasswords,
            sessions: &sessions,
            spaces: &spaces,
            terminal: None,
            started_on: None,
            veil: None,
            home: None,
            config_home: None,
            data_home: None,
            zsh_home: None,
            timers: (Service::Systemd, &Tool::find("systemctl", "PINAX_SYSTEMCTL", None, None)),
            tools_in: &Vec::new,
            electron: &electron,
            system: None,
            newest: &newest,
            updater: &updater,
            looks: &looks,
            installed: &|| pinax_lifecycle::notes::Installed::ByNeither,
            stdin_tty: false,
            fixed_clock: true,
            attr_source_set: false,
            exe: Err("unknown"),
            hook_push: None,
            default_store: false,
            fetch_timeout: std::time::Duration::ZERO,
        };
        let args = ConfigArgs { page: None, check, json, defaults: false };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = run(&args, &cx, &mut out, &mut err).expect("written");
        let text = |b: Vec<u8>| String::from_utf8(b).expect("text");
        (text(out), text(err), status)
    }

    #[test]
    fn a_valid_file_is_ok_and_an_invalid_one_is_counted() {
        assert_eq!(run_with(&MemoryStore::new(), true, false), ("config ok\n".to_owned(), String::new(), 0));
        let store = MemoryStore::new().with(STORE_FILE, "[quiet]\nfocus = -1\nzzz = 1\n");
        let (out, err, status) = run_with(&store, true, false);
        assert_eq!((out.as_str(), status), ("", 1));
        assert_eq!(
            err,
            "error: pinax.toml: quiet.zzz: unknown key\n\
             error: pinax.toml: quiet.focus: must be between 0 and 365, got -1\n\
             pinax config: 2 error(s)\n"
        );
    }

    #[test]
    fn the_table_and_the_document_show_the_same_values() {
        let store = MemoryStore::new().with(STORE_FILE, "[quiet]\nordinary = 10\n");
        let (table, _, status) = run_with(&store, false, false);
        assert_eq!(status, 0);
        let line = table.lines().find(|l| l.starts_with("quiet.ordinary ")).expect("the row");
        assert_eq!(line.split_whitespace().collect::<Vec<_>>(), ["quiet.ordinary", "10", "pinax.toml"]);
        let (doc, _, _) = run_with(&store, false, true);
        let data: serde_json::Value = serde_json::from_str(&doc).expect("JSON");
        let rows = data["keys"].as_array().expect("keys");
        assert_eq!(rows.len(), table.lines().count());
        let row = rows.iter().find(|r| r["key"] == "quiet.ordinary").expect("the key");
        assert_eq!((&row["value"], &row["source"]), (&serde_json::json!(10), &serde_json::json!("pinax.toml")));
    }
}
